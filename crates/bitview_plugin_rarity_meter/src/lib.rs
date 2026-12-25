#![doc = env!("CARGO_PKG_DESCRIPTION")]

mod also;
mod band;
mod block_decay_percentiles;
mod component;
mod component_price;
mod components;
mod compute;
mod dependencies;
mod extreme;
mod extremes;
mod import;
mod inner;
mod lazy_component;
mod pendulum;
mod power_law;

pub use dependencies::Dependencies;

use bitview_plugin::{Plugin, PluginId, PluginStorage, SeriesAlias};
use bitview_traversable::Traversable;
use bitview_primitives::Version;
use vecdb::{Database, Rw, StorageMode};

use band::{Band, MeasureBand, MeterBand};
use block_decay_percentiles::{BlockDecayPercentiles, START_HEIGHT};
use component::Component;
use components::Components;
use extremes::Extremes;
use inner::RarityMeterInner;
use pendulum::Pendulum;
use power_law::PowerLaw;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("rarity_meter"), Version::new(19));
pub const ID: PluginId = STORAGE.id();

/// The three meters' ids.
const FULL: &str = "rarity_meter";
const LOCAL: &str = "local_rarity_meter";
const CYCLE: &str = "cycle_rarity_meter";

/// The ids the plugin's series answer to besides their own.
fn aliases() -> Vec<SeriesAlias> {
    let mut aliases = pendulum::aliases();
    aliases.extend([FULL, LOCAL, CYCLE].into_iter().flat_map(inner::aliases));
    aliases
}

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Price, group = Rarity, aliases = aliases(), also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,

    /// Rarity Meter reference price. A UTXO's creation price is Bitcoin's spot
    /// price when that output was created. Realized price is
    /// `sum(creation price x unspent sats) / sum(unspent sats)`; capitalized
    /// price instead weights by creation-date value and is
    /// `sum(creation price squared x unspent sats) / sum(creation price x
    /// unspent sats)`.
    #[traversable(priced)]
    components: Components<M>,
    #[traversable(priced)]
    extremes: Extremes<M>,
    /// Full Rarity Meter: the local and cycle meters' 16 reference models together,
    /// showing how unusual spot price is for any of them.
    #[traversable(priced)]
    #[traversable(lead = "Rarity Meter: how rare the price is, by any of its 16 reference prices.")]
    full: RarityMeterInner<M>,
    /// Local Rarity Meter, young-coin positioning: the short-term holders' and
    /// under-six-month cohorts' realized and capitalized prices and the short-term
    /// holders' BTC- and USD-weighted median creation prices.
    #[traversable(priced)]
    #[traversable(lead = "Rarity Meter, short-term: how rare the price is against what young coins cost, also called the local meter.")]
    local: RarityMeterInner<M>,
    /// Cycle Rarity Meter, long-cycle valuation: the all-chain realized and
    /// capitalized prices, the all-chain and mobile supply's BTC- and USD-weighted median
    /// creation prices, the vaulted price, True Market Mean, and the awake and mobile
    /// realized prices.
    #[traversable(priced)]
    #[traversable(lead = "Rarity Meter, long-term: how rare the price is against what the whole supply cost, over the cycle, also called the cycle meter.")]
    cycle: RarityMeterInner<M>,
    /// Pendulum (bitview.space/pendulum): the price against what young and old coins cost.
    #[traversable(priced)]
    #[traversable(lead = "Pendulum: where the price sits against what young and old coins cost.")]
    #[traversable(group = Pendulum)]
    pendulum: Pendulum<M>,
    // Growth (bitview.space/growth) draws these, over the floor line Bottoms ranks first.
    #[traversable(flatten)]
    #[traversable(group = LongTermLines)]
    power_law: PowerLaw<M>,
}
