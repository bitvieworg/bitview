use bitview_primitives::Timestamp;
use rangeindex::RangeMap;
use vecdb::{ReadableVec, VecIndex, VecValue};

use super::{AggFold, read_sorted_optional};

/// A period's rate: what a running total gained over the days from the last block before the period
/// to its last one. `None` under a day: the time between two blocks close by is luck.
pub struct PerDay;

impl<T, SI> AggFold<Option<T>, SI, (f64, Timestamp)> for PerDay
where
    T: VecValue + From<f64>,
    SI: VecIndex,
{
    fn try_fold<
        MI: VecIndex,
        S: ReadableVec<SI, (f64, Timestamp)> + ?Sized,
        B,
        E,
        F: FnMut(B, Option<T>) -> Result<B, E>,
    >(
        source: &S,
        mapping: &RangeMap<SI, MI>,
        from: usize,
        to: usize,
        init: B,
        mut f: F,
    ) -> Result<B, E> {
        let len = source.visible_len();
        // One period's last block is the last before the next one. (The chain's first block has none
        // before it: its period starts with it.)
        let ends = (from..to + 1).map(|period| {
            let end = if period < to {
                mapping.range(period, len).start
            } else {
                mapping.range(period - 1, len).end
            };
            (len > 0).then(|| end.saturating_sub(1))
        });
        let mut ends = read_sorted_optional(source, ends, true);
        let Some(mut before) = ends.next() else {
            return Ok(init);
        };
        ends.try_fold(init, |acc, last| {
            let rate = before.zip(last).and_then(|((before, since), (total, time))| {
                let days = time.days_since(since);
                (days >= 1.0).then(|| T::from((total - before) / days))
            });
            before = last;
            f(acc, rate)
        })
    }
}
