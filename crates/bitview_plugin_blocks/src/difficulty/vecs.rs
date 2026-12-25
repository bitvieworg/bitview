use bitview_primitives::leads;
use bitview_primitives::{Count, Days, Difficulty, DifficultyEpoch, Hashrate, PartsPerMillionSigned32};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{LazyPerBlock, LazyPercentPerBlock, Resolutions};
use bitview_primitives::Height;
use vecdb::LazyVec;

#[derive(Clone, Traversable)]
pub struct Vecs {
    /// Mining difficulty encoded by the block header: Bitcoin's maximum target
    /// divided by the block's proof-of-work target.
    #[traversable(lead = leads::DIFFICULTY)]
    #[traversable(period = State)]
    pub value: Resolutions<Difficulty, State>,
    // The indexer's per-block difficulty: the height index of `value`, one series.
    /// Mining difficulty encoded by the block header: Bitcoin's maximum target
    /// divided by the block's proof-of-work target.
    #[traversable(rename = "value")]
    #[traversable(lead = leads::DIFFICULTY)]
    pub(crate) block_height: LazyVec<Height, Difficulty, Difficulty>,
    /// Theoretical hash rate implied by difficulty at the ten-minute target:
    /// the hashes expected to find a block (difficulty times 2^48 / 0xFFFF, as
    /// `block_work` counts them) divided by 600, in hashes per second.
    /// This is the rate expected to find one block every ten minutes at that
    /// difficulty, not an estimate from observed block production.
    #[traversable(lead = "Hash rate implied by difficulty: the computing power difficulty is set for.")]
    pub hashrate: LazyPerBlock<Hashrate, State, Difficulty>,
    /// Relative difficulty change versus 2,016 block heights earlier:
    /// represented-block difficulty divided by lookback difficulty, minus one.
    /// Positive values mean difficulty increased and negative values mean it
    /// decreased. Unavailable for the first 2,016 blocks.
    #[traversable(group = Countdowns, lead = "Difficulty change: the increase or drop in difficulty over the last 2,016 blocks.")]
    pub(crate) adjustment: LazyPercentPerBlock<PartsPerMillionSigned32, State>,
    /// Zero-based difficulty epoch: block height divided by 2,016, rounded down.
    #[traversable(group = OneByOne, lead = "Difficulty epoch: which 2,016-block period each block is in.")]
    pub(crate) epoch: LazyPerBlock<DifficultyEpoch, State>,
    /// Number of blocks from the represented height to the first block of the
    /// next difficulty epoch: 2,016 minus height modulo 2,016.
    #[traversable(group = Countdowns, lead = "Blocks to the next difficulty adjustment: how many are left before mining is made harder or easier, which happens every 2,016 blocks.")]
    pub(crate) blocks_to_retarget: LazyPerBlock<Count, State>,
    /// Nominal days to the next difficulty epoch, calculated as
    /// `blocks_to_retarget / 144`; this does not use observed mining pace.
    #[traversable(group = Countdowns, lead = "Days to the next difficulty adjustment: the wait until mining is made harder or easier, if blocks come every ten minutes.")]
    pub(crate) days_to_retarget: LazyPerBlock<Days, State, Count>,
}
