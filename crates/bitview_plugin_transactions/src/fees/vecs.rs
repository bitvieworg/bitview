use bitview_traversable::Traversable;
use bitview_vecs::{
    CachedSeries, LazyIndexedVec, LazyPercentCumulativeRolling, ValuePerBlockCumulativeRolling,
};
use bitview_primitives::{FeeRate, Height, PartsPerMillion32, Sats, TxIndex, Weight32};
use vecdb::{PcoVec, Rw, StorageMode};

use super::ranges::Ranges;
use crate::{
    distribution::{CountedDistribution, Fees, RateDistribution},
    flagged::Classified,
};

/// Every transaction's fee beside its distribution.
#[derive(Traversable)]
pub struct Fee<M: StorageMode = Rw> {
    #[traversable(accumulation = Flow)]
    pub tx: M::Stored<PcoVec<TxIndex, Sats>>,
    #[traversable(flatten)]
    pub distribution: CountedDistribution<Sats, Fees, M>,
}

/// Every transaction's effective fee rate beside its distribution.
#[derive(Traversable)]
pub struct EffectiveFeeRate<M: StorageMode = Rw> {
    pub tx: M::Stored<PcoVec<TxIndex, FeeRate>>,
    #[traversable(flatten)]
    pub distribution: RateDistribution<M>,
}

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Coinbase output sum retained from the fee pass for mining rewards.
    #[traversable(hidden)]
    pub coinbase_value: M::Stored<PcoVec<Height, Sats>>,
    /// Transaction fee in satoshis: input value minus output value; coinbase is
    /// zero. The statistics count each non-coinbase transaction of the block or
    /// period equally, zero fees included, as mempool.space's fee percentiles:
    /// sorted, min the first, max the last and percentile `p` at
    /// `sorted[max(0, floor(n * p) - 1)]`. Without such a transaction, they are
    /// zero, but a period's min and max null.
    #[traversable(lead = "Fee for one transaction: what a transaction paid miners in all.")]
    pub fee: Fee<M>,
    /// Canonical block fee total: the sum of the block's transaction fees.
    #[traversable(hidden)]
    #[traversable(lead = "Fees: what a block's transactions paid miners, in all.")]
    pub total: M::Stored<PcoVec<Height, Sats>>,
    /// Fees of every block through this one: the denominator of fee chain shares.
    #[traversable(hidden)]
    pub total_cumulative: CachedSeries<Sats, M>,
    /// The block's fees, less what they would have been had all its size paid the block's cheapest
    /// rate, never below zero. That rate is the block's low estimate,
    /// `tx_effective_fee_rate_low_estimate`, not the lowest rate anybody paid, so that one payment
    /// let in cheaply doesn't move it: up to 1% of the paying size may have paid less. The size is
    /// that of all its transactions, the miner's own included, though it pays nothing; in 2026 that
    /// changed the share by 0.01 points. Where a payment pays for an earlier one to confirm (child
    /// pays for parent), the two count as one, at their joint rate. A payment that paid nothing is
    /// left out when looking for the cheapest rate, else that would be 0 and every fee above it;
    /// its size still counts. Nobody knows a block's cheapest rate before it is mined, and a higher
    /// fee may have bought an earlier block: this measures how far apart payments were, not a
    /// mistake. In a block with room left, the cheapest rate is what someone chose to pay, not what
    /// it took to get in.
    #[traversable(
        client = "TxValue",
        lead = "Fees above the cheapest rate: what transactions paid beyond about the lowest rate in their own block (its low estimate)."
    )]
    #[traversable(sheet = Fees, group = FeeRates)]
    pub(crate) above_cheapest_rate: ValuePerBlockCumulativeRolling<M>,
    /// Fees above the cheapest rate divided by all transaction fees over the same cumulative or
    /// trailing window, each block's measured from its own cheapest rate; undefined (null) when
    /// those fees are zero.
    #[traversable(wrap = "above_cheapest_rate", rename = "share")]
    #[traversable(lead = "Fees above the cheapest rate: their share of all the fees miners were paid, in percent.")]
    #[traversable(sheet = Fees, group = FeeRates)]
    pub(crate) above_cheapest_rate_share: LazyPercentCumulativeRolling<PartsPerMillion32>,
    /// Raw transaction fee rate in sat/vB: fee divided by virtual size and
    /// rounded upward to the nearest 0.001 sat/vB. Coinbase and zero-fee
    /// transactions are zero.
    #[traversable(lead = "Fee rate, each on its own: what a transaction paid per virtual byte, whatever others it is tied to.")]
    pub(crate) fee_rate: LazyIndexedVec<
        TxIndex,
        Sats,
        Weight32,
        FeeRate,
        fn(TxIndex, Sats, Weight32) -> FeeRate,
    >,
    /// Effective transaction fee rate in sat/vB. Transactions of one block linked by spending one
    /// another's outputs are put in the order that pays most first, parents before children: the
    /// best one for up to 64 of them, an approximation by ancestor set up to 4,096, the block's own
    /// order beyond. That order is cut into chunks, none paying a higher rate than the one before.
    /// Every transaction in a chunk receives
    /// four times the chunk's combined fees divided by combined policy-adjusted weight:
    /// each transaction contributes max(weight, 20 * sigop cost). Rates use the exact
    /// quarter of that weight (no per-transaction vsize rounding), rounded upward to the
    /// nearest 0.001 sat/vB. The percentiles weight the non-coinbase transactions
    /// of the block or period, zero rates included, by virtual size, with
    /// Bitcoin Core's `getblockstats` rank rule (the first rate whose cumulative
    /// vsize reaches the percentile). A block's high estimate is the higher of its
    /// 99th percentile and the highest rate among the transactions overlapping its
    /// first 2% of vsize (mempool.space's heuristic), its low estimate the lower
    /// of the 1st percentile and the lowest rate in the last 2%, among the transactions that paid.
    /// Null without a non-coinbase transaction.
    #[traversable(
        lead = "Fee rate: what a transaction paid for each unit of size, linked ones confirmed together as one."
    )]
    pub effective_fee_rate: EffectiveFeeRate<M>,
    /// Child-pays-for-parent (CPFP) parents: transactions that later ones in the same block helped
    /// pay for. Miners take such transactions together, as a group. Split the group's fee by size:
    /// a parent paid less than its part, by at least one satoshi and at least the price of one
    /// virtual byte at the group's fee rate. The size is the weight Bitcoin Core's policy uses,
    /// max(weight, 20 * sigop cost). A group can have a child and no parent: many each helped by
    /// less than that.
    #[traversable(
        client = "TransactionsFlagged",
        lead = "CPFP parents: transactions a later one paid to confirm (child pays for parent)."
    )]
    #[traversable(group = PaidByAnother)]
    pub cpfp_parent: Classified<M>,
    /// Child-pays-for-parent (CPFP) children: transactions that helped pay for earlier ones in the
    /// same block that they build on. Miners take such transactions together, as a group. Split the
    /// group's fee by size: a child paid more than its part, by at least one satoshi and at least
    /// the price of one virtual byte at the group's fee rate. The size is the weight Bitcoin Core's
    /// policy uses, max(weight, 20 * sigop cost).
    #[traversable(
        client = "TransactionsFlagged",
        lead = "CPFP children: transactions paying extra to confirm the ones before them (child pays for parent)."
    )]
    #[traversable(group = PaidByAnother)]
    pub cpfp_child: Classified<M>,
    #[traversable(flatten)]
    #[traversable(group = FeeRates)]
    pub ranges: Ranges<M>,
}
