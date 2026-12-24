use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_traversable::Traversable;
use bitview_vecs::{CumulativeRolling, LazyWindowStartVec, OpenPeriods, shapes::Windows};
use bitview_error::Result;
use bitview_primitives::{TxIndex, VSize, Version, Weight32};
use vecdb::{Convert, Database, LazyVec, ReadableCloneableVec, Rw, StorageMode};

use crate::distribution::{CountedDistribution, Sizes};

/// `tx_vsize` is each transaction's size by transaction and their sum by period: one id, so one lead.
const EACH_OR_ALL: &str = "Size of a transaction, in vbytes: the space a transaction takes in a block, in virtual bytes, one figure each, or all of them added up over the period.";

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(accumulation = Flow, lead = EACH_OR_ALL)]
    pub tx: LazyVec<TxIndex, VSize, Weight32>,
    // Filled by the fee pass, from the vsizes it reads.
    /// The statistics count each transaction of the block or period equally, coinbase included, at
    /// mempool.space's ranks (min the first, max the last, percentile `p` at
    /// `sorted[max(0, floor(n * p) - 1)]`).
    #[traversable(flatten)]
    #[traversable(lead = "Size of a transaction, in vbytes: the space a transaction takes in a block, in virtual bytes.")]
    pub(crate) distribution: CountedDistribution<VSize, Sizes, M>,
    // Every transaction's virtual size added up, coinbase included (undocumented, as its period
    // totals are `tx_vsize` itself at time-period indexes).
    #[traversable(flatten, lead = EACH_OR_ALL)]
    pub(crate) total: CumulativeRolling<VSize, M>,
}

impl Vecs {
    pub(crate) fn import(
        db: &Database,
        version: Version,
        indexer: &Indexer,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        book: &OpenPeriods,
    ) -> Result<Self> {
        Ok(Self {
            tx: LazyVec::transformed::<Convert>(
                "tx_vsize",
                version,
                indexer.vecs().transactions.weight.read_only_boxed_clone(),
            ),
            distribution: CountedDistribution::import(
                db,
                "tx_vsize",
                version,
                mappings,
                &mappings.height.tx_index_count,
                |_, vsize, _| Some(vsize),
                book,
            )?,
            total: CumulativeRolling::import(db, "tx_vsize", version, mappings, window_starts)?,
        })
    }
}
