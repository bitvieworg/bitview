use std::marker::PhantomData;

use bitcoin::{Transaction, consensus::deserialize};
use bitview_primitives::{Bytes32, TxOutIndex};
use brk_reader::Reader;
use brk_types::{AddressBytes, BlkPosition, OutputType, TxIndex, Txid, Version};
use schemars::JsonSchema;
use tracing::error;
use vecdb::{
    AnyVec, BytesVecValue, Formattable, ReadableBoxedVec, ReadableCloneableVec, ReadableVec,
    VecIndex,
};

use crate::vecs::{
    inputs::{BlockHint, TxOutResolver},
    lazy_mapped::{ChunkMapper, LazyMappedVec},
};

/// Maximum transactions decoded per `.blk` batch so scratch stays bounded in RAM.
const MAX_BLK_BATCH: usize = 2048;

/// Shared handles to Bitcoin Core's `.blk` files and the indexed transaction columns needed to
/// read and verify a transaction by `TxIndex`.
#[derive(Clone)]
pub struct BlkSource {
    tx_position: ReadableBoxedVec<TxIndex, BlkPosition>,
    tx_size: ReadableBoxedVec<TxIndex, Bytes32>,
    tx_txid: ReadableBoxedVec<TxIndex, Txid>,
    reader: Reader,
}

impl BlkSource {
    pub(crate) fn new(
        tx_position: &(impl ReadableCloneableVec<TxIndex, BlkPosition> + ?Sized),
        tx_size: &(impl ReadableCloneableVec<TxIndex, Bytes32> + ?Sized),
        tx_txid: &(impl ReadableCloneableVec<TxIndex, Txid> + ?Sized),
        reader: &Reader,
    ) -> Self {
        Self {
            tx_position: tx_position.read_only_boxed_clone(),
            tx_size: tx_size.read_only_boxed_clone(),
            tx_txid: tx_txid.read_only_boxed_clone(),
            reader: reader.clone(),
        }
    }

    fn version(&self) -> Version {
        self.tx_position.version() + self.tx_size.version() + self.tx_txid.version()
    }
}

/// Chunk mapper deriving an address type's locking-script payload bytes (`P2PKH`, `P2SH`,
/// `P2WPKH`, `P2WSH`) from Bitcoin Core's `.blk` files via PCO `first_txout`.
///
/// Verifies `tx.compute_txid() == transactions.txid[tx_index]`, output bounds, `OutputType`, and
/// payload length on every read. On any I/O, decode, or verification error, logs once and returns
/// a short read (`None` / `false`) instead of aborting the process.
pub struct AddrBytesMapper<B>
where
    B: BytesVecValue + Formattable + JsonSchema + for<'a> From<&'a [u8]>,
{
    output_type: OutputType,
    resolver: TxOutResolver,
    blk: BlkSource,
    _marker: PhantomData<B>,
}

impl<B> Clone for AddrBytesMapper<B>
where
    B: BytesVecValue + Formattable + JsonSchema + for<'a> From<&'a [u8]>,
{
    fn clone(&self) -> Self {
        Self {
            output_type: self.output_type,
            resolver: self.resolver.clone(),
            blk: self.blk.clone(),
            _marker: PhantomData,
        }
    }
}

/// Lazily derives an address type's locking-script payload bytes directly from `.blk` via
/// PCO `first_txout`.
pub type LazyAddrBytesVec<I, B> = LazyMappedVec<I, TxOutIndex, B, AddrBytesMapper<B>>;

pub(crate) fn new_lazy_addr_bytes<I, B>(
    name: &str,
    version: Version,
    output_type: OutputType,
    first_txout: &(impl ReadableCloneableVec<I, TxOutIndex> + ?Sized),
    resolver: TxOutResolver,
    blk: BlkSource,
) -> LazyAddrBytesVec<I, B>
where
    I: VecIndex,
    B: BytesVecValue + Formattable + JsonSchema + for<'a> From<&'a [u8]>,
{
    LazyMappedVec::new(
        format!("{name}_bytes"),
        version,
        first_txout,
        AddrBytesMapper {
            output_type,
            resolver,
            blk,
            _marker: PhantomData,
        },
    )
}

fn decode_verified_tx(
    raw: &[u8],
    tx_index: usize,
    expected_txid: Txid,
    vout: usize,
) -> Option<Transaction> {
    let tx: Transaction = match deserialize(raw) {
        Ok(tx) => tx,
        Err(err) => {
            error!(tx_index, vout, %err, "failed decoding .blk transaction for lazy addr bytes");
            return None;
        }
    };
    let actual_txid = Txid::from(tx.compute_txid());
    if actual_txid != expected_txid {
        error!(
            tx_index,
            vout,
            %expected_txid,
            %actual_txid,
            "corrupt or moved .blk transaction: txid mismatch"
        );
        return None;
    }
    Some(tx)
}

impl<B> AddrBytesMapper<B>
where
    B: BytesVecValue + Formattable + JsonSchema + for<'a> From<&'a [u8]>,
{
    fn extract_payload(&self, tx: &Transaction, tx_index: usize, vout: usize) -> Option<B> {
        let Some(txout) = tx.output.get(vout) else {
            error!(
                tx_index,
                vout,
                outputs = tx.output.len(),
                "corrupt .blk or first_txout: vout out of bounds"
            );
            debug_assert!(false, "vout {vout} out of bounds for tx_index={tx_index}");
            return None;
        };
        let actual_type = OutputType::from(&txout.script_pubkey);
        if actual_type != self.output_type {
            error!(
                tx_index,
                vout,
                expected = ?self.output_type,
                actual = ?actual_type,
                "corrupt .blk or first_txout: output type mismatch"
            );
            debug_assert_eq!(actual_type, self.output_type);
            return None;
        }
        let payload = match AddressBytes::script_payload(&txout.script_pubkey, self.output_type) {
            Ok(payload) => payload,
            Err(err) => {
                error!(
                    tx_index,
                    vout,
                    output_type = ?self.output_type,
                    %err,
                    "corrupt .blk script payload"
                );
                debug_assert!(false, "corrupt .blk script payload: {err}");
                return None;
            }
        };
        Some(B::from(payload))
    }

    fn resolve_chunk(&self, txouts: &[TxOutIndex], out: &mut Vec<B>) -> bool {
        if txouts.is_empty() {
            return true;
        }
        if txouts.len() == 1 {
            return match self.map_one(txouts[0]) {
                Some(bytes) => {
                    out.push(bytes);
                    true
                }
                None => false,
            };
        }

        let mut hint = BlockHint::default();
        let mut refs: Vec<(usize, usize)> = Vec::with_capacity(txouts.len());
        let mut uniq_txs: Vec<usize> = Vec::with_capacity(txouts.len());
        let mut truncated = false;
        for &txout in txouts {
            let Some(outpoint) = self.resolver.resolve_with_hint(txout, &mut hint) else {
                error!(?txout, "first_txout could not be resolved to an outpoint");
                debug_assert!(false, "unresolvable first_txout {txout:?}");
                truncated = true;
                break;
            };
            let tx_index = outpoint.tx_index().to_usize();
            let vout = usize::from(outpoint.vout());
            refs.push((tx_index, vout));
            if uniq_txs.last().copied() != Some(tx_index) {
                uniq_txs.push(tx_index);
            }
        }
        if refs.is_empty() {
            return false;
        }

        let monotonic = uniq_txs.windows(2).all(|w| w[0] < w[1]);
        if !monotonic {
            uniq_txs.sort_unstable();
            uniq_txs.dedup();
        }
        let positions = self.blk.tx_position.read_sorted_at(&uniq_txs);
        let sizes = self.blk.tx_size.read_sorted_at(&uniq_txs);
        let txids = self.blk.tx_txid.read_sorted_at(&uniq_txs);
        if positions.len() != uniq_txs.len()
            || sizes.len() != uniq_txs.len()
            || txids.len() != uniq_txs.len()
        {
            let (tx_index, vout) = refs[0];
            error!(
                tx_index,
                vout,
                expected = uniq_txs.len(),
                positions = positions.len(),
                sizes = sizes.len(),
                txids = txids.len(),
                "missing tx metadata while resolving lazy addr bytes"
            );
            debug_assert!(false, "missing tx metadata while resolving lazy addr bytes");
            return false;
        }

        let places: Vec<(BlkPosition, usize)> = positions
            .into_iter()
            .zip(sizes)
            .map(|(pos, size)| (pos, *size as usize))
            .collect();
        let raw_txs = match self.blk.reader.read_raw_batch(&places) {
            Ok(raw_txs) if raw_txs.len() == uniq_txs.len() => raw_txs,
            Ok(raw_txs) => {
                let (tx_index, vout) = refs[0];
                error!(
                    tx_index,
                    vout,
                    expected = uniq_txs.len(),
                    received = raw_txs.len(),
                    "short .blk batch read for lazy addr bytes"
                );
                return false;
            }
            Err(err) => {
                let (tx_index, vout) = refs[0];
                error!(tx_index, vout, %err, "failed batch-reading .blk for lazy addr bytes");
                return false;
            }
        };

        let mut decoded: Vec<Option<Transaction>> = vec![None; uniq_txs.len()];
        out.reserve(refs.len());
        let mut cursor = 0usize;
        for &(tx_index, vout) in &refs {
            let slot = if monotonic {
                while uniq_txs[cursor] < tx_index {
                    cursor += 1;
                }
                cursor
            } else {
                match uniq_txs.binary_search(&tx_index) {
                    Ok(slot) => slot,
                    Err(_) => return false,
                }
            };
            let tx = match &mut decoded[slot] {
                Some(tx) => tx,
                entry => {
                    let Some(tx) = decode_verified_tx(&raw_txs[slot], tx_index, txids[slot], vout)
                    else {
                        return false;
                    };
                    entry.insert(tx)
                }
            };
            let Some(bytes) = self.extract_payload(tx, tx_index, vout) else {
                return false;
            };
            out.push(bytes);
        }
        !truncated
    }
}

impl<B> ChunkMapper<TxOutIndex, B> for AddrBytesMapper<B>
where
    B: BytesVecValue + Formattable + JsonSchema + for<'a> From<&'a [u8]>,
{
    fn version(&self) -> Version {
        self.resolver.version() + self.blk.version()
    }

    fn max_chunk_size(&self) -> usize {
        MAX_BLK_BATCH
    }

    fn map_one(&self, txout: TxOutIndex) -> Option<B> {
        let mut hint = BlockHint::default();
        let Some(outpoint) = self.resolver.resolve_with_hint(txout, &mut hint) else {
            error!(?txout, "first_txout could not be resolved to an outpoint");
            debug_assert!(false, "unresolvable first_txout {txout:?}");
            return None;
        };
        let tx_index = outpoint.tx_index().to_usize();
        let vout = usize::from(outpoint.vout());
        let Some(pos) = self.blk.tx_position.collect_one_at(tx_index) else {
            error!(tx_index, vout, "missing tx_position for lazy addr bytes");
            debug_assert!(false, "missing tx_position for tx_index={tx_index}");
            return None;
        };
        let Some(size) = self.blk.tx_size.collect_one_at(tx_index) else {
            error!(tx_index, vout, "missing tx_size for lazy addr bytes");
            debug_assert!(false, "missing tx_size for tx_index={tx_index}");
            return None;
        };
        let Some(expected_txid) = self.blk.tx_txid.collect_one_at(tx_index) else {
            error!(tx_index, vout, "missing txid for lazy addr bytes");
            debug_assert!(false, "missing txid for tx_index={tx_index}");
            return None;
        };
        let raw = match self.blk.reader.read_raw_bytes(pos, *size as usize) {
            Ok(raw) => raw,
            Err(err) => {
                error!(tx_index, vout, %err, "failed reading .blk for lazy addr bytes");
                return None;
            }
        };
        let tx = decode_verified_tx(&raw, tx_index, expected_txid, vout)?;
        self.extract_payload(&tx, tx_index, vout)
    }

    fn map_batch(&self, txouts: &[TxOutIndex], out: &mut Vec<B>) -> bool {
        for chunk in txouts.chunks(MAX_BLK_BATCH) {
            if !self.resolve_chunk(chunk, out) {
                return false;
            }
        }
        true
    }
}
