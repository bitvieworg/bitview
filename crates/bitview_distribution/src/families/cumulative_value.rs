use std::ops::AddAssign;

use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_traversable::Traversable;
use bitview_vecs::{
    CumulativeSource, LazyValuePerBlockCumulativeRolling, LazyWindowStartVec, shapes::Windows,
    total_from_first_price,
};
use bitview_error::Result;
use bitview_primitives::{Cents, Height, Sats, Version};
use vecdb::{Database, PcoVecValue, ReadableBoxedVec, ReadableCloneableVec, Rw, StorageMode};

/// The stored running total of the flow `name` in `unit` (`sats`, `cents`).
fn import_total<T: PcoVecValue + AddAssign + Default>(
    db: &Database,
    name: &str,
    unit: &str,
    version: Version,
    mappings: &MappingsVecs,
) -> Result<CumulativeSource<T>> {
    let name = format!("{name}_cumulative_{unit}");
    CumulativeSource::import(db, &name, version + Version::TWO, mappings)
}

/// One cohort's flow of bitcoin, stored as running totals `{name}_cumulative_{sats,cents}`.
#[derive(Traversable)]
pub struct CumulativeValue<M: StorageMode = Rw> {
    #[traversable(flatten)]
    pub value: LazyValuePerBlockCumulativeRolling,
    #[traversable(hidden)]
    pub sats: CumulativeSource<Sats, M>,
    #[traversable(hidden)]
    pub cents: CumulativeSource<Cents, M>,
}

impl CumulativeValue {
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        Self::import_read(db, name, version, mappings, window_starts, |sats| {
            sats.cumulative_source().read_only_boxed_clone()
        })
    }

    /// One whose bitcoin is served from the first price on: the stored total holds all of it.
    pub fn import_from_first_price(
        db: &Database,
        name: &str,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        Self::import_read(db, name, version, mappings, window_starts, |sats| {
            let name = format!("{name}_cumulative_sats_source");
            total_from_first_price(&name, sats.cumulative_source()).read_only_boxed_clone()
        })
    }

    /// `read` gives the total the satoshis are served from, of the stored one.
    fn import_read(
        db: &Database,
        name: &str,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        read: impl FnOnce(&CumulativeSource<Sats>) -> ReadableBoxedVec<Height, Sats>,
    ) -> Result<Self> {
        let sats = import_total::<Sats>(db, name, "sats", version, mappings)?;
        let cents = import_total::<Cents>(db, name, "cents", version, mappings)?;
        let value = LazyValuePerBlockCumulativeRolling::from_cumulative_sources(
            name,
            version,
            &read(&sats),
            cents.cumulative_source(),
            mappings,
            window_starts,
        );
        Ok(Self { value, sats, cents })
    }

    #[inline(always)]
    pub fn push_block(&mut self, sats: Sats, cents: Cents) {
        debug_assert!(!cents.is_nan(), "NaN cohort value");
        self.sats.push_block(sats);
        self.cents.push_block(cents);
    }
}

/// One cohort's flow of bitcoin whose satoshis' running total is read from `sats` and whose cents'
/// is stored as `{name}_cumulative_cents`: the side of a split read as what the other leaves, its
/// cents still stored because each side is valued and rounded on its own.
#[derive(Traversable)]
pub struct CumulativeValueCents<M: StorageMode = Rw> {
    #[traversable(flatten)]
    value: LazyValuePerBlockCumulativeRolling,
    #[traversable(hidden)]
    pub cents: CumulativeSource<Cents, M>,
}

impl CumulativeValueCents {
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        sats: &impl ReadableCloneableVec<Height, Sats>,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        let cents = import_total::<Cents>(db, name, "cents", version, mappings)?;
        let value = LazyValuePerBlockCumulativeRolling::from_cumulative_sources(
            name,
            version,
            sats,
            cents.cumulative_source(),
            mappings,
            window_starts,
        );
        Ok(Self { value, cents })
    }

    #[inline(always)]
    pub fn push_block(&mut self, cents: Cents) {
        debug_assert!(!cents.is_nan(), "NaN cohort value");
        self.cents.push_block(cents);
    }
}
