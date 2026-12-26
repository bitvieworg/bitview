#![doc = env!("CARGO_PKG_DESCRIPTION")]

mod age_range;
mod aggregate;
mod also;
mod compute;
mod dependencies;
mod has;
mod import;
mod model;
mod weights;

pub use dependencies::Dependencies;
pub use has::HasCoinflow;

use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_traversable::Traversable;
use bitview_urpd::{CostBasisScratch, UrpdWalk};
use bitview_primitives::Version;
use vecdb::{Database, Rw, StorageMode};

use age_range::Vecs as AgeRangeVecs;
use aggregate::Vecs as AggregateVecs;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("coinflow"), Version::new(21));
pub const ID: PluginId = STORAGE.id();

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Holders, also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    urpd_walk: M::WriteOnly<UrpdWalk>,
    cost_basis_scratch: M::WriteOnly<CostBasisScratch>,

    /// Coinflow estimates which coins take part in the economy at a given
    /// moment, and so can weigh on the market then. It doesn't say which coins
    /// will never move. Each age range's weight is its mobility: one minus exp of
    /// negative spending exposure, the chance of being spent if coins of each age
    /// went on moving at their average rate so far, with a fitted declining tail
    /// for ages beyond the measured ranges. A weight for each moment, not a
    /// forecast: over all bitcoin, in most years so far, more was spent
    /// afterwards than it said.
    #[traversable(group = Readiness)]
    pub age_ranges: AgeRangeVecs<M>,
    /// Coinflow-weighted cohort metrics estimate how much of a cohort takes part
    /// in the economy at a given moment (mobile). The rest (immobile) carries
    /// little weight then, but can still move. Each age range is weighted by its
    /// mobility: the chance of being spent if coins of each age went on moving at
    /// their average rate so far. A weight for each moment, not a forecast: over
    /// all bitcoin, in most years so far, more was spent afterwards than it said.
    #[traversable(flatten)]
    pub aggregate: AggregateVecs<M>,
}
