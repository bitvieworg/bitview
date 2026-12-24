#![doc = include_str!("../README.md")]

mod accounting;
mod activity;
mod adjusted_sopr;
mod also;
mod capital;
mod columns;
mod compute;
mod cost_basis;
mod day_models;
mod dependencies;
mod has;
mod import;
mod metrics;
mod realized;
mod realized_to_market_cap;
mod section;
mod sources;
mod split;
mod supply;

pub use dependencies::Dependencies;
pub use has::HasHolders;
pub use metrics::{All, Kind, Metrics, Old, Young};

use bitview_cohort::AgeAggregate;
use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_traversable::Traversable;
use bitview_primitives::{Cents, Height, Sats, Version};
use vecdb::{Database, ReadableBoxedVec, Rw, StorageMode};

use columns::Columns;
use day_models::DayModels;
use realized_to_market_cap::RealizedToMarketCap;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("holders"), Version::new(5));
pub const ID: PluginId = STORAGE.id();

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Holders, also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    #[traversable(flatten)]
    pub cohorts: AgeAggregate<Metrics<Young, M>, Metrics<All, M>, Metrics<Old, M>>,
    /// What the block loop writes for each group, its series' sources.
    #[traversable(hidden)]
    columns: AgeAggregate<Columns<M>>,
    #[traversable(flatten)]
    day_models: DayModels<M>,
    #[traversable(priced, group = Realized)]
    realized_to_market_cap: RealizedToMarketCap,
    #[traversable(skip)]
    all_supply: ReadableBoxedVec<Height, Sats>,
    #[traversable(skip)]
    all_market_cap: ReadableBoxedVec<Height, Cents>,
}
