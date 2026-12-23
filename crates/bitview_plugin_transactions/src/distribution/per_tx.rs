use bitview_compute::{ComputedVecValue, NumericValue};
use bitview_traversable::Traversable;
use bitview_error::Result;
use bitview_primitives::TxIndex;
use schemars::JsonSchema;
use vecdb::{Database, ImportableVec, PcoVec, Rw, StorageMode, Version};

use bitview_vecs::IndexSources;

use super::{Ranking, TxDistribution};

/// A stored per-transaction value (`tx`) beside its per-block distribution. Its lead is left open, and ends in the
/// leads of the two: "Transaction fee: what a transaction paid miners,".
#[derive(Traversable)]
pub struct PerTxDistribution<T, M: StorageMode = Rw>
where
    T: ComputedVecValue + PartialOrd + JsonSchema,
{
    #[traversable(lead = "one figure each.")]
    pub tx: M::Stored<PcoVec<TxIndex, T>>,
    // A block's statistics are read at a point, whatever the transactions' own values are.
    #[traversable(flatten, accumulation = Level)]
    pub distribution: TxDistribution<T, M>,
}

impl<T> PerTxDistribution<T>
where
    T: NumericValue + JsonSchema + Ord,
{
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        indexes: &IndexSources,
        ranking: Ranking,
    ) -> Result<Self> {
        Ok(Self {
            tx: PcoVec::import(db, name, version)?,
            distribution: TxDistribution::import(db, name, version, indexes, ranking)?,
        })
    }
}
