use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::PriceRatio;
use bitview_vecs::{LazyPerBlock, PriceWithRatio, import_cached};
use bitview_error::Result;
use bitview_primitives::Version;
use vecdb::{Database, Ident};

use super::{
    Vecs,
    periods::{Periods, SmaPeriods},
    sma::{PiCycle, SmaVecs},
    vecs::StoredAverage,
};

const SMA_VERSION: Version = Version::new(4);
const EMA_VERSION: Version = Version::new(4);

impl StoredAverage {
    fn import(
        db: &Database,
        name: &str,
        version: Version,
        mappings: &MappingsVecs,
    ) -> Result<Self> {
        let cents = import_cached(db, &format!("{name}_cents_source"), version, mappings)?;
        Ok(Self {
            price: PriceWithRatio::import(db, name, version, &cents, mappings)?,
            cents,
        })
    }
}

impl Vecs {
    pub(crate) fn import(db: &Database, version: Version, mappings: &MappingsVecs) -> Result<Self> {
        let sma_version = version + SMA_VERSION;
        let periods = SmaPeriods::try_from_fn(|suffix, _| {
            StoredAverage::import(db, &format!("price_sma_{suffix}"), sma_version, mappings)
        })?;
        let mayer_multiple = LazyPerBlock::from_lazy::<Ident, PriceRatio>(
            "mayer_multiple",
            sma_version,
            &periods._200d.price.relative.ratio,
        );
        let pi_cycle = PiCycle::new(sma_version, &periods, mappings);
        let ema_version = version + EMA_VERSION;
        let ema = Periods::try_from_fn(|suffix, _| {
            StoredAverage::import(db, &format!("price_ema_{suffix}"), ema_version, mappings)
        })?;
        Ok(Vecs {
            sma: SmaVecs {
                periods,
                mayer_multiple,
            },
            pi_cycle,
            ema,
        })
    }
}
