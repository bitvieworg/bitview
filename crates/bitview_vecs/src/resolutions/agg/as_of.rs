use std::{marker::PhantomData, ops::Range};

use bitview_traversable::AtLastBlock;
use rangeindex::RangeMap;

use vecdb::{ReadableVec, VecIndex, VecValue, Version};

use super::{AggFold, read_sorted_optional};

/// A period's value as of its end: the source's value at the last height at or before the
/// period's end, so a period without a block carries the previous block's. `None` before the
/// first block and for a period starting at or past the source's end.
pub struct AsOf<W>(PhantomData<W>);

impl<W: AtLastBlock> AsOf<W> {
    /// Added to the periods' versions: from this one on, a period without a block carries the
    /// previous block's value instead of none.
    pub(crate) const VERSION: Version = Version::ONE;

    #[inline]
    fn height<SI: VecIndex, MI>(
        mapping: &RangeMap<SI, MI>,
        index: usize,
        source_len: usize,
    ) -> Option<usize> {
        let heights = mapping.range(index, source_len);
        heights
            .end
            .checked_sub(1)
            .filter(|_| heights.start < source_len)
    }
}

impl<T: VecValue, SI: VecIndex, W: AtLastBlock> AggFold<Option<T>, SI, T> for AsOf<W> {
    fn read_into<MI: VecIndex, S: ReadableVec<SI, T> + ?Sized>(
        source: &S,
        mapping: &RangeMap<SI, MI>,
        periods: Range<usize>,
        out: &mut Vec<Option<T>>,
    ) {
        let source_len = source.visible_len();
        out.extend(read_sorted_optional(
            source,
            periods.map(|index| Self::height(mapping, index, source_len)),
            true,
        ));
    }

    #[inline]
    fn collect_one<MI: VecIndex, S: ReadableVec<SI, T> + ?Sized>(
        source: &S,
        mapping: &RangeMap<SI, MI>,
        index: usize,
    ) -> Option<Option<T>> {
        if index >= mapping.len() {
            return None;
        }
        match Self::height(mapping, index, source.visible_len()) {
            Some(height) => source.collect_one_at(height).map(Some),
            None => Some(None),
        }
    }

    fn read_sorted_into<MI: VecIndex, S: ReadableVec<SI, T> + ?Sized>(
        source: &S,
        mapping: &RangeMap<SI, MI>,
        indices: &[usize],
        out: &mut Vec<Option<T>>,
    ) {
        if let &[index] = indices {
            out.extend(Self::collect_one(source, mapping, index));
            return;
        }
        let source_len = source.visible_len();
        out.extend(read_sorted_optional(
            source,
            indices
                .iter()
                .map(|&index| Self::height(mapping, index, source_len)),
            true,
        ));
    }
}
