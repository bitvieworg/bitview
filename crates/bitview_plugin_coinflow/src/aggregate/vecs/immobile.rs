use bitview_traversable::Traversable;

use bitview_vecs::LazySpotValuePerBlock;

#[derive(Clone, Traversable)]
#[traversable(client = "Side")]
pub struct ImmobileVecs {
    /// Sum of supply multiplied by one minus mobility across the cohort's UTXO
    /// age ranges: the cohort's supply minus its mobile supply.
    #[traversable(lead = "Immobile supply: what the mobile supply leaves out, bitcoin estimated to take little part in the economy at the time, though it can still move.")]
    pub supply: LazySpotValuePerBlock,
}
