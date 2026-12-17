use std::{ops::Range, sync::LazyLock};

use bitcoin::{
    BlockHash as BitcoinBlockHash, Transaction,
    consensus::deserialize,
    hashes::Hash,
    secp256k1::PublicKey,
};
use bitview_plugin_indexer::Indexer;
use bitview_primitives::{Bytes32, P2TRAddressIndex, TxInIndex, TypeIndex};
use brk_error::{Error, Result};
use brk_types::{BlkPosition, BlockHash, OutputType, P2TRBytes, Sats, Tweak, TxIndex};
use rayon::{ThreadPool, ThreadPoolBuilder, current_num_threads, prelude::*};
use vecdb::{AnyVec, BytesVecReader, ReadableVec, VecIndex};

use crate::{
    filters::{filter, spent_hash_raw},
    tweak::{Key, Points, Prevout, Tweaker, WitnessTail, even, input_key, std2_p2pkh_key},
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

/// The scan's own workers, half the cores. On the global pool a batch's blocks of curve math keep
/// every worker busy, and the jobs other plugins hand in from their own threads (the addresses
/// plugin's block loop, the sync's critical path) wait until the batch runs dry. Here the cores are
/// shared by the operating system and the global pool stays free for the others: on the bench
/// mini the sync's tail took 41-60 s less (two fresh-boot pairs, 2026-11-25), though the scan
/// itself runs ~74% longer.
static POOL: LazyLock<Option<ThreadPool>> = LazyLock::new(|| {
    ThreadPoolBuilder::new()
        .num_threads(current_num_threads().div_ceil(2))
        .thread_name(|index| format!("silent-payments-{index}"))
        .build()
        .ok()
});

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
pub fn scan(indexer: &Indexer, tweaker: &Tweaker, heights: Range<usize>) -> Result<Vec<BlockScan>> {
    let scanned = heights.start.max(TAPROOT_ACTIVATION)..heights.end;
    let mut blocks = Vec::from_fn(heights.len() - scanned.len(), |_| BlockScan::before_activation());
    if scanned.is_empty() {
        return Ok(blocks);
    }
    let pool = POOL
        .as_ref()
        .ok_or(Error::Internal("Silent payments' scan workers didn't start"))?;
    let scanner = Scanner::read(indexer, tweaker, scanned);
    let bulk = scanner.blocks.len() > 2;
    blocks.extend(pool.install(|| {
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
    })?);
    Ok(blocks)
}

/// Indexer metadata needed to scan one wire-encoded block.
pub(crate) trait BlockInputs {
    fn tx_count(&self) -> usize;
    fn first_tx_index(&self) -> usize;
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
    smallest_outpoint: [u8; 36],
    p2tr_outputs: Range<usize>,
    is_segwit: bool,
}

/// Reusable per-block scratch buffers shared across transactions in [`scan_block_bytes`].
#[derive(Default)]
struct BlockScratch<'a> {
    new_output_keys: Vec<&'a [u8]>,
    spent_hashes: Vec<[u8; 8]>,
    tx_script_sigs: Vec<&'a [u8]>,
    tx_witnesses: Vec<WitnessTail<'a>>,
}

/// Scans a raw wire-encoded block zero-copy after verifying its 80-byte header against
/// `expected_hash`.
pub(crate) fn scan_block_bytes(
    bytes: &[u8],
    expected_hash: &BlockHash,
    inputs: &impl BlockInputs,
    tweaker: &Tweaker,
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

        let keys_start = cand_keys.len();
        for (j, &output_type) in tx_input_types.iter().enumerate() {
            if output_type == OutputType::P2PKH
                && let Some(key) = std2_p2pkh_key(scratch.tx_script_sigs[j])
            {
                cand_keys.push(key);
                continue;
            }
            if let Some(prevout) = inputs.prevout(local_tx, j)? {
                let witness = if raw.is_segwit {
                    scratch.tx_witnesses[j]
                } else {
                    WitnessTail::default()
                };
                if let Some(key) = input_key(&prevout, scratch.tx_script_sigs[j], witness) {
                    cand_keys.push(key);
                }
            }
        }
        let keys_end = cand_keys.len();
        if keys_start < keys_end {
            candidates.push(CandidateTx {
                tx_index: TxIndex::from(first_tx_index + local_tx),
                smallest_outpoint: raw.smallest_outpoint,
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

    // The keys the candidates spend and their Taproot outputs' keys, lifted (on the curve
    // exactly when they parse): most of those outputs pay a key the block spends too.
    let mut all_keys = Vec::with_capacity(
        cand_keys.len() + candidates.iter().map(|c| c.p2tr_outputs.len()).sum::<usize>(),
    );
    all_keys.extend_from_slice(&cand_keys);
    for cand in &candidates {
        all_keys.extend(
            scratch.new_output_keys[cand.p2tr_outputs.clone()]
                .iter()
                .map(|x| even(x)),
        );
    }
    let points = Points::new(all_keys, !bulk);

    let eligible: Vec<Eligible> = if !bulk {
        candidates
            .par_iter()
            .map_init(Vec::new, |pubkeys, cand| {
                compute_eligible(
                    cand,
                    &cand_keys,
                    &scratch.new_output_keys,
                    &points,
                    tweaker,
                    pubkeys,
                )
            })
            .flatten()
            .collect()
    } else {
        let mut pubkeys = Vec::new();
        candidates
            .iter()
            .filter_map(|cand| {
                compute_eligible(
                    cand,
                    &cand_keys,
                    &scratch.new_output_keys,
                    &points,
                    tweaker,
                    &mut pubkeys,
                )
            })
            .collect()
    };

    Ok(BlockScan {
        has_off_curve_key: eligible.iter().any(|tx| tx.has_off_curve_key),
        eligible,
        new_outputs_filter: filter(&block_hash, scratch.new_output_keys),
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
    scratch: &mut BlockScratch<'a>,
) -> Result<Option<RawCandidate>> {
    let is_coinbase = local_tx == 0;
    let may_be_candidate = !is_coinbase && tx_input_types.iter().any(|&ty| may_have_key(ty));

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

    scratch.tx_script_sigs.clear();
    let mut smallest_outpoint: Option<[u8; 36]> = None;
    for &input_type in tx_input_types {
        let op = take_array::<36>(bytes, pos)?;
        if !is_coinbase {
            if input_type == OutputType::P2TR {
                scratch.spent_hashes.push(spent_hash_raw(op, block_hash));
            }
            if may_be_candidate {
                smallest_outpoint = Some(match smallest_outpoint {
                    Some(cur) => cur.min(*op),
                    None => *op,
                });
            }
        }
        let script_len = read_varint(bytes, pos)?;
        let script_sig = take_slice(bytes, pos, script_len)?;
        if may_be_candidate {
            scratch.tx_script_sigs.push(script_sig);
        }
        // sequence (4 bytes)
        skip(bytes, pos, 4)?;
    }

    let output_count = read_varint(bytes, pos)?;
    let dust_floor = u64::from(DUST_FLOOR);
    let p2tr_start = scratch.new_output_keys.len();
    let mut has_payable_p2tr = false;
    for _ in 0..output_count {
        let value = u64::from_le_bytes(*take_array::<8>(bytes, pos)?);
        let script_len = read_varint(bytes, pos)?;
        let script = take_slice(bytes, pos, script_len)?;
        if script.len() == 34 && script[0] == 0x51 && script[1] == 0x20 {
            scratch.new_output_keys.push(&script[2..34]);
            if value >= dust_floor {
                has_payable_p2tr = true;
            }
        }
    }
    let p2tr_end = scratch.new_output_keys.len();
    let is_cand = may_be_candidate && has_payable_p2tr;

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

    Ok(if is_cand {
        smallest_outpoint.map(|smallest_outpoint| RawCandidate {
            smallest_outpoint,
            p2tr_outputs: p2tr_start..p2tr_end,
            is_segwit,
        })
    } else {
        None
    })
}

fn compute_eligible<'p>(
    cand: &CandidateTx,
    cand_keys: &[Key],
    new_output_keys: &[&[u8]],
    points: &'p Points,
    tweaker: &Tweaker,
    pubkeys: &mut Vec<&'p PublicKey>,
) -> Option<Eligible> {
    pubkeys.clear();
    for key in &cand_keys[cand.keys.clone()] {
        if let Some(pk) = points.get(key) {
            pubkeys.push(pk);
        }
    }
    let tweak = tweaker.tweak(&cand.smallest_outpoint, pubkeys)?;
    let has_off_curve_key = new_output_keys[cand.p2tr_outputs.clone()]
        .iter()
        .any(|x| points.get(&even(x)).is_none());
    Some(Eligible {
        tx_index: cand.tx_index,
        tweak,
        has_off_curve_key,
    })
}

/// Scans a range of blocks, from the indexer columns it needs of them, each from its range's start
/// (`*_base`).
struct Scanner<'a> {
    indexer: &'a Indexer,
    tweaker: &'a Tweaker,
    p2tr_reader: BytesVecReader<P2TRAddressIndex, P2TRBytes>,
    height_base: usize,
    blocks: Vec<(BlkPosition, Bytes32)>,
    blockhashes: Vec<BlockHash>,
    /// Each block's first transaction, then the range's end.
    tx_bounds: Vec<usize>,
    tx_base: usize,
    /// Each transaction's first input, then the range's end.
    txin_bounds: Vec<usize>,
    txin_base: usize,
    /// The output type each input spends.
    input_types: Vec<OutputType>,
    input_type_indexes: Vec<TypeIndex>,
}

struct ScannerBlock<'a> {
    scanner: &'a Scanner<'a>,
    txs: Range<usize>,
}

impl BlockInputs for ScannerBlock<'_> {
    fn tx_count(&self) -> usize {
        self.txs.len()
    }

    fn first_tx_index(&self) -> usize {
        self.txs.start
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
    fn read(indexer: &'a Indexer, tweaker: &'a Tweaker, heights: Range<usize>) -> Self {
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
            p2tr_reader: vecs.addrs.p2tr.bytes.reader(),
            height_base: heights.start,
            blocks: vecs
                .blocks
                .position
                .collect_range_at(heights.start, heights.end)
                .into_iter()
                .zip(vecs.blocks.size.collect_range_at(heights.start, heights.end))
                .collect(),
            blockhashes: vecs
                .blocks
                .blockhash
                .collect_range_at(heights.start, heights.end),
            tx_bounds,
            tx_base,
            txin_bounds,
            txin_base,
            input_types: vecs.inputs.output_type.collect_range_at(txin_base, txin_end),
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
            txs: self.txs(block),
        };
        scan_block_bytes(bytes, expected_hash, &inputs, self.tweaker, bulk)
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

fn take_slice<'a>(bytes: &'a [u8], pos: &mut usize, len: usize) -> Result<&'a [u8]> {
    let rest = bytes.get(*pos..).ok_or_else(truncated)?;
    let (slice, _) = rest.split_at_checked(len).ok_or_else(truncated)?;
    *pos += len;
    Ok(slice)
}

fn take_array<'a, const N: usize>(bytes: &'a [u8], pos: &mut usize) -> Result<&'a [u8; N]> {
    let rest = bytes.get(*pos..).ok_or_else(truncated)?;
    let (chunk, _) = rest.split_first_chunk::<N>().ok_or_else(truncated)?;
    *pos += N;
    Ok(chunk)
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
