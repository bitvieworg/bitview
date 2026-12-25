#![doc = include_str!("../README.md")]

mod also;
mod block;
mod checkpoint;
mod compute;
mod dependencies;
mod gini;
mod import;
mod metrics;
mod state;

pub use dependencies::Dependencies;

use bitview_cohort::{AmountRangeId, SpendableTypeId};
use bitview_distribution::{RealizedCaps, replay::LiveState};
use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_traversable::Traversable;
use bitview_vecs::CachedSeries;
use bitview_primitives::{Sats, UNDO_DEPTH, Version};
use vecdb::{Database, Rw, StorageMode};

use gini::AmountGini;
use metrics::CohortMetrics;
use state::UTXOStates;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("utxos"), Version::new(52));
pub const ID: PluginId = STORAGE.id();
const SAVED_CHECKPOINTS: u16 = UNDO_DEPTH as u16;
pub(crate) const AMOUNT_COUNT: usize = AmountRangeId::ALL.len();
pub(crate) const TYPE_COUNT: usize = SpendableTypeId::ALL.len();
const CAP_COUNT: usize = AMOUNT_COUNT + TYPE_COUNT;

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Holders, aliases = metrics::post_quantum_aliases(), also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    live: M::WriteOnly<Option<LiveState<UTXOStates>>>,
    caps: M::WriteOnly<RealizedCaps<CAP_COUNT>>,
    #[traversable(flatten)]
    cohorts: CohortMetrics<M>,
    #[traversable(flatten)]
    amount_gini: AmountGini<M>,
}

impl<M: StorageMode> Vecs<M> {
    /// The supply of one spendable output type, in sats.
    pub fn type_supply(&self, id: SpendableTypeId) -> &CachedSeries<Sats, M> {
        &id.select(&self.cohorts.types).supply.total.stored
    }
}
