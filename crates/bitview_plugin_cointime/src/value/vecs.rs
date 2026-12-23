use bitview_primitives::DollarBlocks;
use bitview_traversable::Traversable;
use bitview_vecs::PricedPerBlockCumulativeRolling;
use vecdb::{Rw, StorageMode};

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Spot price in USD multiplied by coinblocks destroyed by the block. This
    /// values the accumulated holding time consumed by that block's spending
    /// and is reported in USD-block intervals.
    #[traversable(lead = "Cointime value destroyed: the bitcoin spent, each coin times the blocks held and the price when spent.")]
    pub destroyed: PricedPerBlockCumulativeRolling<DollarBlocks, M>,
    /// Spot price in USD multiplied by coinblocks created by the block. This
    /// values the one-block interval of holding time added by the circulating
    /// supply and is reported in USD-block intervals.
    #[traversable(lead = "Cointime value created: holding time added, one unit per bitcoin per block, times the price then.")]
    pub created: PricedPerBlockCumulativeRolling<DollarBlocks, M>,
    /// Spot price in USD multiplied by net coinblocks stored by the block, where
    /// net stored coinblocks equal coinblocks created minus coinblocks destroyed.
    /// Positive values mean more price-weighted holding time was added than
    /// consumed; negative values mean spending consumed more than was added.
    /// Reported in USD-block intervals.
    #[traversable(lead = "Cointime value stored: holding time added less holding time used up by spending, times the price then.")]
    pub stored: PricedPerBlockCumulativeRolling<DollarBlocks, M>,
}
