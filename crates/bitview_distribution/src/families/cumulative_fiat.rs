use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_traversable::Traversable;
use bitview_vecs::{
    CumulativeSource, LazyFiatPerBlockCumulativeWithSums, LazyWindowStartVec,
    shapes::Windows,
};
use bitview_error::Result;
use bitview_primitives::{Cents, Version};
use vecdb::{Database, Rw, StorageMode};

/// One cohort's fiat flow, stored as its running total `{name}_cumulative_cents`.
#[derive(Traversable)]
pub struct CumulativeFiat<M: StorageMode = Rw> {
    #[traversable(flatten)]
    value: LazyFiatPerBlockCumulativeWithSums<Cents>,
    #[traversable(hidden)]
    pub stored: CumulativeSource<Cents, M>,
}

impl CumulativeFiat {
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        let stored = CumulativeSource::import(
            db,
            &format!("{name}_cumulative_cents"),
            version + Version::TWO,
            mappings,
        )?;
        let value = LazyFiatPerBlockCumulativeWithSums::from_cumulative_cents_source(
            name,
            version,
            stored.cumulative_source(),
            mappings,
            window_starts,
        );
        Ok(Self { value, stored })
    }

    #[inline(always)]
    pub fn push_block(&mut self, value: Cents) {
        self.stored.push_block(value);
    }
}
