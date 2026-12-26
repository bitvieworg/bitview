use std::{marker::PhantomData, ops::Range};

use bitview_traversable::{Highest, Lowest, PeriodWord};
use rangeindex::RangeMap;
use vecdb::{ReadableVec, VecIndex, VecValue};

use super::{AggFold, read_periods};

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
    fn read_into<MI: VecIndex, S: ReadableVec<SI, Option<T>> + ?Sized>(
        source: &S,
        mapping: &RangeMap<SI, MI>,
        periods: Range<usize>,
        out: &mut Vec<Option<T>>,
    ) {
        let len = source.visible_len();
        let blocks = |period| mapping.range(period, len);
        let of = |values: &[Option<T>], blocks: Range<usize>| values[blocks].iter().flatten().cloned().reduce(W::of);
        read_periods(source, periods, blocks, of, out);
    }
}
