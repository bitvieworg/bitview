use bitview_traversable::Traversable;

use bitview_vecs::LazySpotValuePerBlock;

#[derive(Clone, Traversable)]
#[traversable(client = "Supply")]
pub struct LazyBaseVecs {
    /// Circulating supply multiplied by one minus liveliness. Other sites call this hodled
    /// or lost coins, though nothing on the chain shows that a coin is lost, and call its 30-day
    /// change in bitcoin the HODLer net position change. The illiquid supply some of them publish
    /// aims at something similar, but guesses which addresses belong to whom; this guesses no owner.
    #[traversable(lead = "Vaulted supply, also called HODLed or lost: the bitcoin judged unmoved, by how little old coins move.")]
    pub vaulted: LazySpotValuePerBlock,
    /// An alias for vaulted supply, calculated from liveliness measured in coinblocks.
    #[traversable(twin, lead = "HODLed or lost supply: the same number as vaulted supply. Nothing on the chain shows that a coin is lost: a key nobody has looks like a key nobody uses.")]
    pub hodled_or_lost: LazySpotValuePerBlock,
    /// Circulating supply multiplied by liveliness.
    #[traversable(lead = "Active supply: the bitcoin judged in use.")]
    pub active: LazySpotValuePerBlock,
}
