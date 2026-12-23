use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_traversable::Traversable;
use bitview_vecs::{CumulativeRolling, LazyWindowStartVec, shapes::Windows};
use bitview_error::Result;
use bitview_primitives::{TxIndex, VSize, Version, Weight32};
use vecdb::{Convert, Database, LazyVec, ReadableCloneableVec, Rw, StorageMode};

use crate::distribution::{Ranking, TxDistribution};

/// `tx_vsize` is each transaction's size by transaction and their sum by period: one id, so one lead.
const EACH_OR_ALL: &str = "one figure each, or all of them added up over the period.";

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(accumulation = Flow, lead = EACH_OR_ALL)]
    pub tx: LazyVec<TxIndex, VSize, Weight32>,
    // Filled by the fee pass, from the vsizes it reads.
    /// The statistics count each of the block's transactions equally, coinbase included, at
    /// mempool.space's ranks (min the first, max the last, percentile `p` at
    /// `sorted[max(0, floor(n * p) - 1)]`).
    #[traversable(flatten)]
    pub(crate) distribution: TxDistribution<VSize, M>,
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
    ) -> Result<Self> {
        Ok(Self {
            tx: LazyVec::transformed::<Convert>(
                "tx_vsize",
                version,
                indexer.vecs().transactions.weight.read_only_boxed_clone(),
            ),
            distribution: TxDistribution::import(
                db,
                "tx_vsize",
                version,
                mappings,
                Ranking::Counted,
            )?,
            total: CumulativeRolling::import(db, "tx_vsize", version, mappings, window_starts)?,
        })
    }
}
