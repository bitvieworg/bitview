use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_traversable::{State, Traversable};
use bitview_vecs::{CachedSeries, LazyFiatPerBlock, import_cached};
use bitview_error::Result;
use bitview_primitives::{Cents, Version};
use vecdb::{Database, Rw, StorageMode, WritableVec};

/// One cohort's fiat amount, stored in cents as `{name}_cents` and shown in every fiat unit.
#[derive(Traversable)]
pub struct Fiat<M: StorageMode = Rw> {
    #[traversable(flatten)]
    value: LazyFiatPerBlock<Cents, State>,
    #[traversable(hidden)]
    pub stored: CachedSeries<Cents, M>,
}

impl Fiat {
    pub(crate) fn import(
        db: &Database,
        name: &str,
        version: Version,
        mappings: &MappingsVecs,
    ) -> Result<Self> {
        let stored = import_cached(db, &format!("{name}_cents"), version + Version::TWO, mappings)?;
        let value = LazyFiatPerBlock::from_cents_source(name, version, &stored, mappings);
        Ok(Self { value, stored })
    }

    #[inline(always)]
    pub(crate) fn push(&mut self, value: Cents) {
        self.stored.push(value);
    }
}
