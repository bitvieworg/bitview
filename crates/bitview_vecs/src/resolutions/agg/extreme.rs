use std::marker::PhantomData;

use bitview_traversable::{Highest, Lowest, PeriodWord};
use rangeindex::RangeMap;
use vecdb::{ReadableVec, VecIndex, VecValue};

use super::{AggFold, fold_blocks};

/// A word whose value for a period is the one it picks among its blocks'.
pub trait OfBlocks: PeriodWord {
    fn of<T: Ord>(a: T, b: T) -> T;
}

impl OfBlocks for Highest {
    fn of<T: Ord>(a: T, b: T) -> T {
        a.max(b)
    }
}

impl OfBlocks for Lowest {
    fn of<T: Ord>(a: T, b: T) -> T {
        a.min(b)
    }
}

/// A period's highest or lowest among its blocks that have a value; `None` without one.
pub struct Among<W>(PhantomData<W>);

impl<T, SI, W> AggFold<Option<T>, SI, Option<T>> for Among<W>
where
    T: VecValue + Ord,
    SI: VecIndex,
    W: OfBlocks,
{
    fn try_fold<
        MI: VecIndex,
        S: ReadableVec<SI, Option<T>> + ?Sized,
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
            values[blocks].iter().flatten().cloned().reduce(W::of)
        })
    }
}
