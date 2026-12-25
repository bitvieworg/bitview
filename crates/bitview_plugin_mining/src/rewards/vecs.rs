use bitview_primitives::{Count, Dollars, Float, Multiple, PartsPerMillion32, Sats, SatsFract};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{
    LazyFlowRatio, LazyPerBlock, LazyPercentCumulativeRolling, Price, ValuePerBlockCumulativeRolling,
    ValuePerBlockFull, shapes::Windows,
};
use bitview_primitives::Cents;
use vecdb::{Rw, StorageMode};

/// The average transaction fee, in both units.
#[derive(Clone, Traversable)]
pub struct AverageFee<S, U> {
    /// Reported in satoshis.
    pub sats: S,
    /// Reported in US dollars, each block's fees valued at that block's spot price.
    pub usd: U,
}

const AVERAGE_FEE: &str =
    "Average transaction fee, or fee per transaction: what a transaction paid miners, on average.";

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Sum of the output values of the block's coinbase transaction. This is
    /// the miner reward actually assigned to coinbase outputs, not the total
    /// reward available.
    #[traversable(lead = "Miners' pay: what miners were paid, new coins and fees together, also called their revenue.")]
    pub coinbase: ValuePerBlockCumulativeRolling<M>,
    /// Coinbase output value minus the block's total transaction fees, floored
    /// at zero. This is a derived subsidy component, not the scheduled
    /// consensus subsidy, and can be lower when the miner leaves some available
    /// reward unclaimed.
    #[traversable(lead = "New coins: the new bitcoin miners claimed, besides fees (the block subsidy).")]
    #[traversable(client = "TxValue")]
    pub subsidy: ValuePerBlockCumulativeRolling<M>,
    /// Puell Multiple: 365 times trailing-24h claimed subsidy in USD divided by
    /// trailing-365-day claimed subsidy in USD, valued at each block's spot price.
    /// At an exact UTC day boundary these windows are that day's issuance and
    /// the sum of 365 daily issuances, so this is daily issuance / its 365-day
    /// moving average; a period's last block can precede that boundary. Windows
    /// use monotonic block time; null until the whole year has exchange prices, or when its issuance value is zero.
    #[traversable(priced)]
    #[traversable(lead = "Puell Multiple: the dollar value of the day's new bitcoin, divided by the average over the past year.")]
    pub puell_multiple: LazyPerBlock<Multiple, State>,
    /// Stock-to-flow (PlanB, 2019): the bitcoin mined so far (the claimed subsidy's running
    /// total) divided by the past year's (its trailing-365-day sum), so in years of issuance.
    /// Both end at the represented block. Null while the year reaches back to the first block
    /// (until early January 2010), whose flow would be every coin mined.
    #[traversable(lead = "Stock to flow: the bitcoin mined so far against the past year's (S2F).")]
    #[traversable(sheet = Coins, group = First)]
    pub stock_to_flow: LazyPerBlock<Float, State>,
    /// PlanB's stock-to-flow model price (PlanB, 2019, "Modeling Bitcoin Value with Scarcity"):
    /// market value `exp(14.6) · SF^3.3` in dollars, divided by the bitcoin mined so far. His
    /// published coefficients, never refitted, so each value depends only on the blocks up to it.
    #[traversable(priced = false)]
    #[traversable(lead = "Stock-to-flow price: PlanB's price for the stock-to-flow of the day.")]
    #[traversable(sheet = Price, group = LongTermLines)]
    pub stock_to_flow_price: Price<LazyPerBlock<Cents, State>>,
    /// Sum of input value minus output value across the block's non-coinbase
    /// transactions.
    #[traversable(lead = "Fees: what transactions paid miners.")]
    #[traversable(sheet = Fees, group = First)]
    pub fees: ValuePerBlockFull<M>,
    /// All the fees divided by the number of transactions. A block's coinbase transaction, which
    /// pays none, isn't counted; a transaction that paid nothing is, as in Bitcoin Core. Most early
    /// ones, through 2011, paid nothing, so those years' averages are far below what the others paid.
    /// A day, a week or a year has its own fees over its own transactions, never the average of its
    /// blocks' averages. A few high fees pull this average far up: the median, `tx_fee_median`, is
    /// what a usual payment paid. Null where nothing but coinbases was confirmed. In dollars, only
    /// blocks from the first exchange price (block 74,641, August 2010) on count: null before it.
    #[traversable(wrap = "fees", rename = "per_transaction")]
    #[traversable(lead = AVERAGE_FEE)]
    #[traversable(sheet = Fees, group = First)]
    pub fee_average: AverageFee<LazyFlowRatio<Sats, Count, SatsFract>, LazyFlowRatio<Cents, Count, Dollars>>,
    /// All the fees of the trailing window ending at the represented block, divided by its
    /// transactions, coinbases left out. It isn't a calendar day's or year's: by day,
    /// `tx_fee_avg_24h` holds the 24 hours up to the day's last block, which start late on the day
    /// before, where `tx_fee_avg` holds that UTC day's own blocks. Null where the window holds
    /// nothing but coinbases, and in dollars until all of it has exchange prices.
    #[traversable(wrap = "fees", rename = "per_transaction")]
    #[traversable(lead = AVERAGE_FEE)]
    #[traversable(sheet = Fees, group = First)]
    pub fee_average_windows: Windows<AverageFee<LazyPerBlock<SatsFract, State>, LazyPerBlock<Dollars, State>>>,
    /// Portion of the available block reward not assigned to coinbase outputs:
    /// scheduled subsidy plus transaction fees minus coinbase output value.
    #[traversable(lead = "Left unclaimed: rewards miners could have taken and didn't, gone for good.")]
    pub unclaimed: ValuePerBlockCumulativeRolling<M>,
    /// One minus the subsidy share: the claimed fees divided by coinbase output
    /// value. Cumulative variants use cumulative totals; rolling variants use
    /// totals within the trailing window.
    #[traversable(wrap = "fees", rename = "share")]
    #[traversable(lead = "Fee share: the part of the block reward, all that miners were paid, that came from transaction fees.")]
    #[traversable(sheet = Fees, group = First)]
    pub fee_share: LazyPercentCumulativeRolling<PartsPerMillion32>,
    /// The derived subsidy component divided by coinbase output value.
    /// Cumulative variants use cumulative totals; rolling variants use totals
    /// within the trailing window.
    #[traversable(wrap = "subsidy", rename = "share")]
    #[traversable(lead = "New coins' share of pay: how much of what miners were paid was new bitcoin (the subsidy), not fees.")]
    pub subsidy_share: LazyPercentCumulativeRolling<PartsPerMillion32>,
}
