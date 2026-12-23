//! Spot-price coverage and dollar windows. Heights before the first exchange price (block
//! 74,641) hold zero placeholders, not prices: a dollar value there is zero, for whatever is
//! computed from it, and served as null ([`unpriced_rows`]). A trailing window
//! reaching into them would read short (a sum, a change from zero), so a dollar window has no
//! value (NaN) until it's priced ([`PricedWindow`]); a mean of per-block values is over the
//! window's priced blocks ([`PricedRows`]), and a window or a running total may start at the first
//! price instead ([`priced_starts`], [`total_from_first_price`]).

use bitview_traversable::{State, Window};
use std::{marker::PhantomData, ops::Range};

use bitview_compute::{NumericValue, Quantity};
use bitview_oracle::FIRST_PRICE_HEIGHT;
use bitview_primitives::{
    Cents, DifficultyEpoch, Dollars, HalvingEpoch, Height, Index, Timestamp, Version,
};
use schemars::JsonSchema;
use vecdb::{
    AnyVec, CheckedSub, Convert, DeltaAvg, DeltaChange, DeltaOp, DeltaSub, LazyDeltaVec, LazyVec, ReadableCloneableVec,
    ReadableVec, VecIndex, VecValue,
};

use crate::{IndexSources, LazyDeltaFromHeight, LazyPerBlock, LazyWindowStartVec};

/// Added to a dollar window's version: what's read from it changed (NaN where it reaches before
/// the first price), so whatever is computed from it is again.
const PRICED_VERSION: Version = Version::ONE;

/// The first priced block, then the first whose trailing window of so many days is wholly priced
/// (where [`PricedSum`] starts), each with its time (the latest up to it). Constants, so that what
/// is served is known before a first sync gets there; a debug build holds them against the chain
/// ([`check_priced_windows`]).
const FIRST_PRICED: (usize, u32) = (FIRST_PRICE_HEIGHT, 1_281_916_887);
const FIRST_PRICED_WINDOWS: [(u16, (usize, u32)); 4] = [
    (1, (74_787, 1_282_003_114)),
    (7, (75_760, 1_282_521_456)),
    (30, (79_781, 1_284_508_776)),
    (365, (141_122, 1_313_453_207)),
];

/// How many of the first rows of a series that rests on the price have no value: every row on a
/// chain without one, or else those that end before the first priced block or, for one taken over
/// a `window`, before the first block whose window is priced. A window of another length starts
/// with the price. What needs more than its window's own blocks (a change, a ratio) holds its own
/// nulls for longer.
pub fn unpriced_rows(index: Index, window: Option<Window>) -> usize {
    if first_price_height().is_none() {
        return usize::MAX;
    }
    let (height, time) = FIRST_PRICED_WINDOWS
        .iter()
        .find(|(days, _)| window == Some(Window::Days(*days)))
        .map_or(FIRST_PRICED, |&(_, first)| first);
    match index {
        Index::Height => height,
        Index::DifficultyEpoch => DifficultyEpoch::from(Height::from(height)).into(),
        Index::HalvingEpoch => HalvingEpoch::from(Height::from(height)).into(),
        // (A transaction's or an address' row is no stretch of blocks: none is told here.)
        _ => index.timestamp_to_index(Timestamp::new(time)).unwrap_or(0),
    }
}

/// Panics if the chain, as far as it is synced, disagrees with the blocks [`unpriced_rows`] is
/// told from. `times` are the blocks' latest times, `starts` the window starts of so many days.
pub fn check_priced_windows<'a>(
    times: &impl ReadableVec<Height, Timestamp>,
    starts: impl Fn(usize) -> &'a LazyWindowStartVec,
) {
    let Some(first) = first_price_height() else {
        return;
    };
    let time_of = |height| times.collect_one_at(height).map(|time| *time);
    assert!(time_of(first).is_none_or(|time| time == FIRST_PRICED.1), "the first price's time");
    for (days, (height, time)) in FIRST_PRICED_WINDOWS {
        let start_of = |height| starts(usize::from(days)).collect_one_at(height).map(Height::to_usize);
        if let (Some(before), Some(start)) = (start_of(height - 1), start_of(height)) {
            assert!(
                before < first && first <= start && time_of(height) == Some(time),
                "block {height} is not the first whose {days} days are all priced"
            );
        }
    }
}

/// Where the BTC/USD price history starts on the active chain, if it has one.
pub fn first_price_height() -> Option<usize> {
    bitview_primitives::chain().is_mainnet().then_some(FIRST_PRICE_HEIGHT)
}

/// The price a block holds, if it had one: zero stands for none before the first price, and no value
/// on a chain without one.
#[inline]
pub fn price_of(cents: Cents) -> Option<Cents> {
    cents.finite_inner().is_some_and(|cents| cents > 0).then_some(cents)
}

/// Where priced rows start, past every height on a chain without prices: the earliest start of a
/// window that is wholly priced.
pub fn priced_from() -> Height {
    Height::from(first_priced(0).min(u32::MAX as usize))
}

/// The first priced height at or after `height`.
#[inline]
fn first_priced(height: usize) -> usize {
    first_price_height().map_or(usize::MAX, |first| height.max(first))
}

/// The priced heights of `heights`, a suffix of them: empty at its end when none is priced.
#[inline]
pub fn priced_range(heights: Range<usize>) -> Range<usize> {
    first_priced(heights.start).min(heights.end)..heights.end
}

/// The first height whose window (`starts`, never decreasing) starts at or after the first price:
/// the first a dollar sum over it has a value (`usize::MAX` when none does yet).
pub fn first_wholly_priced(starts: &impl ReadableVec<Height, Height>) -> usize {
    let Some(first) = first_price_height() else {
        return usize::MAX;
    };
    let (mut low, mut high) = (0, starts.len());
    while low < high {
        let middle = (low + high) / 2;
        if starts.collect_one_at(middle).unwrap().to_usize() >= first {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    if low == starts.len() { usize::MAX } else { low }
}

/// `Op` over a priced window: its blocks, and with `BEFORE` the value just before it too (a
/// level's change is from it; a sum's is a cumulative's, zero through the unpriced blocks); NaN
/// otherwise (its count 0: a window always holds its own block, so `Op` never counts 0 itself).
#[derive(Clone, Copy)]
pub struct PricedWindow<Op, const BEFORE: bool>(PhantomData<fn() -> Op>);

impl<S, T, Op, const BEFORE: bool> DeltaOp<S, T> for PricedWindow<Op, BEFORE>
where
    T: From<f64>,
    Op: DeltaOp<S, T>,
{
    #[inline]
    fn count(h: usize, start: usize) -> usize {
        if start.saturating_sub(usize::from(BEFORE)) >= first_priced(0) {
            Op::count(h, start)
        } else {
            0
        }
    }

    #[inline]
    fn combine(current: S, before: S, count: usize) -> T {
        priced_combine::<S, T, Op>(current, before, count)
    }
}

/// `Op` over the window's priced blocks (counted from the first price on); NaN for a window with
/// none. For a cumulative of dollar values, zero through the unpriced blocks: the difference over
/// the window is the priced blocks' alone.
#[derive(Clone, Copy)]
pub struct PricedRows<Op>(PhantomData<fn() -> Op>);

impl<S, T, Op> DeltaOp<S, T> for PricedRows<Op>
where
    T: From<f64>,
    Op: DeltaOp<S, T>,
{
    #[inline]
    fn count(h: usize, start: usize) -> usize {
        priced_range(start..h + 1).len()
    }

    #[inline]
    fn combine(current: S, before: S, count: usize) -> T {
        priced_combine::<S, T, Op>(current, before, count)
    }
}

/// A priced op's value: none (NaN) without a count.
#[inline]
fn priced_combine<S, T: From<f64>, Op: DeltaOp<S, T>>(current: S, before: S, count: usize) -> T {
    if count == 0 {
        T::from(f64::NAN)
    } else {
        Op::combine(current, before, count)
    }
}

/// A dollar sum's op: NaN until its window starts at or after the first price.
pub type PricedSum = PricedWindow<DeltaSub, false>;
/// A dollar level's change's op: NaN until its window starts after the first price.
pub type PricedChange = PricedWindow<DeltaChange, true>;

/// A dollar rolling sum: NaN until its window is wholly priced.
pub type PricedRollingSumFromHeight<T> = LazyDeltaFromHeight<T, T, PricedSum>;
/// A dollar rolling mean of per-block values: over the window's priced blocks.
pub type PricedRollingAvgFromHeight<T> =
    LazyDeltaFromHeight<T, <T as Quantity>::Fract, PricedRows<DeltaAvg>>;
/// A dollar level's change over a window: NaN until it and the value before it are priced.
pub type PricedDeltaFromHeight<S, C> = LazyDeltaFromHeight<S, C, PricedChange>;

/// A dollar window's two series, at the dollar-window version: cents by `Op` (a priced one) over
/// `source`, and the dollars converted from them.
pub(crate) fn priced_window<S, T, Op>(
    cents_name: &str,
    usd_name: &str,
    version: Version,
    source: &impl ReadableCloneableVec<Height, S>,
    window_start: &impl ReadableCloneableVec<Height, Height>,
    indexes: &IndexSources,
) -> (LazyDeltaFromHeight<S, T, Op>, LazyPerBlock<Dollars, State, T>)
where
    S: VecValue + Default,
    T: NumericValue + JsonSchema + Into<Dollars>,
    Op: DeltaOp<S, T>,
{
    let version = version + PRICED_VERSION;
    let cents =
        LazyDeltaFromHeight::from_source(cents_name, version, source, window_start, indexes);
    let usd = LazyPerBlock::from_resolutions::<Convert>(usd_name, version, &cents.resolutions);
    (cents, usd)
}

/// `starts` clamped to the first priced height, and at most just past their own row: a row
/// before the first price gets an empty window (an op over it counts no priced rows:
/// [`PricedRows`]), whose value before it is its own row, read with it.
pub fn priced_starts(starts: &LazyWindowStartVec) -> LazyVec<Height, Height, Height> {
    LazyVec::new(
        &format!("{}_priced", starts.name()),
        PRICED_VERSION,
        starts.read_only_boxed_clone(),
        |height, start| priced_start(height, start.to_usize()),
    )
}

#[inline]
fn priced_start(height: Height, start: usize) -> Height {
    Height::from(first_priced(start).min(height.to_usize() + 1))
}

/// The running total `total` counted from the first price on: less all it held before (zero until
/// then). For a flow told apart by its price, which the blocks without one can't tell.
pub fn total_from_first_price<T>(
    name: &str,
    total: &impl ReadableCloneableVec<Height, T>,
) -> LazyDeltaVec<Height, T, T, DeltaSub>
where
    T: VecValue + Default + CheckedSub,
{
    let starts = LazyVec::new(
        &format!("{name}_start"),
        PRICED_VERSION,
        total.read_only_boxed_clone(),
        |height, _| priced_start(height, 0),
    );
    LazyDeltaVec::new(
        name,
        Version::ZERO,
        total.read_only_boxed_clone(),
        starts.read_only_boxed_clone(),
    )
}
