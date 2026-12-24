//! In-place updates and their undo records, for the `MutableVec` wrapping this vec.

use std::collections::{BTreeMap, BTreeSet};

use bitview_exit::Exit;

use super::{super::RawStrategy, ReadWriteRawVec};
use crate::{
    AnyStoredVec, Bytes, ChangeCursor, ChangeData, HEADER_OFFSET, ReadWriteBaseVec, Result,
    SIZE_OF_U64, Stamp, VecIndex, VecReader, VecValue,
};

impl<I, T, S> ReadWriteRawVec<I, T, S>
where
    I: VecIndex,
    T: VecValue,
    S: RawStrategy<T>,
{
    #[inline(always)]
    pub(crate) fn rollback_len(&self) -> usize {
        self.base.previous_stored_len
    }

    #[inline]
    pub(crate) fn pushed_mut(&mut self) -> &mut Vec<T> {
        self.base.mut_pushed()
    }

    pub(crate) fn write_updates(
        &mut self,
        updated: BTreeMap<usize, T>,
        unread: bool,
    ) -> Result<()> {
        debug_assert!(Exit::is_locked(), "vecdb write outside the exit lock");
        let region = self.region();
        if self.base.unread_updates || unread {
            // SAFETY: either the importer vouched for its readers
            // (`ImportOptions::with_unread_updates`), or `MutableVec::publish_pending`
            // installed `PublishedPending` so concurrent readers never touch updated slots.
            unsafe {
                region.write_indexed_unread(
                    updated,
                    Self::SIZE_OF_T,
                    HEADER_OFFSET,
                    S::write_to_slice,
                )
            }
        } else {
            region.write_indexed(updated, Self::SIZE_OF_T, HEADER_OFFSET, S::write_to_slice)
        }
        .map_err(Into::into)
    }

    /// Serializes the value each index held before its pending update: from `previous` when
    /// it was already updated, else from storage.
    pub(crate) fn append_previous_values(
        &self,
        indices: &[usize],
        previous: &BTreeMap<usize, T>,
        bytes: &mut Vec<u8>,
    ) {
        let reader = VecReader::<I, T, S>::from_read_write(self);
        for &index in indices {
            match previous.get(&index) {
                Some(value) => S::write_to_vec(value, bytes),
                None => S::write_to_vec(&reader.get_at(index), bytes),
            }
        }
    }

    /// Parses a mutable change file: the base change data, then the previous values of updated
    /// indexes, then the previous holes.
    pub(crate) fn parse_mutable_changes(
        bytes: &[u8],
    ) -> Result<(ChangeData<T>, Vec<(usize, T)>, BTreeSet<usize>)> {
        let mut cursor = ChangeCursor::new(bytes);
        let change = ReadWriteBaseVec::<I, T>::parse_change_data::<S>(&mut cursor)?;
        let modified_len = cursor.read_u64()?;
        let indices = cursor.read_values(modified_len, SIZE_OF_U64, usize::from_bytes)?;
        let values = cursor.read_values(modified_len, Self::SIZE_OF_T, S::read)?;
        let previous_holes_len = cursor.read_u64()?;
        let previous_holes = cursor
            .read_values(previous_holes_len, SIZE_OF_U64, usize::from_bytes)?
            .into_iter()
            .collect();
        Ok((
            change,
            indices.into_iter().zip(values).collect(),
            previous_holes,
        ))
    }

    pub(crate) fn save_change_file(&self, stamp: Stamp, bytes: &[u8]) -> Result<()> {
        self.base.save_change_file(stamp, bytes)
    }

    pub(crate) fn read_current_change_file(&self) -> Result<Vec<u8>> {
        self.base.read_current_change_file()
    }

    pub(crate) fn save_previous(&mut self) {
        self.base.save_prev();
    }

    pub(crate) fn save_previous_for_rollback(&mut self) {
        self.base.save_prev_for_rollback();
    }
}
