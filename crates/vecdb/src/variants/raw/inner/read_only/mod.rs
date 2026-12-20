use rawdb::Region;

use super::{RawStrategy, ReadOnlyRawVec};
use crate::{
    HEADER_OFFSET, ReadOnlyClone, VecIndex, VecReader, VecValue,
    cache::{CachePolicy, NoCache},
};

pub mod any_vec;
pub mod readable;
pub mod typed;

/// Already read-only: a clone shares the stored vector's publication state.
impl<I: Clone, T: VecValue, S: Clone, C: CachePolicy + Clone> ReadOnlyClone
    for ReadOnlyRawVec<I, T, S, C>
{
    type ReadOnly = Self;

    fn read_only_clone(&self) -> Self {
        self.clone()
    }
}

impl<I, T, S, C: CachePolicy> ReadOnlyRawVec<I, T, S, C>
where
    I: VecIndex,
    T: VecValue,
    S: RawStrategy<T>,
{
    pub fn reader(&self) -> VecReader<I, T, S> {
        VecReader::from_read_only(self)
    }

    pub(crate) fn region(&self) -> &Region {
        &self.base.region
    }
    pub(crate) fn stored_len(&self) -> usize {
        self.base.stored_len()
    }
}

impl<I, T, S> ReadOnlyRawVec<I, T, S, NoCache>
where
    I: VecIndex,
    T: VecValue,
    S: RawStrategy<T>,
{
    /// Non-blocking residency-guarded point read: returns `None` if the region lock is contended
    /// or any VM page of the slot is not resident; `Some(None)` if `index` is out of bounds.
    #[inline]
    pub fn try_collect_one_resident_at(&self, index: usize) -> Option<Option<T>> {
        if index >= self.base.stored_len() {
            return Some(None);
        }
        let offset = HEADER_OFFSET.checked_add(index.checked_mul(size_of::<T>())?)?;
        let end = offset.checked_add(size_of::<T>())?;
        let value = self
            .base
            .region
            .try_read_resident(offset..end, |bytes| unsafe {
                S::read_from_ptr(bytes.as_ptr(), 0)
            })?;
        Some(Some(value))
    }
}
