use std::{
    ops::Range,
    sync::{
        LazyLock,
        atomic::{AtomicU64, Ordering},
    },
};

use bitcoin::{BlockHash as BitcoinBlockHash, Transaction, consensus::deserialize, hashes::Hash};
use bitview_plugin_indexer::Indexer;
use bitview_primitives::{Bytes32, P2TRAddressIndex, TxInIndex, TxOutIndex, TypeIndex};
use brk_error::{Error, Result};
use brk_types::{BlkPosition, BlockHash, OutputType, P2TRBytes, Sats, Tweak, TxIndex};
use rayon::{ThreadPool, ThreadPoolBuilder, current_num_threads, prelude::*};
use vecdb::{AnyVec, BytesVecReader, ReadableVec, VecIndex};

#[cfg(debug_assertions)]
use crate::tweak::is_on_curve;
use crate::{
    filters::{filter, spent_hash_raw},
    tweak::{
        Key, PointsCaches, Prevout, Tweaker, WitnessTail, even, input_key, p2tr_witness_has_key,
        std2_p2pkh_key,
    },
};

/// Taproot's activation height: wallets scan from it, and no transaction before it is eligible.
pub const TAPROOT_ACTIVATION: usize = 709_632;

/// The least a Taproot output holds to be scanned for: below it, an output costs more to spend
/// than it holds at ordinary fee rates, and silent payments wallets skip it already (Dana and Bull
/// Bitcoin ask for 600). A transaction whose Taproot outputs all hold less is left out everywhere
/// (30% of eligible ones, mostly inscription and rune postage); a kept one keeps all its Taproot
/// outputs, whatever they hold, as a wallet matches its outputs in order.
pub const DUST_FLOOR: Sats = Sats::new(600);

/// An eligible transaction.
pub struct Eligible {
    pub tx_index: TxIndex,
    pub tweak: Tweak,
    /// Whether one of its Taproot outputs' keys is off the curve.
    has_off_curve_key: bool,
}

/// A block's scanning data.
pub struct BlockScan {
    /// Its eligible transactions, in block order.
    pub eligible: Vec<Eligible>,
    /// Whether one of its eligible transactions has a Taproot output key off the curve.
    pub has_off_curve_key: bool,
    /// Its new Taproot output keys' filter.
    pub new_outputs_filter: Vec<u8>,
    /// Its spends of Taproot outputs' filter.
    pub spent_outputs_filter: Vec<u8>,
}

impl BlockScan {
    /// A block before Taproot's activation: nothing to scan, and empty filters (an empty set's
    /// filter is its count alone, whatever the key).
    fn before_activation() -> Self {
        Self {
            eligible: Vec::new(),
            has_off_curve_key: false,
            new_outputs_filter: filter::<&[u8]>(&[0; 32], []),
            spent_outputs_filter: filter::<&[u8]>(&[0; 32], []),
        }
    }
}

/// The scan's own workers, sized to the global pool's width. Keeping a private pool stops curve
/// math from stalling other plugins on the global Rayon pool while the OS shares the cores, and
/// lets the scan use every core once the other plugins finish.
static POOL: LazyLock<Option<ThreadPool>> = LazyLock::new(|| {
    ThreadPoolBuilder::new()
        .num_threads(current_num_threads())
        .thread_name(|index| format!("silent-payments-{index}"))
        .build()
        .ok()
});

fn run_in_pool<R: Send>(f: impl FnOnce() -> R + Send) -> Result<R> {
    let pool = POOL.as_ref().ok_or(Error::Internal(
        "Silent payments' scan workers didn't start",
    ))?;
    Ok(pool.install(f))
}

/// 1-bit bitmap of post-Taproot outputs spent by any input in the current compute run.
///
/// Any consensus-accepted spend of a Taproot output proves its 32-byte x-only key lies on
/// `secp256k1` (BIP-340 `lift_x(q)` on the key path; BIP-341 `x(lift_x(p) + t·G) == q` before
/// leaf-version dispatch on the script path). Being on the curve is a fixed property of those 32
/// bytes, so it holds even if the spending block is later reorged out. Below Core's `assumevalid`,
/// this proof rests on the chain's validity, like every other stored value.
pub struct SpentOutputs {
    txout_base: usize,
    bits: Vec<AtomicU64>,
}

impl SpentOutputs {
    #[cfg(test)]
    pub(crate) fn empty() -> Self {
        Self {
            txout_base: 0,
            bits: Vec::new(),
        }
    }

    /// Builds the bitmap once for a compute run covering `scan_start..end_height`, starting from
    /// `txin_start` (the first input at `scan_start`).
    pub(crate) fn build(
        indexer: &Indexer,
        scan_start: usize,
        end_height: usize,
        txin_start: usize,
    ) -> Result<Self> {
        if scan_start >= end_height {
            return Ok(Self {
                txout_base: 0,
                bits: Vec::new(),
            });
        }
        let vecs = indexer.vecs();
        let txout_base = vecs
            .outputs
            .first_txout_index
            .collect_one_at(scan_start)
            .ok_or(Error::Internal("First txout index missing"))?
            .to_usize();
        let txout_end = vecs.outputs.value.len();
        let txout_indexes = &*vecs.inputs.txout_index;
        let txin_end = txout_indexes.len();
        let txout_count = txout_end.saturating_sub(txout_base);
        if txout_count == 0 || txin_start >= txin_end {
            return Ok(Self {
                txout_base,
                bits: Vec::new(),
            });
        }
        let words = txout_count.div_ceil(64);
        let bits: Vec<AtomicU64> = (0..words).map(|_| AtomicU64::new(0)).collect();
        const CHUNK_TXINS: usize = 1 << 20;
        let chunk_count = (txin_end - txin_start).div_ceil(CHUNK_TXINS);
        let fill = || {
            (0..chunk_count).into_par_iter().for_each(|chunk| {
                let from = txin_start + chunk * CHUNK_TXINS;
                let to = (from + CHUNK_TXINS).min(txin_end);
                txout_indexes.for_each_range_at(from, to, |txout_index| {
                    if !txout_index.is_coinbase() {
                        let idx = txout_index.to_usize();
                        if let Some(rel) = idx.checked_sub(txout_base) {
                            debug_assert!(
                                rel < txout_count,
                                "spent txout_index {idx} past outputs.value.len() ({txout_end})",
                            );
                            bits[rel >> 6].fetch_or(1u64 << (rel & 63), Ordering::Relaxed);
                        }
                    }
                });
            });
        };
        if chunk_count <= 1 {
            fill();
        } else {
            run_in_pool(fill)?;
        }
        Ok(Self { txout_base, bits })
    }

    fn is_spent(&self, txout_index: usize) -> bool {
        let Some(rel) = txout_index.checked_sub(self.txout_base) else {
            return false;
        };
        self.bits
            .get(rel >> 6)
            .is_some_and(|word| word.load(Ordering::Relaxed) & (1u64 << (rel & 63)) != 0)
    }
}

/// Whether BIP352 may count a key for an input spending this output type.
fn may_have_key(output_type: OutputType) -> bool {
    matches!(
        output_type,
        OutputType::P2PKH | OutputType::P2SH | OutputType::P2WPKH | OutputType::P2TR
    )
}

/// Each block's scanning data over `heights`, in block order: the blocks' indexer columns read in
/// large range reads, then the blocks scanned in parallel on the scan's own workers. Bulk ranges
/// scan raw `.blk` bytes uncached (`F_NOCACHE` on macOS) with flat block-level parallelism; 1–2
/// block tip updates keep cached reads and inner transaction parallelism.
pub fn scan(
    indexer: &Indexer,
    tweaker: &Tweaker,
    caches: &PointsCaches,
    spent: &SpentOutputs,
    heights: Range<usize>,
) -> Result<Vec<BlockScan>> {
    let scanned = heights.start.max(TAPROOT_ACTIVATION)..heights.end;
    let mut blocks = Vec::from_fn(heights.len() - scanned.len(), |_| {
        BlockScan::before_activation()
    });
    if scanned.is_empty() {
        return Ok(blocks);
    }
    let scanner = Scanner::read(indexer, tweaker, caches, spent, scanned);
    let bulk = scanner.blocks.len() > 2;
    blocks.extend(run_in_pool(|| {
        (0..scanner.blocks.len())
            .into_par_iter()
            .map_init(
                || scanner.indexer.reader().uncached(),
                |uncached, block| {
                    let (position, size) = scanner.blocks[block];
                    let height = scanner.height_base + block;
                    let result: Result<BlockScan> = (|| {
                        let bytes = if bulk {
                            uncached.read(position, u32::from(size) as usize)?
                        } else {
                            scanner
                                .indexer
                                .reader()
                                .read_raw_bytes(position, u32::from(size) as usize)?
                        };
                        scanner.block(block, &bytes, bulk)
                    })();
                    result.map_err(|e| {
                        e.context(format!(
                            "block {height} (blk{:05}.dat at {})",
                            position.blk_index(),
                            position.offset()
                        ))
                    })
                },
            )
            .collect::<Result<Vec<_>>>()
    })??);
    Ok(blocks)
}

/// Indexer metadata needed to scan one wire-encoded block.
pub(crate) trait BlockInputs {
    fn tx_count(&self) -> usize;
    fn first_tx_index(&self) -> usize;
    fn first_txout_index(&self) -> usize;
    fn expected_txout_end(&self) -> Option<usize>;
    fn input_types(&self, local_tx: usize) -> &[OutputType];
    fn prevout(&self, local_tx: usize, input: usize) -> Result<Option<Prevout>>;
    fn spends_future_segwit(&self, local_tx: usize, input: usize) -> Result<bool>;
}

/// A candidate transaction extracted zero-copy from raw block wire bytes.
struct CandidateTx {
    tx_index: TxIndex,
    smallest_outpoint: [u8; 36],
    keys: Range<usize>,
    p2tr_outputs: Range<usize>,
}

/// Wire-level candidate fields returned by [`parse_tx`] before key resolution.
struct RawCandidate {
    inputs_pos: usize,
    p2tr_outputs: Range<usize>,
    is_segwit: bool,
}

/// Reusable per-block scratch buffers shared across transactions in [`scan_block_bytes`].
#[derive(Default)]
struct BlockScratch<'a> {
    new_outputs: Vec<(&'a [u8], usize)>,
    spent_hashes: Vec<[u8; 8]>,
    tx_witnesses: Vec<WitnessTail<'a>>,
}

/// Scans a raw wire-encoded block zero-copy after verifying its 80-byte header against
/// `expected_hash`.
pub(crate) fn scan_block_bytes(
    bytes: &[u8],
    expected_hash: &BlockHash,
    inputs: &impl BlockInputs,
    tweaker: &Tweaker,
    caches: &PointsCaches,
    spent: &SpentOutputs,
    bulk: bool,
) -> Result<BlockScan> {
    let mut pos = 0usize;
    let header = take_array::<80>(bytes, &mut pos)?;
    let found_hash = BlockHash::from(BitcoinBlockHash::hash(header));
    if found_hash != *expected_hash {
        return Err(Error::Parse(format!(
            "block hash mismatch: expected {expected_hash}, found {found_hash}"
        )));
    }
    let block_hash = *found_hash;

    let tx_count = read_varint(bytes, &mut pos)?;
    if tx_count != inputs.tx_count() {
        return Err(Error::Parse(format!(
            "tx count mismatch: wire {tx_count}, index {}",
            inputs.tx_count()
        )));
    }

    let mut scratch = BlockScratch::default();
    let mut txout_index = inputs.first_txout_index();
    let mut candidates: Vec<CandidateTx> = Vec::new();
    let mut cand_keys: Vec<Key> = Vec::new();
    let first_tx_index = inputs.first_tx_index();

    for local_tx in 0..tx_count {
        let tx_input_types = inputs.input_types(local_tx);
        let Some(raw) = parse_tx(
            bytes,
            &mut pos,
            local_tx,
            &block_hash,
            tx_input_types,
            &mut txout_index,
            &mut scratch,
        )?
        else {
            continue;
        };

        let mut future_segwit = false;
        for (j, &output_type) in tx_input_types.iter().enumerate() {
            if output_type == OutputType::UnknownScript
                && inputs.spends_future_segwit(local_tx, j)?
            {
                future_segwit = true;
                break;
            }
        }
        if future_segwit {
            continue;
        }

        // Second cursor over the L1-hot input slice: compute `smallest_outpoint` and extract
        // eligible input keys without buffering `script_sig` slices for non-candidate txs.
        let mut in_pos = raw.inputs_pos;
        let mut smallest_outpoint: Option<[u8; 36]> = None;
        let keys_start = cand_keys.len();
        for (j, &output_type) in tx_input_types.iter().enumerate() {
            let op = *take_array::<36>(bytes, &mut in_pos)?;
            smallest_outpoint = Some(match smallest_outpoint {
                Some(cur) => cur.min(op),
                None => op,
            });
            let script_len = read_varint(bytes, &mut in_pos)?;
            let script_sig = take_slice(bytes, &mut in_pos, script_len)?;
            skip(bytes, &mut in_pos, 4)?;

            if output_type == OutputType::P2PKH
                && let Some(key) = std2_p2pkh_key(script_sig)
            {
                debug_assert_eq!(
                    Some(key),
                    inputs
                        .prevout(local_tx, j)
                        .expect("P2PKH prevout lookup failed")
                        .and_then(|p| input_key(&p, script_sig, WitnessTail::default())),
                    "std2_p2pkh_key mismatch on tx {} input {j}",
                    first_tx_index + local_tx,
                );
                cand_keys.push(key);
                continue;
            }
            let witness = if raw.is_segwit {
                scratch.tx_witnesses[j]
            } else {
                WitnessTail::default()
            };
            if output_type == OutputType::P2TR && !p2tr_witness_has_key(witness) {
                continue;
            }
            if let Some(prevout) = inputs.prevout(local_tx, j)?
                && let Some(key) = input_key(&prevout, script_sig, witness)
            {
                cand_keys.push(key);
            }
        }
        let keys_end = cand_keys.len();
        if keys_start < keys_end
            && let Some(smallest_outpoint) = smallest_outpoint
        {
            candidates.push(CandidateTx {
                tx_index: TxIndex::from(first_tx_index + local_tx),
                smallest_outpoint,
                keys: keys_start..keys_end,
                p2tr_outputs: raw.p2tr_outputs,
            });
        }
    }

    if pos != bytes.len() {
        return Err(Error::Parse(format!(
            "trailing block bytes: parsed {pos} of {}",
            bytes.len()
        )));
    }
    if let Some(expected_end) = inputs.expected_txout_end() {
        debug_assert_eq!(txout_index, expected_end, "outputs of block");
    }

    let eval_slice = |slice: &[CandidateTx]| -> Vec<Eligible> {
        let mut cache = caches.lock();
        cache.begin_batch();
        for cand in slice {
            for key in &cand_keys[cand.keys.clone()] {
                if let Some(pk) = cache.get_or_parse(key) {
                    cache.push_batch_key(pk);
                }
            }
            cache.end_batch_candidate();
        }
        let mut out = Vec::with_capacity(slice.len());
        let mut cand_indices = Vec::with_capacity(slice.len());
        tweaker.tweak_batch(
            &mut cache,
            slice.len(),
            |i| slice[i].smallest_outpoint,
            bulk,
            |idx, tweak| {
                out.push(Eligible {
                    tx_index: slice[idx].tx_index,
                    tweak,
                    has_off_curve_key: false,
                });
                cand_indices.push(idx);
            },
        );
        for (eligible, idx) in out.iter_mut().zip(cand_indices) {
            eligible.has_off_curve_key = scratch.new_outputs[slice[idx].p2tr_outputs.clone()]
                .iter()
                .any(|&(x, txout_index)| {
                    if spent.is_spent(txout_index) {
                        #[cfg(debug_assertions)]
                        debug_assert!(
                            is_on_curve(x),
                            "BIP-341 consensus-spent P2TR output {txout_index} off curve",
                        );
                        return false;
                    }
                    cache.get_or_parse(&even(x)).is_none()
                });
        }
        out
    };

    let eligible: Vec<Eligible> = if candidates.is_empty() {
        Vec::new()
    } else if !bulk {
        candidates
            .par_chunks(64)
            .flat_map_iter(eval_slice)
            .collect()
    } else {
        eval_slice(&candidates)
    };

    Ok(BlockScan {
        has_off_curve_key: eligible.iter().any(|tx| tx.has_off_curve_key),
        eligible,
        new_outputs_filter: filter(&block_hash, scratch.new_outputs.iter().map(|&(x, _)| x)),
        spent_outputs_filter: filter(&block_hash, scratch.spent_hashes),
    })
}

/// Parses one wire-encoded transaction at `*pos`, recording its Taproot output keys and Taproot
/// spends in `scratch`. Returns `Some` when the transaction is a silent-payments candidate, with
/// its `script_sig` slices (and witness tails if segwit) populated in `scratch`.
fn parse_tx<'a>(
    bytes: &'a [u8],
    pos: &mut usize,
    local_tx: usize,
    block_hash: &[u8; 32],
    tx_input_types: &[OutputType],
    txout_index: &mut usize,
    scratch: &mut BlockScratch<'a>,
) -> Result<Option<RawCandidate>> {
    let is_coinbase = local_tx == 0;

    // version (4 bytes)
    skip(bytes, pos, 4)?;
    // Optional BIP144 segwit marker (0x00) + flag (0x01).
    let is_segwit = match bytes.get(*pos) {
        Some(&0x00) => {
            let flag = *bytes.get(*pos + 1).ok_or_else(truncated)?;
            if flag != 1 {
                return Err(Error::Parse(format!(
                    "invalid segwit flag {flag:#x} at tx {local_tx}"
                )));
            }
            *pos += 2;
            true
        }
        Some(_) => false,
        None => return Err(truncated()),
    };

    let input_count = read_varint(bytes, pos)?;
    if input_count != tx_input_types.len() {
        return Err(Error::Parse(format!(
            "input count mismatch at tx {local_tx}: wire {input_count}, index {}",
            tx_input_types.len()
        )));
    }

    // First cursor: hash P2TR spends and skip inputs without tracking `smallest_outpoint` or
    // buffering `script_sig` slices. Candidate transactions (~17%) re-walk this L1-hot slice
    // starting at `inputs_pos`.
    let inputs_pos = *pos;
    for &input_type in tx_input_types {
        let op = take_array::<36>(bytes, pos)?;
        if !is_coinbase && input_type == OutputType::P2TR {
            scratch.spent_hashes.push(spent_hash_raw(op, block_hash));
        }
        let script_len = read_varint(bytes, pos)?;
        let skip_len = script_len.checked_add(4).ok_or_else(truncated)?;
        skip(bytes, pos, skip_len)?;
    }

    let output_count = read_varint(bytes, pos)?;
    let dust_floor = u64::from(DUST_FLOOR);
    let p2tr_start = scratch.new_outputs.len();
    let mut has_payable_p2tr = false;
    for _ in 0..output_count {
        let value = u64::from_le_bytes(*take_array::<8>(bytes, pos)?);
        let script_len = read_varint(bytes, pos)?;
        let script = take_slice(bytes, pos, script_len)?;
        if script.len() == 34 && script[0] == 0x51 && script[1] == 0x20 {
            scratch.new_outputs.push((&script[2..34], *txout_index));
            if value >= dust_floor {
                has_payable_p2tr = true;
            }
        }
        *txout_index += 1;
    }
    let p2tr_end = scratch.new_outputs.len();
    let is_cand =
        !is_coinbase && has_payable_p2tr && tx_input_types.iter().any(|&ty| may_have_key(ty));

    scratch.tx_witnesses.clear();
    if is_segwit {
        if is_cand {
            for _ in 0..input_count {
                let item_count = read_varint(bytes, pos)?;
                let mut prev: &[u8] = &[];
                let mut last: &[u8] = &[];
                for _ in 0..item_count {
                    let item_len = read_varint(bytes, pos)?;
                    let item = take_slice(bytes, pos, item_len)?;
                    prev = last;
                    last = item;
                }
                scratch.tx_witnesses.push(WitnessTail {
                    len: item_count,
                    prev,
                    last,
                });
            }
        } else {
            for _ in 0..input_count {
                let item_count = read_varint(bytes, pos)?;
                for _ in 0..item_count {
                    let item_len = read_varint(bytes, pos)?;
                    skip(bytes, pos, item_len)?;
                }
            }
        }
    }

    // lock_time (4 bytes)
    skip(bytes, pos, 4)?;

    Ok(is_cand.then_some(RawCandidate {
        inputs_pos,
        p2tr_outputs: p2tr_start..p2tr_end,
        is_segwit,
    }))
}

/// Scans a range of blocks, from the indexer columns it needs of them, each from its range's start
/// (`*_base`).
struct Scanner<'a> {
    indexer: &'a Indexer,
    tweaker: &'a Tweaker,
    caches: &'a PointsCaches,
    spent: &'a SpentOutputs,
    p2tr_reader: BytesVecReader<P2TRAddressIndex, P2TRBytes>,
    height_base: usize,
    blocks: Vec<(BlkPosition, Bytes32)>,
    blockhashes: Vec<BlockHash>,
    /// Each block's first transaction, then the range's end.
    tx_bounds: Vec<usize>,
    tx_base: usize,
    /// Each block's first output, then the range's end.
    txout_bounds: Vec<usize>,
    /// Each transaction's first input, then the range's end.
    txin_bounds: Vec<usize>,
    txin_base: usize,
    /// The output type each input spends.
    input_types: Vec<OutputType>,
    input_type_indexes: Vec<TypeIndex>,
}

struct ScannerBlock<'a> {
    scanner: &'a Scanner<'a>,
    block: usize,
    txs: Range<usize>,
}

impl BlockInputs for ScannerBlock<'_> {
    fn tx_count(&self) -> usize {
        self.txs.len()
    }

    fn first_tx_index(&self) -> usize {
        self.txs.start
    }

    fn first_txout_index(&self) -> usize {
        self.scanner.txout_bounds[self.block]
    }

    fn expected_txout_end(&self) -> Option<usize> {
        Some(self.scanner.txout_bounds[self.block + 1])
    }

    fn input_types(&self, local_tx: usize) -> &[OutputType] {
        let tx_inputs = self.scanner.inputs(self.txs.start + local_tx);
        &self.scanner.input_types[tx_inputs]
    }

    fn prevout(&self, local_tx: usize, input: usize) -> Result<Option<Prevout>> {
        let input_idx = self.scanner.inputs(self.txs.start + local_tx).start + input;
        self.scanner.prevout(
            self.scanner.input_types[input_idx],
            self.scanner.input_type_indexes[input_idx],
        )
    }

    fn spends_future_segwit(&self, local_tx: usize, input: usize) -> Result<bool> {
        let input_idx = self.scanner.inputs(self.txs.start + local_tx).start + input;
        self.scanner
            .spends_future_segwit(self.scanner.txin_base + input_idx)
    }
}

impl<'a> Scanner<'a> {
    fn read(
        indexer: &'a Indexer,
        tweaker: &'a Tweaker,
        caches: &'a PointsCaches,
        spent: &'a SpentOutputs,
        heights: Range<usize>,
    ) -> Self {
        let vecs = indexer.vecs();
        let txs = &vecs.transactions;
        let tx_bounds = bounds(
            txs.first_tx_index
                .collect_range_at(heights.start, heights.end + 1)
                .into_iter()
                .map(TxIndex::to_usize)
                .collect(),
            heights.len(),
            txs.txid.len(),
        );
        let txout_bounds = bounds(
            vecs.outputs
                .first_txout_index
                .collect_range_at(heights.start, heights.end + 1)
                .into_iter()
                .map(TxOutIndex::to_usize)
                .collect(),
            heights.len(),
            vecs.outputs.value.len(),
        );
        let (tx_base, tx_end) = (tx_bounds[0], tx_bounds[heights.len()]);
        let txin_bounds = bounds(
            txs.first_txin_index
                .collect_range_at(tx_base, tx_end + 1)
                .into_iter()
                .map(TxInIndex::to_usize)
                .collect(),
            tx_end - tx_base,
            vecs.inputs.output_type.len(),
        );
        let (txin_base, txin_end) = (txin_bounds[0], txin_bounds[tx_end - tx_base]);

        Self {
            indexer,
            tweaker,
            caches,
            spent,
            p2tr_reader: vecs.addrs.p2tr.bytes.reader(),
            height_base: heights.start,
            blocks: vecs
                .blocks
                .position
                .collect_range_at(heights.start, heights.end)
                .into_iter()
                .zip(
                    vecs.blocks
                        .size
                        .collect_range_at(heights.start, heights.end),
                )
                .collect(),
            blockhashes: vecs
                .blocks
                .blockhash
                .collect_range_at(heights.start, heights.end),
            tx_bounds,
            tx_base,
            txout_bounds,
            txin_bounds,
            txin_base,
            input_types: vecs
                .inputs
                .output_type
                .collect_range_at(txin_base, txin_end),
            input_type_indexes: vecs.inputs.type_index.collect_range_at(txin_base, txin_end),
        }
    }

    /// The transaction's inputs, from the range's first input.
    fn inputs(&self, tx: usize) -> Range<usize> {
        let tx = tx - self.tx_base;
        self.txin_bounds[tx] - self.txin_base..self.txin_bounds[tx + 1] - self.txin_base
    }

    /// The block's transactions.
    fn txs(&self, block: usize) -> Range<usize> {
        self.tx_bounds[block]..self.tx_bounds[block + 1]
    }

    /// The block's eligible transactions (its coinbase left out: it spends nothing) and filters,
    /// parsed zero-copy from its bytes in Core's block files.
    fn block(&self, block: usize, bytes: &[u8], bulk: bool) -> Result<BlockScan> {
        let expected_hash = self
            .blockhashes
            .get(block)
            .ok_or(Error::Internal("Block hash not indexed"))?;
        let inputs = ScannerBlock {
            scanner: self,
            block,
            txs: self.txs(block),
        };
        scan_block_bytes(
            bytes,
            expected_hash,
            &inputs,
            self.tweaker,
            self.caches,
            self.spent,
            bulk,
        )
    }

    /// What the input spends, `None` for an output type that contributes no key. A key the indexer
    /// doesn't hold is an error: leaving the input out would store a wrong tweak.
    fn prevout(&self, output_type: OutputType, type_index: TypeIndex) -> Result<Option<Prevout>> {
        const MISSING: Error = Error::Internal("Spent output's key not indexed");
        let index = usize::from(type_index);
        Ok(match output_type {
            OutputType::P2PKH => {
                let hash = self
                    .indexer
                    .vecs()
                    .addrs
                    .p2pkh
                    .bytes
                    .collect_one_at(index)
                    .ok_or(MISSING)?;
                Some(Prevout::P2PKH(*hash))
            }
            OutputType::P2SH => Some(Prevout::P2SH),
            OutputType::P2WPKH => Some(Prevout::P2WPKH),
            OutputType::P2TR => {
                // Fall back to a direct read for addresses pushed after this batch's reader was opened.
                let key = self
                    .p2tr_reader
                    .try_get_at(index)
                    .or_else(|| self.indexer.vecs().addrs.p2tr.bytes.collect_one_at(index))
                    .ok_or(MISSING)?;
                Some(Prevout::P2TR(*key))
            }
            _ => None,
        })
    }

    /// Whether the input spends a segwit output above version 1, which BIP352 leaves for future
    /// versions: such a transaction isn't eligible. The indexer classifies those outputs as unknown
    /// scripts without keeping their scripts, so the funding transaction is read (they're rare).
    fn spends_future_segwit(&self, txin: usize) -> Result<bool> {
        let vecs = self.indexer.vecs();
        let outpoint = vecs
            .inputs
            .outpoint
            .collect_one_raw_at(txin)
            .ok_or(Error::Internal("Input without its outpoint"))?;
        let funding = outpoint.tx_index().to_usize();
        let (Some(position), Some(size)) = (
            vecs.transactions.position.collect_one_at(funding),
            vecs.transactions.total_size.collect_one_at(funding),
        ) else {
            return Err(Error::Internal("Funding transaction not indexed"));
        };
        let bytes = self
            .indexer
            .reader()
            .read_raw_bytes(position, u32::from(size) as usize)?;
        let funding = deserialize::<Transaction>(&bytes)?;
        let output = funding
            .output
            .get(usize::from(outpoint.vout()))
            .ok_or(Error::Internal("Outpoint past its transaction's outputs"))?;
        Ok(output
            .script_pubkey
            .witness_version()
            .is_some_and(|version| version.to_num() > 1))
    }
}

fn truncated() -> Error {
    Error::Parse("truncated raw block bytes".into())
}

fn read_varint(bytes: &[u8], pos: &mut usize) -> Result<usize> {
    let [first] = *take_array::<1>(bytes, pos)?;
    let val = match first {
        0..=0xfc => u64::from(first),
        0xfd => {
            let v = u16::from_le_bytes(*take_array::<2>(bytes, pos)?);
            if v < 0xfd {
                return Err(Error::Parse("non-minimal varint".into()));
            }
            u64::from(v)
        }
        0xfe => {
            let v = u32::from_le_bytes(*take_array::<4>(bytes, pos)?);
            if v < 0x1_0000 {
                return Err(Error::Parse("non-minimal varint".into()));
            }
            u64::from(v)
        }
        0xff => {
            let v = u64::from_le_bytes(*take_array::<8>(bytes, pos)?);
            if v < 0x1_0000_0000 {
                return Err(Error::Parse("non-minimal varint".into()));
            }
            v
        }
    };
    usize::try_from(val).map_err(|_| Error::Parse("varint overflows usize".into()))
}

#[inline]
fn take_slice<'a>(bytes: &'a [u8], pos: &mut usize, len: usize) -> Result<&'a [u8]> {
    let slice = bytes
        .get(*pos..)
        .and_then(|rest| rest.get(..len))
        .ok_or_else(truncated)?;
    *pos += len;
    Ok(slice)
}

#[inline]
fn take_array<'a, const N: usize>(bytes: &'a [u8], pos: &mut usize) -> Result<&'a [u8; N]> {
    Ok(take_slice(bytes, pos, N)?.try_into().unwrap())
}

fn skip(bytes: &[u8], pos: &mut usize, len: usize) -> Result<()> {
    take_slice(bytes, pos, len).map(drop)
}

/// `count` ranges' first indexes, read up to one past the last range: the end of the last range
/// is the next one's first index, or `total` when none follows yet.
fn bounds(mut firsts: Vec<usize>, count: usize, total: usize) -> Vec<usize> {
    debug_assert!(firsts.len() == count || firsts.len() == count + 1);
    if firsts.len() == count {
        firsts.push(total);
    }
    firsts
}
