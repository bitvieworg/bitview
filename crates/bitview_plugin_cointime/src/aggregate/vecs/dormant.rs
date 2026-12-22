use bitview_traversable::Traversable;

use bitview_vecs::LazySpotValuePerBlock;

#[derive(Clone, Traversable)]
#[traversable(client = "Side")]
pub struct DormantVecs {
    /// Sum of supply multiplied by one minus wakefulness across the cohort's
    /// UTXO age ranges: the cohort's supply minus its awake supply.
    #[traversable(lead = "Dormant supply: the rest of the coins, which carry little weight at the time but can still move.")]
    pub supply: LazySpotValuePerBlock,
}
