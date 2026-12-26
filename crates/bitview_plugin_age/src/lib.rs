#![doc = include_str!("../README.md")]

mod accounting_sources;
mod also;
mod compute;
mod has;
mod import;
mod live;
mod metrics;
mod rhodl;
mod state;
mod unmoved;
mod unspent;

pub use accounting_sources::AccountingSources;
pub use compute::AgeConsumer;
pub use has::HasAge;
pub use metrics::RangeVecs;

use bitview_cohort::{AgeRange, ByHalvingEpoch, Vintage};
use bitview_distribution::metrics::CreationCohort;
use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_primitives::{CoinBlocks, Ratio};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{CachedSeries, LazyPerBlock, PerBlockCumulativeRolling};
use bitview_primitives::{Cents, Height, Sats, Version};
use vecdb::{Database, ReadableBoxedVec, ReadableVec, Rw, StorageMode};

use live::LiveState;
use unmoved::Unmoved;
use unspent::Unspent;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("age"), Version::new(52));
pub const ID: PluginId = STORAGE.id();

/// Age-derived metrics and resident state, independent of address state. Members first:
/// each UTXO age range, halving epoch and creation year holds its own series.
#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Holders, also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    live: M::WriteOnly<Option<LiveState>>,
    #[traversable(skip)]
    all_supply: ReadableBoxedVec<Height, Sats>,
    /// The capital of every age range together, each cohort's capital share's denominator.
    #[traversable(hidden)]
    all_capital: CachedSeries<Cents, M>,
    /// Ages run on monotonic block time, the running maximum of block-header times.
    pub ranges: Box<AgeRange<RangeVecs<M>>>,
    /// Ages run on monotonic block time, the running maximum of block-header times, and a year is
    /// 365 days.
    unmoved: Box<Unmoved>,
    /// A life table, not a count of the bitcoin that did stay that long: at old ages the two are far
    /// apart, as little bitcoin is old enough yet. Every output counts by its bitcoin, miners'
    /// rewards included, and again each time it moves. Over all blocks so far, one age range after
    /// the other: of the bitcoin that entered a range, the part that got through it unspent. What is
    /// still in a range counts there as half, the usual rule, as it is on average about halfway
    /// through. Null until some bitcoin has stayed unspent that long. The part of today's bitcoin
    /// unmoved for that long is another figure, such as `age_over_1y_supply_share`. Ages run on
    /// monotonic block time, the running maximum of block-header times; a month is 30 days and a
    /// year 365.
    #[traversable(lead = "Still unspent after a given time: of 100 bitcoin received, change included, how many would stay unspent that long if each age were spent as often as it has been since 2009. Here, after")]
    #[traversable(group = Readiness)]
    unspent: Box<Unspent>,
    /// Realized HODL (RHODL) ratio: realized cap of the 1d–1w band divided by
    /// realized cap of the 1y–2y band (1y–18m plus 18m–2y), weighted by market
    /// age in fractional days since 2009-01-03 UTC. The young band's weight is elapsed
    /// market days and the older band's weight is 1; no band-width weighting.
    /// Coin ages use monotonic block time, and 1y–2y means 365–730 days.
    /// Null when the older band's realized cap is zero.
    #[traversable(priced)]
    #[traversable(lead = "RHODL ratio: young coins' realized value against older coins', weighted by the market's age.")]
    #[traversable(group = EveryCoin)]
    rhodl_ratio: LazyPerBlock<Ratio, State>,
    halving_epochs: Box<ByHalvingEpoch<CreationCohort<M>>>,
    /// Years are UTC calendar years of the creation block's monotonic time, the running maximum of
    /// block-header times.
    #[traversable(lead = "Coins last moved in")]
    vintages: Box<Vintage<CreationCohort<M>>>,
    /// Coinblocks destroyed by each block: each spent output's BTC value
    /// multiplied by the blocks it stayed unspent. Published by cointime, beside the coinblocks
    /// created and stored.
    #[traversable(hidden)]
    pub coinblocks_destroyed: PerBlockCumulativeRolling<CoinBlocks, M>,
}

impl<M: StorageMode> Vecs<M> {
    /// The total supply each cohort's share divides.
    pub fn all_supply(&self) -> &ReadableBoxedVec<Height, Sats> {
        &self.all_supply
    }

    /// The capital of every age range together: all unspent outputs at their creation price.
    pub fn all_capital(&self) -> &CachedSeries<Cents, M> {
        &self.all_capital
    }

    /// Each age range's supply in sats.
    pub fn age_supplies(&self) -> AgeRange<&impl ReadableVec<Height, Sats>> {
        AgeRange::from_fn(|id| &id.select(&self.ranges).supply.total.value.sats.height)
    }
}
