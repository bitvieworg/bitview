use bitview_primitives::{Days, PartsPerMillionSigned32, Seconds};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{LazyPerBlock, LazyPercentPerBlock, PerBlock, Price};
use bitview_primitives::Cents;
use vecdb::{Rw, StorageMode};

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Running all-time high of the Bitcoin spot price through the represented
    /// block. Null before the first exchange price (block 74,641, August 2010).
    #[traversable(lead = "All-time high: the highest price ever, so far.", statistic = Said("The highest yet"))]
    pub high: Price<PerBlock<Cents, State, M>>,
    /// Bitcoin spot price divided by its running all-time high, minus one. Zero
    /// marks an all-time high; negative values measure the drawdown below it.
    /// Null while the all-time high is zero.
    #[traversable(lead = "Below the high: how far the price is below its all-time high, in percent, also called the drawdown. At 0%, the price is at a record.")]
    pub drawdown: LazyPercentPerBlock<PartsPerMillionSigned32, State>,
    /// Exact elapsed seconds preserve the ATH timestamp across incremental updates.
    #[traversable(hidden)]
    pub(super) seconds_since: PerBlock<Seconds, State, M>,
    /// Fractional days, using monotonic block time, since the latest block whose
    /// spot price equaled the running all-time high. Resets to zero at equality.
    /// Null before the first price.
    #[traversable(lead = "Days since the high: how many days ago the price last set or matched its all-time high.")]
    pub days_since: LazyPerBlock<Days, State, Seconds>,
    /// Longest fractional-day interval between consecutive Bitcoin spot-price
    /// all-time highs through the represented block, including the ongoing
    /// interval since the latest one. Null before the first price, the first
    /// all-time high.
    #[traversable(lead = "Longest wait for a new high: the most days there have been from one all-time high to the next, the current wait included.")]
    pub days_between_max: PerBlock<Days, State, M>,
}
