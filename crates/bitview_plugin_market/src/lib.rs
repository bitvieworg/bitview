mod ath;
mod compute;
mod dependencies;
mod import;
mod moving_average;
mod power_law;
mod range;
mod returns;

pub use dependencies::Dependencies;

use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_traversable::Traversable;
use bitview_primitives::Version;
use vecdb::{Database, Rw, StorageMode};

use ath::Vecs as AthVecs;
use moving_average::Vecs as MovingAverageVecs;
use power_law::Vecs as PowerLawVecs;
use range::Vecs as RangeVecs;
use returns::Returns;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("market"), Version::new(11));
pub const ID: PluginId = STORAGE.id();

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Price)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    #[traversable(group = Extremes)]
    #[traversable(priced)]
    ath: AthVecs<M>,
    /// Bitcoin spot-price return over a trailing monotonic-time window: the
    /// represented block's price divided by the last price before the window,
    /// minus one. Positive values mean price increased and negative values mean
    /// it decreased. Null when that price is zero (before the first price) or
    /// the window starts at genesis.
    #[traversable(priced)]
    #[traversable(
        lead = "Price change: how much the price rose or fell over the period, in percent, also called its return.",
        also("price_return_24h", "This is how far bitcoin is up or down today, counted over the last 24 hours.")
    )]
    #[traversable(group = Returns)]
    returns: Returns,
    #[traversable(group = Extremes)]
    #[traversable(lead = "Range: how low and how high the price went within a period.")]
    range: RangeVecs<M>,
    #[traversable(priced)]
    #[traversable(flatten)]
    #[traversable(group = Averages)]
    moving_average: MovingAverageVecs<M>,
    #[traversable(lead = "Power laws: published long-term lines of the price against Bitcoin's age, and Sminston With's refit each day.")]
    #[traversable(group = LongTermLines)]
    power_law: PowerLawVecs<M>,
}
