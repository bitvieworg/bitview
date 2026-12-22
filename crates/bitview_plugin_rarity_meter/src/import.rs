use bitview_plugin::ImportContext;
use bitview_plugin_coinflow::Vecs as CoinflowVecs;
use bitview_plugin_cointime::Vecs as CointimeVecs;
use bitview_plugin_holders::Vecs as HoldersVecs;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_plugin_price::Vecs as PriceVecs;
use bitview_vecs::OpenDayBook;
use bitview_error::Result;

use crate::{CYCLE, FULL, LOCAL, PowerLaw, STORAGE, Vecs, components, extremes, inner, pendulum};

impl Vecs {
    pub fn import(
        context: ImportContext<'_>,
        mappings: &MappingsVecs,
        holders: &HoldersVecs,
        cointime: &CointimeVecs,
        coinflow: &CoinflowVecs,
        price: &PriceVecs,
        open_days: &OpenDayBook,
    ) -> Result<Self> {
        let db = STORAGE.open_database(context, 100_000)?;
        let version = STORAGE.schema_version();
        let this = Self {
            components: components::Components::import(
                &db, version, mappings, holders, cointime, coinflow, price,
            )?,
            extremes: extremes::Extremes::import(&db, version, mappings, holders)?,
            full: inner::RarityMeterInner::import(&db, FULL, version, mappings)?,
            local: inner::RarityMeterInner::import(&db, LOCAL, version, mappings)?,
            cycle: inner::RarityMeterInner::import(&db, CYCLE, version, mappings)?,
            pendulum: pendulum::Pendulum::import(
                &db, version, mappings, cointime, coinflow, price, open_days,
            )?,
            power_law: PowerLaw::import(&db, version, mappings, open_days)?,
            db,
        };
        STORAGE.finalize_database(&this.db)?;
        Ok(this)
    }
}
