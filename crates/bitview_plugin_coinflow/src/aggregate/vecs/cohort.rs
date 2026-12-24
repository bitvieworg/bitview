use bitview_distribution::metrics::WeightedCohort;
use bitview_primitives::choices;
use bitview_traversable::Traversable;
use vecdb::{Rw, StorageMode};

use super::ImmobileVecs;

#[derive(Traversable)]
#[traversable(client = "CoinflowCohort", choice = choices::COINS)]
pub struct CohortVecs<M: StorageMode = Rw> {
    /// The cohort's stock amounts with each UTXO age range's weighted by its mobility, summed and rounded once.
    #[traversable(choice, lead = "Mobile coins: each counted by its mobility, how big a part coins of its age play in the economy at the time.")]
    pub mobile: WeightedCohort<M>,
    #[traversable(choice, lead = "Immobile coins: what the mobile ones leave out, estimated to take little part in the economy at the time, though they can still move.")]
    pub immobile: ImmobileVecs,
}
