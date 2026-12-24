use bitview_cohort::{AgeRange, CohortContext};
use bitview_plugin_age::Vecs as AgeVecs;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_vecs::{
    LazyIndexedVec, LazyPerBlock, LazySpotValuePerBlock, PerBlock, import_cached,
    ops::BoundedToRatio,
};
use bitview_error::Result;
use bitview_primitives::{BoundedRatio, Cents, Height, PerDay, Version};
use vecdb::{Database, ReadableBoxedVec};

use super::{RangeVecs, SideVecs, Vecs};

impl Vecs {
    pub(crate) fn import(
        db: &Database,
        version: Version,
        mappings: &MappingsVecs,
        spot_price: &ReadableBoxedVec<Height, Cents>,
        age: &AgeVecs,
    ) -> Result<Self> {
        let ranges = AgeRange::try_from_fn(|id| -> Result<_> {
            let name = CohortContext::Utxo.full_name(id.cohort());
            let name = |metric: &str| format!("{name}_{metric}");
            let mobility_source = import_cached(
                db,
                &name("mobility_bounded_source"),
                version,
                mappings,
            )?;
            let spending_rate = PerBlock::import(db, &name("spending_rate"), version, mappings)?;
            // The model weighs every age from the start; the series begins with the age's coins.
            let mobility = LazyIndexedVec::new(
                &name("mobility_since_first_coin"),
                version,
                &mobility_source,
                &spending_rate.height,
                |_, mobility, rate: PerDay| if rate.is_nan() { BoundedRatio::NAN } else { mobility },
            );
            let supply = &id.select(&age.ranges).supply.total.stored;
            Ok(RangeVecs {
                spending_rate,
                spending_exposure: PerBlock::import(
                    db,
                    &name("spending_exposure"),
                    version + Version::ONE,
                    mappings,
                )?,
                mobility: LazyPerBlock::from_height_source::<BoundedToRatio>(
                    &name("mobility"),
                    version,
                    &mobility,
                    mappings,
                ),
                mobile: SideVecs {
                    supply: LazySpotValuePerBlock::from_weighted_supply::<false>(
                        &name("mobile_supply"),
                        version,
                        supply,
                        &mobility_source,
                        mappings,
                        spot_price,
                    ),
                },
                immobile: SideVecs {
                    supply: LazySpotValuePerBlock::from_weighted_supply::<true>(
                        &name("immobile_supply"),
                        version,
                        supply,
                        &mobility_source,
                        mappings,
                        spot_price,
                    ),
                },
                mobility_source,
            })
        })?;
        Ok(Vecs { ranges })
    }
}
