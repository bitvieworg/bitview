use bitview_compute::{Retained, SortedWindow};
use bitview_primitives::{DollarDaysPerCoin, Float, Float64};
use bitview_traversable::{RunningTotal, State, Traversable};
use bitview_vecs::{LazyPerBlock, PerBlock, PricedPerBlockCumulativeRolling};
use bitview_primitives::Height;
use vecdb::{PcoVec, Rw, StorageMode};

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Reserve Risk: spot price in USD divided by the HODL bank. Lower positive
    /// values mean spot is cheaper relative to the accumulated holder reserve;
    /// higher values mean it is more expensive. Undefined (null) when the HODL
    /// bank is zero.
    #[traversable(lead = "Reserve Risk: the price divided by what holders have passed up by not selling, as a model counts it. Low when the price is low for how long coins have been kept.")]
    pub value: LazyPerBlock<Float, State, Float64>,
    /// HODL bank: for each block, spot price in USD minus the median of `vocdd_sum_24h` over the
    /// blocks of the last 30 days, times the days since the previous block (on monotonic
    /// timestamps), added up since the start. With an even number of blocks, the median is the
    /// lower of the two middle values. VOCDD is coin days destroyed, at the price of the day, per
    /// bitcoin in circulation. The bank represents the model's accumulated holder reserve and is
    /// the denominator of Reserve Risk.
    #[traversable(
        lead = "HODL bank: what long-term holders have given up, in all, by not spending."
    )]
    pub hodl_bank: LazyPerBlock<Float, RunningTotal, Float64>,
    /// The HODL bank's running sum at double precision, continued block after block.
    #[traversable(hidden)]
    pub(crate) hodl_bank_sum: PerBlock<Float64, RunningTotal, M>,
    /// Supply-adjusted value of coin days destroyed (VOCDD): spot price in USD
    /// multiplied by the block's coin days destroyed and divided by circulating
    /// supply in BTC. Reported in USD-days per BTC of circulating supply. Returns
    /// zero when circulating supply is zero.
    #[traversable(lead = "VOCDD: coin days destroyed, at the price of the day, per bitcoin in circulation.")]
    pub vocdd: PricedPerBlockCumulativeRolling<DollarDaysPerCoin, M>,
    /// Median over the blocks of the trailing 30 days of `vocdd.sum._24h`, in
    /// USD-days per BTC: the HODL bank's input. None until that sum has a value
    /// (a day after the first exchange price), its windows starting there.
    #[traversable(hidden)]
    pub(crate) vocdd_median_1m: M::Stored<PcoVec<Height, DollarDaysPerCoin>>,
    pub(crate) vocdd_median_1m_window: M::WriteOnly<Retained<SortedWindow>>,
}
