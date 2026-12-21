use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

use super::MutableVec;
use crate::{
    AnyStoredVec, RawStrategy, ReadWriteRawVec, Result, Stamp, VecIndex, VecValue, WritableVec,
};

impl<I, T, S> Extend<T> for MutableVec<ReadWriteRawVec<I, T, S>>
where
    I: VecIndex,
    T: VecValue,
    S: RawStrategy<T>,
{
    fn extend<Iter: IntoIterator<Item = T>>(&mut self, values: Iter) {
        self.debug_assert_not_published();
        self.vec.pushed_mut().extend(values);
    }
}

impl<I, T, S> WritableVec<I, T> for MutableVec<ReadWriteRawVec<I, T, S>>
where
    I: VecIndex,
    T: VecValue,
    S: RawStrategy<T>,
{
    #[inline]
    fn push(&mut self, value: T) {
        self.debug_assert_not_published();
        self.vec.push(value)
    }

    #[inline]
    fn pushed(&self) -> &[T] {
        self.vec.pushed()
    }

    fn truncate_if_needed_at(&mut self, index: usize) -> Result<()> {
        self.debug_assert_not_published();
        self.header().check_writable()?;
        self.truncate_mutations_at(index);
        self.vec.truncate_if_needed_at(index)
    }

    fn reset(&mut self) -> Result<()> {
        self.debug_assert_not_published();
        let guard = self.header().begin_write()?;
        self.holes.clear();
        self.updated.clear();
        self.vec.reset()?;
        guard.finish(Ok(()))
    }

    #[inline]
    fn is_dirty(&self) -> bool {
        self.vec.is_dirty() || self.holes_changed() || !self.updated.current.is_empty()
    }

    fn rollback(&mut self) -> Result<()> {
        self.debug_assert_not_published();
        self.header().check_writable()?;
        let bytes = self.vec.read_current_change_file()?;
        let (change, modifications, previous_holes) =
            ReadWriteRawVec::<I, T, S>::parse_mutable_changes(&bytes)?;
        let guard = self.header().begin_write()?;

        // Undo from the last save point, like the wrapped vec: unsaved updates are dropped (the
        // saved map holds what earlier undos restored and the stamp's values of rows written
        // since). Holes need no reset: the undo replaces them below.
        self.updated.restore();
        self.vec.rollback_change(change)?;
        // Restored rows past the stored length live in the pushed values: updates there are stale.
        self.truncate_mutations_at(self.vec.stored_len());
        for (index, value) in modifications {
            self.update_at(index, value)?;
        }
        self.holes.current = Arc::new(previous_holes);
        // The modifications may land in restored pushed rows: the next undo starts from them.
        self.vec.save_previous_for_rollback();
        self.holes.save();
        self.updated.save();
        guard.finish(Ok(()))
    }

    fn find_rollback_files(&self) -> Result<BTreeMap<Stamp, PathBuf>> {
        self.vec.find_rollback_files()
    }

    fn save_rollback_state(&mut self) {
        self.header().assert_writable();
        self.vec.save_previous_for_rollback();
        self.holes.save();
        self.updated.save();
    }
}
