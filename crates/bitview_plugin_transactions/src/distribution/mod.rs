mod percentiles;
mod tally;

pub use percentiles::{Percentiles, Rows};
use tally::Tally;

use bitview_compute::{ComputedVecValue, DistributionStats, NumericValue};
use bitview_error::Result;
use bitview_plugin::Retired;
use bitview_primitives::{Count, FeeRate, Height, Index, VSize, weighted_percentiles};
use bitview_traversable::{Highest, Lowest, Traversable};
use bitview_vecs::{BlockSeries, IndexSources, OpenPeriods, PerBlockExtreme};
use derive_more::{Deref, DerefMut};
use schemars::JsonSchema;
use vecdb::{Database, ImportableVec, Pco, PcoVec, ReadableCloneableVec, Rw, StorageMode, Version};

/// Share of a block's vsize at each end whose extreme rates bound the effective fee rate range.
const EDGE_SHARE: f64 = 0.02;

/// One block's statistics: its lowest and highest, then p10, p25, median, p75 and p90.
pub type Stats<T> = [T; 7];

/// A per-transaction value whose distribution is published: how its values are ranked, and each
/// statistic's first sentence.
pub trait Kind: 'static {
    const LEADS: DistributionStats<&'static str>;

    /// Which of `total` ranks is percentile `percent`'s, the first being 1.
    fn rank(total: u64, percent: u64) -> u64;
}

/// Where values each counted once have a percentile, as mempool.space's fee percentiles:
/// `sorted[max(0, floor(n * p) - 1)]`.
fn counted_rank(total: u64, percent: u64) -> u64 {
    ((total as f64 * (percent as f64 / 100.0)) as u64).max(1)
}

/// What transactions paid.
pub enum Fees {}

impl Kind for Fees {
    const LEADS: DistributionStats<&'static str> = DistributionStats {
        min: "Lowest transaction fee: the least any transaction in the block or period paid.",
        max: "Highest transaction fee: the most any transaction in the block or period paid.",
        p10: "10th percentile of transaction fees: a tenth of the transactions in the block, day, week, month or year paid this or less.",
        p25: "25th percentile of transaction fees: a quarter of the transactions in the block, day, week, month or year paid this or less.",
        median: "Median transaction fee: half the transactions in the block, day, week, month or year paid this or less.",
        p75: "75th percentile of transaction fees: three quarters of the transactions in the block, day, week, month or year paid this or less.",
        p90: "90th percentile of transaction fees: nine in ten transactions in the block, day, week, month or year paid this or less.",
    };

    fn rank(total: u64, percent: u64) -> u64 {
        counted_rank(total, percent)
    }
}

/// How much block space transactions take.
pub enum Sizes {}

impl Kind for Sizes {
    const LEADS: DistributionStats<&'static str> = DistributionStats {
        min: "Smallest transaction: the fewest virtual bytes any transaction in the block or period takes.",
        max: "Largest transaction: the most virtual bytes any transaction in the block or period takes.",
        p10: "10th percentile of transaction sizes: a tenth of the transactions in the block, day, week, month or year are this size or smaller.",
        p25: "25th percentile of transaction sizes: a quarter of the transactions in the block, day, week, month or year are this size or smaller.",
        median: "Median transaction size: half the transactions in the block, day, week, month or year are this size or smaller.",
        p75: "75th percentile of transaction sizes: three quarters of the transactions in the block, day, week, month or year are this size or smaller.",
        p90: "90th percentile of transaction sizes: nine in ten transactions in the block, day, week, month or year are this size or smaller.",
    };

    fn rank(total: u64, percent: u64) -> u64 {
        counted_rank(total, percent)
    }
}

/// What the block space sold for: rates weighted by vsize, at Bitcoin Core's `getblockstats`
/// ranks, the first rate whose cumulative vsize reaches the percentile.
pub enum Rates {}

impl Kind for Rates {
    const LEADS: DistributionStats<&'static str> = DistributionStats {
        min: "Low estimate of a block's effective fee rates: about the least its space sold for, a stray transaction left out.",
        max: "High estimate of a block's effective fee rates: about the most its space sold for, a stray transaction left out.",
        p10: "10th percentile of effective fee rates: a tenth of the space transactions took in the block, day, week, month or year sold at this rate or less.",
        p25: "25th percentile of effective fee rates: a quarter of the space transactions took in the block, day, week, month or year sold at this rate or less.",
        median: "Median effective fee rate: half the space transactions took in the block, day, week, month or year sold at this rate or less.",
        p75: "75th percentile of effective fee rates: three quarters of the space transactions took in the block, day, week, month or year sold at this rate or less.",
        p90: "90th percentile of effective fee rates: nine tenths of the space transactions took in the block, day, week, month or year sold at this rate or less.",
    };

    fn rank(total: u64, percent: u64) -> u64 {
        (total * percent).div_ceil(100)
    }
}

/// The statistics of a value each transaction counts once for, ids `{name}_{statistic}`.
#[derive(Deref, DerefMut, Traversable)]
pub struct CountedDistribution<T, K, M: StorageMode = Rw>
where
    T: ComputedVecValue + JsonSchema,
    K: Kind,
{
    #[traversable(lead = K::LEADS.min)]
    pub min: PerBlockExtreme<T, Lowest, M>,
    #[traversable(lead = K::LEADS.max)]
    pub max: PerBlockExtreme<T, Highest, M>,
    #[deref]
    #[deref_mut]
    #[traversable(flatten)]
    pub percentiles: Percentiles<T, K, M>,
}

impl<T, K> CountedDistribution<T, K>
where
    T: NumericValue + JsonSchema + Pco<NumberType = u64>,
    K: Kind,
{
    /// `measured` gives a block's lowest or highest with its transaction count, none where the
    /// block has no transaction to measure.
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        indexes: &IndexSources,
        tx_count: &impl ReadableCloneableVec<Height, Count>,
        measured: fn(Height, T, Count) -> Option<T>,
        book: &OpenPeriods,
    ) -> Result<Self> {
        Ok(Self {
            min: PerBlockExtreme::import(
                db,
                &format!("{name}_min"),
                version,
                indexes,
                tx_count,
                measured,
            )?,
            max: PerBlockExtreme::import(
                db,
                &format!("{name}_max"),
                version,
                indexes,
                tx_count,
                measured,
            )?,
            percentiles: Percentiles::import(db, name, version, book)?,
        })
    }

    /// Each block's statistics, in [`Stats`] order.
    pub fn heights_mut(&mut self) -> impl Iterator<Item = &mut BlockSeries<T>> {
        [&mut self.min.height, &mut self.max.height]
            .into_iter()
            .chain(self.percentiles.heights_mut())
    }
}

pub fn retired() -> Vec<Retired> {
    [
        ("low", "p10", "the rate a tenth of the day's block space sold at or below"),
        ("high", "p90", "the rate a tenth of the day's block space sold at or above"),
    ]
    .map(|(end, percentile, says)| {
        let estimate = format!("tx_effective_fee_rate_{end}_estimate");
        Retired {
            name: estimate.clone(),
            what: "is by block only: it is read from the order of one block's transactions, which a longer period doesn't have",
            instead: vec![
                (says, format!("tx_effective_fee_rate_{percentile}"), Index::Day1),
                ("each block's own", estimate, Index::Height),
            ],
        }
    })
    .into()
}

/// The statistics of the effective fee rate. A block's ends are estimates that can leave out an
/// outlier mid-block, read from the edges of its order: a period has none.
#[derive(Deref, DerefMut, Traversable)]
pub struct RateDistribution<M: StorageMode = Rw> {
    #[traversable(lead = Rates::LEADS.min)]
    pub min: BlockSeries<FeeRate, M>,
    #[traversable(lead = Rates::LEADS.max)]
    pub max: BlockSeries<FeeRate, M>,
    #[deref]
    #[deref_mut]
    #[traversable(flatten)]
    pub percentiles: Percentiles<FeeRate, Rates, M>,
}

impl RateDistribution {
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        book: &OpenPeriods,
    ) -> Result<Self> {
        Ok(Self {
            min: PcoVec::import(db, &format!("{name}_low_estimate"), version)?,
            max: PcoVec::import(db, &format!("{name}_high_estimate"), version)?,
            percentiles: Percentiles::import(db, name, version, book)?,
        })
    }

    /// Each block's statistics, in [`Stats`] order.
    pub fn heights_mut(&mut self) -> impl Iterator<Item = &mut BlockSeries<FeeRate>> {
        [&mut self.min, &mut self.max]
            .into_iter()
            .chain(self.percentiles.heights_mut())
    }
}

/// A block's statistics of values each counted once ([`counted_rank`]), min the first and max the
/// last.
pub fn counted<T: NumericValue + Ord>(values: &mut [T]) -> Stats<T> {
    values.sort_unstable();
    let (Some(&min), Some(&max)) = (values.first(), values.last()) else {
        return no_values();
    };
    let at = |percent| values[counted_rank(values.len() as u64, percent) as usize - 1];
    [min, max, at(10), at(25), at(50), at(75), at(90)]
}

/// Rates weighted by vsize, with Bitcoin Core's `getblockstats` rank rule: the first rate whose
/// cumulative vsize reaches `p` of the total (block space is what's sold; the median is the
/// 50th). Min and max take mempool.space's effective fee heuristic's shape over vsize: the lower
/// of the 1st percentile and the lowest rate among the transactions overlapping the block's last
/// 2% of vsize (block order), the higher of the 99th percentile and the highest among those
/// overlapping its first 2%. mempool.space ranks by transaction count instead and takes its
/// median over the middle 0.25% of a 4M WU block: its `feeRange` differs (kept on purpose).
pub fn weighted<T: NumericValue + Ord>(block: &mut [(T, VSize)]) -> Stats<T> {
    if block.is_empty() {
        return no_values();
    }
    let total: u64 = block.iter().map(|&(_, vsize)| u64::from(vsize)).sum();
    let edge = total as f64 * EDGE_SHARE;
    let head_max = edge_rate(block.iter().copied(), edge, Ord::max);
    let tail_min = edge_rate(block.iter().rev().copied(), edge, Ord::min);
    block.sort_unstable();
    let [p1, p10, p25, median, p75, p90, p99] =
        weighted_percentiles(block, [1, 10, 25, 50, 75, 90, 99]);
    [
        p1.min(tail_min),
        p99.max(head_max),
        p10,
        p25,
        median,
        p75,
        p90,
    ]
}

/// The extreme rate, by `pick`, of the transactions overlapping the first `edge` vbytes of `txs`
/// (at least the first one).
fn edge_rate<T: Copy>(
    mut txs: impl Iterator<Item = (T, VSize)>,
    edge: f64,
    pick: impl Fn(T, T) -> T,
) -> T {
    let (mut extreme, vsize) = txs.next().unwrap();
    let mut before = u64::from(vsize);
    for (rate, vsize) in txs {
        if before as f64 >= edge {
            break;
        }
        extreme = pick(extreme, rate);
        before += u64::from(vsize);
    }
    extreme
}

/// No transaction to rank: the type's undefined value, null for rates and zero for amounts.
fn no_values<T: NumericValue, const N: usize>() -> [T; N] {
    [T::from(f64::NAN); N]
}
