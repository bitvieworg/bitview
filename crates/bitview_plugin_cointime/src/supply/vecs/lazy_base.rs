use bitview_traversable::Traversable;

use bitview_vecs::LazySpotValuePerBlock;

#[derive(Clone, Traversable)]
#[traversable(client = "Supply")]
pub struct LazyBaseVecs {
    /// Circulating supply multiplied by one minus liveliness. Other sites call this hodled
    /// or lost coins, though nothing on the chain shows that a coin is lost, and call its 30-day
    /// change in bitcoin the HODLer net position change. The illiquid supply some of them publish
    /// aims at something similar, but guesses which addresses belong to whom; this guesses no owner.
    #[traversable(lead = "Vaulted supply: the bitcoin judged unmoved, by how little old coins move.")]
    pub vaulted: LazySpotValuePerBlock,
    /// An alias for vaulted supply, calculated from liveliness measured in coinblocks.
    #[traversable(lead = "HODLed or lost supply is another name for vaulted supply.")]
    pub hodled_or_lost: LazySpotValuePerBlock,
    /// Circulating supply multiplied by liveliness.
    #[traversable(lead = "Active supply: the bitcoin judged in use.")]
    pub active: LazySpotValuePerBlock,
}
