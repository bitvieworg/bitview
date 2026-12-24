use bitview_primitives::{leads, TxInIndex, TxOutIndex, TypeIndex};
use bitview_traversable::{Compact, Traversable};
use bitview_error::Result;
use bitview_primitives::{Height, OutPoint, OutputType, Sats, TxIndex, Version, Vout};
use vecdb::{
    AnyVec, Budgeted, Database, ImportableVec, LazyVec, PackedVec, PcoVec,
    READ_CHUNK_SIZE, ReadableBoxedVec, ReadableCloneableVec, ReadableVec, Rw, StorageMode,
    UnaryTransform, VecIndex,
};

use super::{
    lazy_mapped::{ChunkMapper, LazyMappedVec},
    row_groups::{InputRow, InputRowPublishedValue, InputRowType},
};

/// A coinbase input spends no output: it publishes 0, not the `Sats::MAX` it is stored as, and
/// none of its relations to one (null, not their maximum-value markers).
struct CoinbaseSpendsNothing;

impl UnaryTransform<TxOutIndex, Option<TxOutIndex>> for CoinbaseSpendsNothing {
    #[inline]
    fn apply(value: TxOutIndex) -> Option<TxOutIndex> {
        (value != TxOutIndex::COINBASE).then_some(value)
    }
}

impl UnaryTransform<TypeIndex, Option<TypeIndex>> for CoinbaseSpendsNothing {
    #[inline]
    fn apply(value: TypeIndex) -> Option<TypeIndex> {
        (value != TypeIndex::COINBASE).then_some(value)
    }
}

/// Shared monotonic `TxOutIndex -> OutPoint(TxIndex, Vout)` resolver backed by the block/tx
/// boundary vectors (`outputs.first_txout_index`, `transactions.first_tx_index`,
/// `transactions.first_txout_index`). Reused by both [`LazyOutPointVec`] and lazy address-bytes
/// vectors.
#[derive(Clone)]
pub struct TxOutResolver {
    block_first_txout: ReadableBoxedVec<Height, TxOutIndex>,
    block_first_tx: ReadableBoxedVec<Height, TxIndex>,
    tx_first_txout: ReadableBoxedVec<TxIndex, TxOutIndex>,
}

/// Tiny per-walk cache of the last resolved block's output/tx bounds.
#[derive(Default, Clone, Copy)]
pub(crate) struct BlockHint {
    valid: bool,
    out_start: usize,
    out_end: usize,
    tx_start: usize,
    tx_end: usize,
}

impl TxOutResolver {
    pub(crate) fn new(
        block_first_txout: &(impl ReadableCloneableVec<Height, TxOutIndex> + ?Sized),
        block_first_tx: &(impl ReadableCloneableVec<Height, TxIndex> + ?Sized),
        tx_first_txout: &(impl ReadableCloneableVec<TxIndex, TxOutIndex> + ?Sized),
    ) -> Self {
        Self {
            block_first_txout: block_first_txout.read_only_boxed_clone(),
            block_first_tx: block_first_tx.read_only_boxed_clone(),
            tx_first_txout: tx_first_txout.read_only_boxed_clone(),
        }
    }

    pub(crate) fn version(&self) -> Version {
        self.block_first_txout.version()
            + self.block_first_tx.version()
            + self.tx_first_txout.version()
    }

    /// Points `hint` at the block that made output `target`.
    fn find_block(&self, target: usize, hint: &mut BlockHint) -> Option<()> {
        if hint.valid && target >= hint.out_start && target < hint.out_end {
            return Some(());
        }
        // Reads run while the next block's columns are written side by side: a block counts once
        // both hold it, or the last finished block's end would be read from a row still missing.
        let blocks = self.block_first_txout.len().min(self.block_first_tx.len());
        if blocks == 0 {
            return None;
        }
        let mut lo = 0usize;
        let mut hi = blocks;
        while lo + 1 < hi {
            let mid = lo + ((hi - lo) >> 1);
            if self
                .block_first_txout
                .collect_one_at(mid)
                .is_some_and(|v| v.to_usize() <= target)
            {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let out_start = self.block_first_txout.collect_one_at(lo)?.to_usize();
        let out_end = if lo + 1 < blocks {
            self.block_first_txout.collect_one_at(lo + 1)?.to_usize()
        } else {
            usize::MAX
        };
        let tx_start = self.block_first_tx.collect_one_at(lo)?.to_usize();
        let tx_end = if lo + 1 < blocks {
            self.block_first_tx.collect_one_at(lo + 1)?.to_usize()
        } else {
            self.tx_first_txout.len()
        };
        *hint = BlockHint {
            valid: true,
            out_start,
            out_end,
            tx_start,
            tx_end,
        };
        Some(())
    }

    pub(crate) fn resolve_with_hint(
        &self,
        txout: TxOutIndex,
        hint: &mut BlockHint,
    ) -> Option<OutPoint> {
        if txout == TxOutIndex::COINBASE {
            return None;
        }
        let target = txout.to_usize();
        self.find_block(target, hint)?;
        if hint.tx_start >= hint.tx_end {
            return None;
        }
        let mut lo = hint.tx_start;
        let mut hi = hint.tx_end;
        while lo + 1 < hi {
            let mid = lo + ((hi - lo) >> 1);
            if self
                .tx_first_txout
                .collect_one_at(mid)
                .is_some_and(|v| v.to_usize() <= target)
            {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let first = self.tx_first_txout.collect_one_at(lo)?.to_usize();
        let vout = target.checked_sub(first)?;
        Some(OutPoint::new(TxIndex::from(lo), Vout::from(vout)))
    }
}

impl ChunkMapper<TxOutIndex, Option<OutPoint>> for TxOutResolver {
    fn version(&self) -> Version {
        TxOutResolver::version(self)
    }

    fn map_one(&self, txout: TxOutIndex) -> Option<Option<OutPoint>> {
        let mut hint = BlockHint::default();
        Some(self.resolve_with_hint(txout, &mut hint))
    }

    /// The outputs one block spends lie in up to thousands of others. In chain order, each of those
    /// is looked up once and its pages decoded once, all asked for together first: a search per
    /// input waited for a cold disk page by page, past the 5 s a request has.
    fn map_batch(&self, txouts: &[TxOutIndex], out: &mut Vec<Option<OutPoint>>) -> bool {
        let base = out.len();
        out.resize(base + txouts.len(), None);

        let mut order: Vec<usize> =
            (0..txouts.len()).filter(|&row| !txouts[row].is_coinbase()).collect();
        order.sort_unstable_by_key(|&row| txouts[row]);
        let mut hint = BlockHint::default();
        let found: Vec<(usize, BlockHint)> = order
            .into_iter()
            .filter_map(|row| {
                self.find_block(txouts[row].to_usize(), &mut hint)?;
                Some((row, hint))
            })
            .collect();
        let (Some((_, first)), Some((_, last))) = (found.first(), found.last()) else {
            return true;
        };
        let blocks = || found.chunk_by(|(_, a), (_, b)| a.out_start == b.out_start);

        let per_page = self.tx_first_txout.cursor_chunk_size();
        let mut pages: Vec<usize> = blocks()
            .flat_map(|block| {
                let BlockHint { tx_start, tx_end, .. } = block[0].1;
                (tx_start / per_page * per_page..tx_end).step_by(per_page)
            })
            .collect();
        pages.dedup();
        for batch in pages.chunks(READ_CHUNK_SIZE) {
            self.tx_first_txout.prefetch_all_at(batch);
        }

        let mut cursor = self.tx_first_txout.bounded_cursor_at(first.tx_start, last.tx_end);
        let mut first_txouts = Vec::new();
        for block in blocks() {
            let BlockHint { tx_start, tx_end, .. } = block[0].1;
            cursor.collect_range_into_at(tx_start, tx_end, &mut first_txouts);
            for &(row, _) in block {
                let txout = txouts[row];
                let after = first_txouts.partition_point(|&first| first <= txout);
                out[base + row] = after.checked_sub(1).map(|tx| {
                    let vout = txout.to_usize() - first_txouts[tx].to_usize();
                    OutPoint::new(TxIndex::from(tx_start + tx), Vout::from(vout))
                });
            }
        }
        true
    }
}

/// Lazily derives each input's `(tx_index, vout)` outpoint from `inputs.txout_index` and the
/// monotonic block/tx output boundary vectors, saving ~11.6 GB of stored `PcoVec<TxInIndex,
/// OutPoint>` on disk with exact series parity.
pub type LazyOutPointVec = LazyMappedVec<TxInIndex, TxOutIndex, Option<OutPoint>, TxOutResolver>;

impl LazyOutPointVec {
    /// Resolves a single `TxOutIndex` to its `(tx_index, vout)` outpoint
    /// (`Some(OutPoint::COINBASE)` for coinbase, `None` if unresolvable).
    pub fn resolve_txout(&self, txout: TxOutIndex) -> Option<OutPoint> {
        let mut hint = BlockHint::default();
        self.resolve_txout_with_hint(txout, &mut hint)
    }

    /// Resolves a single `TxOutIndex` using a caller-reused [`BlockHint`]. Returns
    /// `Some(OutPoint::COINBASE)` for coinbase inputs and `None` if a non-coinbase output
    /// cannot be resolved.
    pub(crate) fn resolve_txout_with_hint(
        &self,
        txout: TxOutIndex,
        hint: &mut BlockHint,
    ) -> Option<OutPoint> {
        if txout == TxOutIndex::COINBASE {
            Some(OutPoint::COINBASE)
        } else {
            self.mapper().resolve_with_hint(txout, hint)
        }
    }

    /// Collects the raw `OutPoint` at `index` (`OutPoint::COINBASE` for coinbase).
    pub fn collect_one_raw_at(&self, index: usize) -> Option<OutPoint> {
        let txout = self.source().collect_one_at(index)?;
        self.resolve_txout(txout)
    }
}

#[derive(Traversable)]
pub struct InputsVecs<M: StorageMode = Rw> {
    /// Global zero-based transaction-input index in canonical blockchain order.
    /// At `height`, this is where the block begins and equals the number of
    /// inputs in preceding blocks; at `tx_index`, it identifies the
    /// transaction's first input.
    #[traversable(lead = leads::FIRST_INPUT)]
    pub first_txin_index: M::Stored<PcoVec<Height, TxInIndex, Budgeted>>,
    /// Previous-output reference encoded as the global transaction index and
    /// zero-based output position within that transaction; null for a coinbase
    /// input, which spends none.
    #[traversable(lead = "Output spent, by transaction and place: the coin an input spends, named by the transaction that made it and its place there.")]
    pub outpoint: LazyOutPointVec,
    /// The output the input spends; null for a coinbase input.
    // Stored as `u64::MAX` for a coinbase input.
    #[traversable(lead = "Output spent: the number of the output an input spends.")]
    pub txout_index: Compact<PcoVec<TxInIndex, TxOutIndex>, Option<TxOutIndex>, M>,
    /// The transaction containing the input.
    #[traversable(lead = "Transaction of an input: the number of the transaction it belongs to.")]
    pub tx_index: M::Stored<PcoVec<TxInIndex, TxIndex>>,
    /// Co-located input metadata (`value`, `output_type`) stored in an ANS-free `PackedVec`.
    /// Coinbase inputs store `value = Sats::MAX` and `output_type = OutputType::UnknownScript`.
    #[traversable(hidden)]
    pub row: M::Stored<PackedVec<TxInIndex, InputRow>>,
    /// Bitview's locking-script classification of an output. At `txout_index`, this
    /// classifies the indexed output; at `txin_index`, it classifies the
    /// previous output spent by the input. Coinbase inputs use `unknown_script`.
    #[traversable(lead = leads::OUTPUT_KIND)]
    pub output_type: LazyVec<TxInIndex, OutputType, InputRow>,
    /// Zero-based index within Bitview's collection of the output's type. At
    /// `txout_index`, this identifies the indexed output; at `txin_index`, it
    /// identifies the previous output spent by the input, null for a coinbase
    /// input. Address types index distinct addresses, while other types index
    /// outputs in canonical order.
    // Stored as `u32::MAX` for a coinbase input.
    #[traversable(lead = leads::OUTPUT_NUMBER_IN_ITS_KIND)]
    pub type_index: Compact<PcoVec<TxInIndex, TypeIndex>, Option<TypeIndex>, M>,
    /// Value of the output the input spends, in satoshis; 0 for a coinbase input, which
    /// spends none.
    #[traversable(accumulation = Flow)]
    #[traversable(lead = "Value of an input: the bitcoin in the coin it spends.")]
    pub value: LazyVec<TxInIndex, Sats, InputRow>,
}

impl InputsVecs {
    pub fn import(db: &Database, version: Version, resolver: TxOutResolver) -> Result<Self> {
        let (first_txin_index, txout_index, tx_index, row, type_index) = parallel_import! {
            first_txin_index = PcoVec::import(db, "first_txin_index", version),
            txout_index = PcoVec::import(db, "spent_txout_index", version),
            tx_index = PcoVec::import(db, "input_tx_index", version),
            row = PackedVec::import(db, "input_row", version),
            type_index = PcoVec::import(db, "type_index", version),
        };
        let outpoint = LazyMappedVec::new("outpoint", version, &txout_index, resolver);
        let row_ro = row.read_only_boxed_clone();
        let output_type =
            LazyVec::transformed::<InputRowType>("output_type", Version::ZERO, row_ro.clone());
        let value =
            LazyVec::transformed::<InputRowPublishedValue>("input_value", Version::ZERO, row_ro);
        Ok(Self {
            first_txin_index,
            outpoint,
            txout_index: Compact::named_with::<CoinbaseSpendsNothing>(
                txout_index,
                "spent_txout_index",
            ),
            tx_index,
            row,
            output_type,
            type_index: Compact::named_with::<CoinbaseSpendsNothing>(type_index, "type_index"),
            value,
        })
    }
}
