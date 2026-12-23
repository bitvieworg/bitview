use std::ops::Range;

use rangeindex::RangeMap;

use vecdb::{ReadableVec, VecIndex, VecValue};

/// Aggregation strategy for [`super::LazyAggVec`].
///
/// Determines how values are produced from a source vec and a range map.
/// Implement this on a zero-sized marker type to define a custom strategy.
pub trait AggFold<O: VecValue, S1I: VecIndex, S1T: VecValue>: 'static {
    /// The output's length: one value per mapped range. A strategy that answers every range from
    /// the source's rows (not missing past them) stops at the ranges the source reaches.
    #[inline]
    fn len<MI: VecIndex, S: ReadableVec<S1I, S1T> + ?Sized>(
        _source: &S,
        mapping: &RangeMap<S1I, MI>,
    ) -> usize {
        mapping.len()
    }

    fn try_fold<
        MI: VecIndex,
        S: ReadableVec<S1I, S1T> + ?Sized,
        B,
        E,
        F: FnMut(B, O) -> Result<B, E>,
    >(
        source: &S,
        mapping: &RangeMap<S1I, MI>,
        from: usize,
        to: usize,
        init: B,
        f: F,
    ) -> Result<B, E>;

    fn fold<MI: VecIndex, S: ReadableVec<S1I, S1T> + ?Sized, B, F: FnMut(B, O) -> B>(
        source: &S,
        mapping: &RangeMap<S1I, MI>,
        from: usize,
        to: usize,
        init: B,
        mut f: F,
    ) -> B {
        let Ok(b) = Self::try_fold(source, mapping, from, to, init, |b, o| {
            Ok::<_, !>(f(b, o))
        });
        b
    }

    fn collect_one<MI: VecIndex, S: ReadableVec<S1I, S1T> + ?Sized>(
        source: &S,
        mapping: &RangeMap<S1I, MI>,
        index: usize,
    ) -> Option<O> {
        let mut result = None;
        Self::fold(source, mapping, index, index + 1, (), |(), v| {
            result = Some(v)
        });
        result
    }

    /// Evaluate only the requested output buckets. Strategies can batch their
    /// source lookups without computing adjacent, unrequested buckets.
    fn read_sorted_into<MI: VecIndex, S: ReadableVec<S1I, S1T> + ?Sized>(
        source: &S,
        mapping: &RangeMap<S1I, MI>,
        indices: &[usize],
        out: &mut Vec<O>,
    ) {
        out.reserve(indices.len());
        for &index in indices {
            if let Some(value) = Self::collect_one(source, mapping, index) {
                out.push(value);
            }
        }
    }
}

/// Blocks read at once for a group of adjacent periods.
const BATCH_BLOCKS: usize = 1 << 16;

/// Folds what `of` makes of each period, its blocks given by `blocks`: it gets the values read, the
/// one before the period's first among them (where there is one), and where the period's own are.
/// Adjacent periods share one read, in groups of about `BATCH_BLOCKS` (at least one period): a page
/// they share is decoded once, and the buffer stays bounded. Ends where the values do, as
/// [`read_sorted_optional`].
pub fn fold_blocks<SI: VecIndex, S: VecValue, O, B, E>(
    source: &(impl ReadableVec<SI, S> + ?Sized),
    periods: Range<usize>,
    blocks: impl Fn(usize) -> Range<usize>,
    init: B,
    mut f: impl FnMut(B, O) -> Result<B, E>,
    of: impl Fn(&[S], Range<usize>) -> O,
) -> Result<B, E> {
    let mut acc = init;
    let mut values = Vec::new();
    let mut period = periods.start;
    while period < periods.end {
        let from = blocks(period).start.saturating_sub(1);
        let mut group_end = period + 1;
        while group_end < periods.end && blocks(group_end).end - from <= BATCH_BLOCKS {
            group_end += 1;
        }
        values.clear();
        source.read_into_at(from, blocks(group_end - 1).end, &mut values);
        for period in period..group_end {
            let blocks = blocks(period);
            if values.len() < blocks.end - from {
                return Ok(acc);
            }
            acc = f(acc, of(&values, blocks.start - from..blocks.end - from))?;
        }
        period = group_end;
    }
    Ok(acc)
}

/// One sorted read of `source` at ascending `positions` (`None` reads nothing), yielding each
/// position's value in order. With `repeats`, equal adjacent positions may occur and share one
/// read; strictly increasing positions pass `false` and skip that check. Ends where the values do:
/// a `source` shorter than the positions gives fewer, for the caller that knows how many to refuse.
#[inline]
pub fn read_sorted_optional<I, T, S>(
    source: &S,
    positions: impl ExactSizeIterator<Item = Option<usize>>,
    repeats: bool,
) -> impl Iterator<Item = Option<T>>
where
    I: VecIndex,
    T: VecValue,
    S: ReadableVec<I, T> + ?Sized,
{
    let mut requested = Vec::with_capacity(positions.len());
    let slots: Vec<Option<u32>> = positions
        .map(|position| {
            position.map(|position| {
                if !repeats || requested.last() != Some(&position) {
                    requested.push(position);
                }
                (requested.len() - 1) as u32
            })
        })
        .collect();
    let values = source.read_sorted_at(&requested);
    slots
        .into_iter()
        .map_while(move |slot| match slot {
            Some(slot) => values.get(slot as usize).cloned().map(Some),
            None => Some(None),
        })
}
