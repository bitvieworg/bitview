use bitview_traversable::Traversable;

use bitview_vecs::LazySpotValuePerBlock;

#[derive(Clone, Traversable)]
#[traversable(client = "Side")]
pub struct ImmobileVecs {
    /// Sum of supply multiplied by one minus mobility across the cohort's UTXO
    /// age ranges: the cohort's supply minus its mobile supply.
    #[traversable(lead = "Immobile supply: the rest of the coins, which carry little weight at the time but can still move.")]
    pub supply: LazySpotValuePerBlock,
}
