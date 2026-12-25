use bitview_primitives::leads;
use bitview_traversable::Traversable;

use bitview_vecs::LazySpotValuePerBlock;

#[derive(Clone, Traversable)]
#[traversable(client = "Side")]
pub struct DormantVecs {
    /// Sum of supply multiplied by one minus wakefulness across the cohort's
    /// UTXO age ranges: the cohort's supply minus its awake supply.
    #[traversable(lead = leads::SUPPLY)]
    #[traversable(group = Supply)]
    pub supply: LazySpotValuePerBlock,
}
