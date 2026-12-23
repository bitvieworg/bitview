use bitview_traversable::{State, Traversable};
use bitview_primitives::{Count, CountSigned, Height, PartsPerMillionSigned64, Version};
use derive_more::{Deref, DerefMut};
use vecdb::{Ident, ReadableCloneableVec};

use crate::{IndexSources, LazyPerBlock, LazyRollingDeltasFromHeight, shapes::Windows};

#[derive(Clone, Deref, DerefMut, Traversable)]
#[traversable(client = "WithDelta")]
pub struct LazyPerBlockWithDeltas {
    #[deref]
    #[deref_mut]
    value: LazyPerBlock<Count, State>,
    #[traversable(lead = "Change in a count: how much the number of coins or addresses changed over the period. Above 0, there are more than when it began; below 0, fewer.")]
    delta: LazyRollingDeltasFromHeight<Count, CountSigned, PartsPerMillionSigned64>,
}

impl LazyPerBlockWithDeltas {
    pub fn from_height_source(
        name: &str,
        version: Version,
        source: &(impl ReadableCloneableVec<Height, Count> + ?Sized),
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
