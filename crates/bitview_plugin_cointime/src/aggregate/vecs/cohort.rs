use bitview_distribution::metrics::WeightedCohort;
use bitview_primitives::choices;
use bitview_traversable::Traversable;
use vecdb::{Rw, StorageMode};

use super::DormantVecs;

#[derive(Traversable)]
#[traversable(client = "CointimeCohort", choice = choices::COINS)]
pub struct CohortVecs<M: StorageMode = Rw> {
    /// The cohort's stock amounts with each UTXO age range's weighted by its wakefulness, summed and rounded once.
    #[traversable(choice, lead = "Awake coins: those taking part in the economy at the time, each counted by its age band's wakefulness.")]
    pub awake: WeightedCohort<M>,
    #[traversable(choice, lead = "Dormant coins: the rest, which carry little weight at the time but can still move.")]
    pub dormant: DormantVecs,
}
