use bitview_cohort::AgeAggregate;
use bitview_distribution::GroupTotals;
use bitview_plugin::ImportContext;
use bitview_plugin_age::Vecs as AgeVecs;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_plugin_price::Vecs as PriceVecs;
use bitview_vecs::{LazyWindowStartVec, shapes::Windows};
use bitview_error::Result;
use bitview_primitives::Version;
use vecdb::ReadableCloneableVec;

use crate::{AgeRangeVecs, AggregateVecs, STORAGE, Vecs};

impl Vecs {
    pub fn import(
        context: ImportContext<'_>,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        prices: &PriceVecs,
        groups: &AgeAggregate<GroupTotals>,
        age: &AgeVecs,
    ) -> Result<Self> {
        let db = STORAGE.open_database(context, 250_000)?;
        let version = STORAGE.schema_version() + Version::ONE;
        let spot_price = prices.spot.cents.height.read_only_boxed_clone();

        let age_ranges = AgeRangeVecs::import(&db, version, mappings, &spot_price, age)?;
        let aggregate = AggregateVecs::import(
            &db,
            version + Version::ONE,
            mappings,
            window_starts,
            &spot_price,
            groups,
        )?;
        let this = Self {
            db,
            urpd_walk: Default::default(),
            cost_basis_scratch: Default::default(),
            age_ranges,
            aggregate,
        };
        STORAGE.finalize_database(&this.db)?;
        Ok(this)
    }
}
