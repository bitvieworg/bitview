use bitview_primitives::Timestamp;
use rangeindex::RangeMap;
use vecdb::{ReadableVec, VecIndex, VecValue};

use super::{AggFold, fold_blocks};

/// A period's rate: what its blocks add up to, by the days from the last block before it to its last
/// one. `None` under a day: the time between two blocks close by is luck.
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
        f: F,
    ) -> Result<B, E> {
        let len = source.visible_len();
        let blocks = |period| mapping.range(period, len);
        fold_blocks(source, from..to, blocks, init, f, |values, blocks| {
            // (The chain's first block has none before it: its period starts with it.)
            let [(_, before), blocks @ ..] = &values[blocks.start.saturating_sub(1)..blocks.end]
            else {
                return None;
            };
            let days = blocks.last()?.1.days_since(*before);
            (days >= 1.0)
                .then(|| T::from(blocks.iter().map(|(amount, _)| amount).sum::<f64>() / days))
        })
    }
}
