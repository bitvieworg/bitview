//! The two prices `/api/fees/now` gives before its table: one for the next hour, one for who can
//! wait a day, each with how often it was enough lately.

use bitview_api::{FeePrice, FeesNow, RateNow};
use bitview_mempool::ReadOnlyState;
use bitview_primitives::{FeeRate, ONE_DAY_IN_SEC, ONE_HOUR_IN_SEC, Timestamp};
use vecdb::Formattable;

use crate::{Query, Result, api::tx::{WEEK, confirmed::IndexerRead}};

/// The blocks a price rests on: some eight hours'.
const LATELY: usize = 48;
/// The blocks and the seconds `in_time` is counted over, four weeks. The hour's price, counted over a
/// single day, kept its word 87 to 99% of the time, over a week 92 to 95% (19 November to 17
/// December 2026).
const COUNTED: usize = 4 * WEEK;
const COUNTED_SECS: u32 = 28 * ONE_DAY_IN_SEC;
/// The minutes under which their share says too little: a day's.
const ENOUGH: u32 = 1_440;

/// A block's time, never before an earlier block's, and the rate its cheapest tenth paid at most:
/// none for one of its coinbase alone.
struct Block {
    time: Timestamp,
    took: Option<FeeRate>,
}

/// How many minutes were counted, and at how many of them the price said was enough in time.
#[derive(Clone, Copy, Default)]
struct Count {
    in_time: u32,
    minutes: u32,
}

/// What both prices take from the chain, worked out once a block.
#[derive(Clone, Copy)]
pub struct ChainPrices {
    /// What one in four and half of the last [`LATELY`] blocks took ([`took`]).
    took: [u64; 2],
    hour: Count,
    day: Count,
}

impl Query {
    /// The answer of `/api/fees/now` but its table, `rates`.
    pub(super) fn priced(
        &self,
        read: &IndexerRead,
        mempool: &ReadOnlyState,
        rates: Vec<RateNow>,
    ) -> Result<FeesNow> {
        let chain = self.0.chain_prices.get_or_try_init(read.pin().revision(), || {
            Ok(chain_prices(&read.blocks()?, mempool.middles()?))
        })?;
        let (middle, least) = mempool.next_middle()?;
        let [quarter, half] = chain.took;
        let price = |quarters: u64, Count { in_time, minutes }: Count| FeePrice {
            rate: over(quarters.max(4 * least.milli())),
            in_time: (minutes >= ENOUGH)
                .then(|| f64::from(in_time * 1_000 / minutes) / 1_000.0),
            minutes_counted: minutes,
        };
        Ok(FeesNow {
            within_hour: price(half.max(4 * middle.milli()), chain.hour),
            within_day: price(quarter, chain.day),
            rates,
        })
    }
}

impl IndexerRead<'_> {
    /// The blocks `in_time` is counted over, and those the first of its prices rests on.
    fn blocks(&self) -> Result<Vec<Block>> {
        let tenths = &self.query().plugins().transactions.fees.effective_fee_rate.distribution.p10;
        let mut time = Timestamp::ZERO;
        let tenths = self.last_blocks(COUNTED + LATELY, &tenths.height)?;
        let blocks = self.last_times(COUNTED + LATELY)?.into_iter().zip(tenths);
        Ok(blocks
            .map(|(found, tenth)| {
                time = time.max(found);
                Block { time, took: (!tenth.is_undefined()).then_some(tenth) }
            })
            .collect())
    }
}

/// `middles`: the middle of the next block at past minutes, which no block tells.
fn chain_prices(
    blocks: &[Block],
    middles: impl Iterator<Item = (Timestamp, FeeRate)>,
) -> ChainPrices {
    let first = blocks.len().saturating_sub(COUNTED);
    let taken: Vec<_> = (first..blocks.len())
        .map(|last| took(&blocks[(last + 1).saturating_sub(LATELY)..=last]))
        .collect();
    let (Some(start), Some(end)) = (blocks.get(first), blocks.last()) else {
        return ChainPrices { took: [0; 2], hour: Count::default(), day: Count::default() };
    };
    let start = (*start.time).max(end.time.saturating_sub(COUNTED_SECS));
    // What the blocks there were at `time` had taken.
    let taken_by = |time: Timestamp| {
        let there = blocks[first..].partition_point(|block| block.time <= time);
        taken[there - 1]
    };
    let minutes = (start..*end.time).step_by(60).map(Timestamp::new);
    ChainPrices {
        took: *taken.last().expect("a last block"),
        hour: count(
            middles.filter(|&(time, _)| *time >= start).map(|(time, middle)| {
                (time, over(taken_by(time)[1].max(4 * middle.milli())))
            }),
            blocks,
            ONE_HOUR_IN_SEC,
        ),
        day: count(minutes.map(|time| (time, over(taken_by(time)[0]))), blocks, ONE_DAY_IN_SEC),
    }
}

/// What one in four of `blocks` took, and what half of them did, in quarters of 0.001 sat/vB:
/// between two blocks, the share of the way that falls there. 0 when none took anything.
fn took(blocks: &[Block]) -> [u64; 2] {
    let mut rates: Vec<_> =
        blocks.iter().filter_map(|block| block.took).map(FeeRate::milli).collect();
    rates.sort_unstable();
    let Some(last) = rates.len().checked_sub(1) else {
        return [0; 2];
    };
    [last, 2 * last].map(|quarters| {
        let (at, part) = (quarters / 4, quarters as u64 % 4);
        rates[at] * (4 - part) + rates[(at + 1).min(last)] * part
    })
}

/// The first price of two digits over a rate given in quarters of 0.001 sat/vB: who pays it stands
/// ahead of all who pay that rate.
fn over(quarters: u64) -> FeeRate {
    let mut step = 1;
    while quarters >= 400 * step {
        step *= 10;
    }
    FeeRate::from_milli((quarters / (4 * step) + 1) * step)
}

/// Of the minutes `said` gives, each with its price, those whose `within` seconds were over by the
/// last block, and at how many of them one of the blocks found in time took as little.
fn count(
    said: impl Iterator<Item = (Timestamp, FeeRate)>,
    blocks: &[Block],
    within: u32,
) -> Count {
    let mut count = Count::default();
    let end = blocks.last().map_or(0, |block| *block.time);
    for (time, price) in said {
        let until = *time + within;
        if until >= end {
            continue;
        }
        let after = blocks.partition_point(|block| block.time <= time);
        let mut found = blocks[after..].iter().take_while(|block| *block.time <= until);
        count.minutes += 1;
        count.in_time += u32::from(found.any(|block| block.took.is_some_and(|took| took <= price)));
    }
    count
}
