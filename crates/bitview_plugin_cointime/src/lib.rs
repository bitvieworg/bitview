#![doc = env!("CARGO_PKG_DESCRIPTION")]

mod activity;
mod adjusted;
mod age_range;
mod aggregate;
mod also;
mod cap;
mod compute;
mod dependencies;
mod has;
mod import;
mod prices;
mod reserve_risk;
mod supply;
mod value;
mod weights;

pub use dependencies::Dependencies;
pub use has::HasCointime;

use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_traversable::Traversable;
use bitview_urpd::{CostBasisScratch, UrpdWalk};
use bitview_primitives::Version;
use vecdb::{Database, Rw, StorageMode};

use activity::Vecs as ActivityVecs;
use adjusted::Vecs as AdjustedVecs;
use age_range::Vecs as AgeRangeVecs;
use aggregate::Vecs as AggregateVecs;
use cap::Vecs as CapVecs;
use prices::Vecs as PricesVecs;
use reserve_risk::Vecs as ReserveRiskVecs;
use supply::Vecs as SupplyVecs;
use value::Vecs as ValueVecs;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("cointime"), Version::new(15));
pub const ID: PluginId = STORAGE.id();

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Holders, also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    urpd_walk: M::WriteOnly<UrpdWalk>,
    cost_basis_scratch: M::WriteOnly<CostBasisScratch>,

    /// Cointime measures how long bitcoin remains unspent. One coinblock is one
    /// BTC held for one block interval; spending destroys the coinblocks that
    /// the spent outputs accumulated.
    #[traversable(group = EveryCoin)]
    activity: ActivityVecs<M>,
    /// Age-range cointime allocates creation and destruction of coin days to the
    /// UTXO ages where they occur. One coin day is one BTC held unspent for one
    /// day. An age range's wakefulness is the share of its cumulatively created
    /// coin days that spending has consumed; one minus wakefulness is the share
    /// still stored.
    #[traversable(group = Readiness)]
    pub age_ranges: AgeRangeVecs<M>,
    /// Cointime-weighted cohort metrics estimate how much of a cohort takes part
    /// in the economy at a given moment (awake). The rest (dormant) carries
    /// little weight then, but can still move. Each age range is weighted by its
    /// wakefulness, the share of its accumulated coin days that has been consumed.
    #[traversable(flatten)]
    pub aggregate: AggregateVecs<M>,
    /// Cointime's active and vaulted supply estimates split circulating supply
    /// using liveliness, the cumulative share of created coinblocks that has
    /// been destroyed.
    #[traversable(sheet = Coins, group = InUse)]
    supply: SupplyVecs,
    /// Cointime value metrics assign the represented block's spot price to
    /// coinblocks created, destroyed, or stored. One coinblock is one BTC held
    /// for one block interval; spending destroys the coinblocks accumulated by
    /// the spent outputs.
    #[traversable(group = EveryCoin)]
    #[traversable(priced)]
    value: ValueVecs<M>,
    /// Cointime capitalizations split Bitcoin's capitalization by economic
    /// activity: market capitalization into active and vaulted, and realized
    /// capitalization (each unspent output's BTC value at Bitcoin's spot price
    /// when it was created) into investor and thermo. The Cointime
    /// capitalization values the supply from cumulative destroyed value.
    #[traversable(sheet = Price, group = FromCoins)]
    caps: CapVecs<M>,
    /// Cointime reference prices translate activity-adjusted capitalization or
    /// value into a price per BTC, each beside spot's ratio to it; beside them, the
    /// lines priced from destroyed coin days and average capitalization (transferred,
    /// balanced, terminal, CVDD and delta). They are model-derived benchmarks, not
    /// traded market prices.
    #[traversable(sheet = Price, group = FromCoins)]
    pub prices: PricesVecs<M>,
    /// Cointime-adjusted rates reweight conventional supply rates by
    /// liveliness, cumulative coinblocks destroyed divided by cumulative
    /// coinblocks created.
    #[traversable(sheet = Coins, group = InUse)]
    adjusted: AdjustedVecs<M>,
    /// Reserve Risk compares spot price with the cumulative opportunity cost of
    /// holders not spending older coins; lower values mean price is low relative
    /// to that accumulated holder reserve.
    #[traversable(priced)]
    #[traversable(group = EveryCoin)]
    reserve_risk: ReserveRiskVecs<M>,
}
