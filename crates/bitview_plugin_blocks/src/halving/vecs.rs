use bitview_primitives::{Count, Days, HalvingEpoch};
use bitview_traversable::{State, Traversable};
use bitview_vecs::LazyPerBlock;

#[derive(Clone, Traversable)]
pub struct Vecs {
    /// Zero-based halving epoch (block-subsidy era): block height divided by 210,000, rounded
    /// down; epoch zero begins at genesis.
    #[traversable(group = OneByOne, lead = "Halving epoch: which subsidy era each block is in, one every 210,000 blocks.")]
    pub epoch: LazyPerBlock<HalvingEpoch, State>,
    /// Number of blocks from the represented height to the first block of the
    /// next subsidy era: 210,000 minus height modulo 210,000.
    #[traversable(lead = "Blocks to the next halving: how many are left before the new bitcoin in each block is cut in half.")]
    pub blocks_to_halving: LazyPerBlock<Count, State>,
    /// Nominal days to the next subsidy halving, calculated as
    /// `blocks_to_halving / 144`; this does not use observed mining pace.
    #[traversable(lead = "Days to the next halving: the wait until the new bitcoin in each block is cut in half, if blocks come every ten minutes.")]
    pub days_to_halving: LazyPerBlock<Days, State, Count>,
}
