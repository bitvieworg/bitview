use bitview_cohort::{AgeAggregate, AgeAggregateId};
use bitview_distribution::{
    GroupTotals, WeightedCohortSources,
    metrics::{WeightedCohort, derived::remainder},
};
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_vecs::{LazySpotValuePerBlock, LazyWindowStartVec, shapes::Windows};
use bitview_error::Result;
use bitview_primitives::{Cents, Height, Version};
use vecdb::{Database, ReadableBoxedVec};

use super::{CohortVecs, ImmobileVecs, Vecs};

impl Vecs {
    /// `groups`: each holder group's supply and realized cap, of which its mobile coins are a part.
    pub(crate) fn import(
        db: &Database,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        spot_price: &ReadableBoxedVec<Height, Cents>,
        groups: &AgeAggregate<GroupTotals>,
    ) -> Result<Self> {
        let sources = WeightedCohortSources::import(db, "mobile", version, mappings)?;
        let cohorts = AgeAggregate::try_from_fn(|id| {
            CohortVecs::new(
                db,
                id,
                version,
                &sources,
                mappings,
                window_starts,
                spot_price,
                id.select(groups),
            )
        })?;
        Ok(Vecs { cohorts, sources })
    }
}

impl CohortVecs {
    #[allow(clippy::too_many_arguments)]
    fn new(
        db: &Database,
        id: AgeAggregateId,
        version: Version,
        sources: &WeightedCohortSources,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        spot_price: &ReadableBoxedVec<Height, Cents>,
        group: &GroupTotals,
    ) -> Result<Self> {
        Ok(Self {
            mobile: WeightedCohort::import(
                db,
                id,
                "mobile",
                version,
                sources,
                mappings,
                window_starts,
                spot_price,
                group,
            )?,
            immobile: ImmobileVecs {
                supply: LazySpotValuePerBlock::from_combined(
                    &id.metric_name("immobile_supply"),
                    version,
                    &group.supply,
                    id.select(&sources.weighted_supply),
                    remainder,
                    mappings,
                    spot_price,
                ),
            },
        })
    }
}
