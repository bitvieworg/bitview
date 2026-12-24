use bitview_primitives::choices;
use bitview_compute::{FixedRatio, NumericValue};
use bitview_traversable::{AtLastBlock, Traversable};
use bitview_primitives::{Height, Version};
use derive_more::{Deref, DerefMut};
use schemars::JsonSchema;
use vecdb::{Ident, ReadableCloneableVec};

use crate::{IndexSources, LazyPerBlock, LazyRollingDeltasFromHeight, shapes::Windows};

#[derive(Clone, Deref, DerefMut, Traversable)]
#[traversable(client = "WithDelta")]
#[traversable(choice = choices::SHOWN)]
pub struct LazyPerBlockWithDeltas<S, W, C, B>
where
    S: NumericValue + JsonSchema + Into<f64>,
    W: AtLastBlock,
    C: NumericValue + JsonSchema + From<f64>,
    B: FixedRatio + From<f64>,
{
    #[deref]
    #[deref_mut]
    #[traversable(choice = "how many")]
    value: LazyPerBlock<S, W>,
    #[traversable(lead = "Count change: how much the number of coins or addresses changed over the period. Above 0, there are more than when it began; below 0, fewer.")]
    #[traversable(choice = "change")]
    delta: LazyRollingDeltasFromHeight<S, C, B>,
}

impl<S, W, C, B> LazyPerBlockWithDeltas<S, W, C, B>
where
    S: NumericValue + JsonSchema + Into<f64>,
    W: AtLastBlock,
    C: NumericValue + JsonSchema + From<f64>,
    B: FixedRatio + From<f64>,
{
    pub fn from_height_source(
        name: &str,
        version: Version,
        source: &(impl ReadableCloneableVec<Height, S> + ?Sized),
        delta_version_offset: Version,
        indexes: &IndexSources,
        window_starts: &Windows<&impl ReadableCloneableVec<Height, Height>>,
    ) -> Self {
        let value = LazyPerBlock::from_height_source::<Ident>(name, version, source, indexes);
        let delta = LazyRollingDeltasFromHeight::new(
            &format!("{name}_delta"),
            version + delta_version_offset,
            &value.height,
            window_starts,
            indexes,
        );
        Self { value, delta }
    }
}
