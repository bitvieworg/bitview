use bitview_error::Result;
use bitview_primitives::{Count, Height, Version};
use bitview_traversable::Traversable;
use schemars::JsonSchema;
use vecdb::{Database, ImportableVec, PcoVec, PcoVecValue, ReadableCloneableVec, Rw, StorageMode};

use crate::{
    AggResolutions, Among, BlockSeries, IndexSources, LazyIndexedVec, OfBlocks,
};

/// A stored extreme per block and the highest or lowest of a period's blocks, as `W` says.
#[derive(Traversable)]
#[traversable(merge)]
pub struct PerBlockExtreme<T, W, M: StorageMode = Rw>
where
    T: PcoVecValue + Ord + JsonSchema,
    W: OfBlocks,
{
    #[traversable(period = W)]
    pub height: BlockSeries<T, M>,
    #[traversable(flatten, period = W)]
    periods: Box<AggResolutions<Option<T>, Option<T>, Among<W>>>,
}

impl<T, W> PerBlockExtreme<T, W>
where
    T: PcoVecValue + Ord + JsonSchema,
    W: OfBlocks,
{
    /// `measured` gives a block's value with its transaction count, none for a block without a
    /// transaction to measure: what it stores then says nothing of its period.
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        indexes: &IndexSources,
        tx_count: &impl ReadableCloneableVec<Height, Count>,
        measured: fn(Height, T, Count) -> Option<T>,
    ) -> Result<Self> {
        let height = PcoVec::import(db, name, version)?;
        let measured = LazyIndexedVec::new(name, version, &height, tx_count, measured);
        let periods =
            AggResolutions::aggregate(name, version, &measured.read_only_boxed_clone(), indexes);
        Ok(Self {
            height,
            periods: Box::new(periods),
        })
    }
}
