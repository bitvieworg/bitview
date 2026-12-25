/// Implements `AnyStoredVec` and `WritableVec` for the raw and compressed read-write vecs, which
/// share their base vec, cache updates and change files. Each format supplies `write_pushed`
/// (persists the pushed values and a pending truncation), `hold_pushed` and `write_held_rows` (for
/// `hold`) and `written_len` (rows on disk or held for it).
macro_rules! impl_read_write_storage {
    ($vec:ident, $strategy:ident) => {
        impl<I, T, S, C: $crate::cache::CachePolicy> $crate::AnyStoredVec for $vec<I, T, S, C>
        where
            I: $crate::VecIndex,
            T: $crate::VecValue,
            S: $strategy<T>,
        {
            #[inline]
            fn db_path(&self) -> ::std::path::PathBuf {
                self.base.db_path()
            }

            #[inline]
            fn region(&self) -> &::rawdb::Region {
                &self.base.region
            }

            #[inline]
            fn header(&self) -> &$crate::Header {
                &self.base.header
            }

            #[inline]
            fn mut_header(&mut self) -> &mut $crate::Header {
                &mut self.base.read_only.header
            }

            #[inline]
            fn saved_stamped_changes(&self) -> u16 {
                self.base.saved_stamped_changes
            }

            #[inline]
            fn db(&self) -> ::rawdb::Database {
                self.base.db()
            }

            #[inline]
            fn real_stored_len(&self) -> usize {
                self.written_len()
            }

            #[inline]
            fn stored_len(&self) -> usize {
                self.base.stored_len()
            }

            fn write(&mut self) -> $crate::Result<bool> {
                debug_assert!(
                    ::bitview_exit::Exit::is_locked(),
                    "vecdb write outside the exit lock"
                );
                let wrote = self.write_pushed()?;
                self.base.unwritten_baseline = false;
                Ok(wrote)
            }

            fn hold(&mut self) -> $crate::Result<bool> {
                // A rollback's or a reset's state, or a new header, is written with its rows.
                let held = !self.base.unwritten_baseline
                    && !self.base.header.modified()
                    && self.hold_pushed()?;
                if !held {
                    self.write()?;
                }
                Ok(held)
            }

            fn write_held(&mut self) -> $crate::Result<bool> {
                debug_assert!(
                    ::bitview_exit::Exit::is_locked(),
                    "vecdb write outside the exit lock"
                );
                self.write_held_rows()
            }

            fn any_save_changes(&self, stamp: $crate::Stamp) -> $crate::Result<()> {
                self.base
                    .save_change_file(stamp, &self.serialize_changes()?)
            }

            fn any_write_checkpoint(&mut self, stamp: $crate::Stamp) -> $crate::Result<()> {
                self.stamped_write(stamp)?;
                if self.base.saved_stamped_changes > 0 {
                    self.base.save_prev();
                }
                Ok(())
            }

            fn any_remove_changes_above(&self, stamp: $crate::Stamp) -> $crate::Result<()> {
                self.base.remove_changes_above(stamp)
            }

            fn remove(self) -> $crate::Result<()> {
                Self::remove(self)
            }

            fn any_truncate_if_needed_at(&mut self, index: usize) -> $crate::Result<()> {
                $crate::WritableVec::truncate_if_needed_at(self, index)
            }

            fn any_reset(&mut self) -> $crate::Result<()> {
                $crate::WritableVec::reset(self)
            }
        }

        impl<I, T, S, C: $crate::cache::CachePolicy> $crate::WritableVec<I, T> for $vec<I, T, S, C>
        where
            I: $crate::VecIndex,
            T: $crate::VecValue,
            S: $strategy<T>,
        {
            #[inline]
            fn push(&mut self, value: T) {
                self.base.mut_pushed().push(value);
            }

            fn push_all(&mut self, len: usize, values: impl Iterator<Item = T>) {
                let pushed = self.base.mut_pushed();
                pushed.reserve(len);
                values.for_each(|value| pushed.push(value));
            }

            #[inline]
            fn pushed(&self) -> &[T] {
                self.base.pushed()
            }

            fn truncate_if_needed_at(&mut self, index: usize) -> $crate::Result<()> {
                self.with_cache_update(index, |this| {
                    if this.base.truncate_pushed(index) {
                        this.base.stored_len.set(index);
                    }
                    Ok(())
                })
            }

            fn reset(&mut self) -> $crate::Result<()> {
                debug_assert!(
                    ::bitview_exit::Exit::is_locked(),
                    "vecdb reset outside the exit lock"
                );
                self.with_cache_update(0, |this| {
                    this.base.truncate_pushed(0);
                    this.base.stored_len.set(0);
                    this.base.reset_base()
                })
            }

            fn is_dirty(&self) -> bool {
                self.base.unwritten_baseline
                    || !self.base.pushed().is_empty()
                    || self.base.stored_len() != $crate::AnyStoredVec::real_stored_len(self)
            }

            fn rollback(&mut self) -> $crate::Result<()> {
                let bytes = self.base.read_current_change_file()?;
                let change = $crate::ReadWriteBaseVec::<I, T>::parse_change_data::<S>(
                    &mut $crate::ChangeCursor::new(&bytes),
                )?;
                self.rollback_change(change)
            }

            fn find_rollback_files(
                &self,
            ) -> $crate::Result<::std::collections::BTreeMap<$crate::Stamp, ::std::path::PathBuf>>
            {
                self.base.find_rollback_files()
            }

            fn save_rollback_state(&mut self) {
                self.base.save_prev_for_rollback();
            }
        }

        impl<I, T, S, C: $crate::cache::CachePolicy> $vec<I, T, S, C>
        where
            I: $crate::VecIndex,
            T: $crate::VecValue,
            S: $strategy<T>,
        {
            pub(crate) fn with_cache_update<R>(
                &mut self,
                from: usize,
                write: impl FnOnce(&mut Self) -> $crate::Result<R>,
            ) -> $crate::Result<R> {
                C::update(self.cache.clone(), from, || write(self))
            }

            pub(crate) fn serialize_changes(&self) -> $crate::Result<Vec<u8>> {
                self.base
                    .serialize_changes::<S>(|from, to| self.collect_stored_range(from, to))
            }

            /// Undoes one parsed change record (see `ReadWriteBaseVec::apply_rollback`).
            pub(crate) fn rollback_change(
                &mut self,
                change: $crate::ChangeData<T>,
            ) -> $crate::Result<()> {
                let from = self.base.rollback_from(&change);
                self.with_cache_update(from, |this| {
                    this.base.apply_rollback(change);
                    Ok(())
                })
            }

            /// Flushes any staged `pushed` rows, then runs `write_inner` and clears
            /// `unwritten_baseline`.
            #[inline]
            pub(super) fn write_direct(
                &mut self,
                write_inner: impl FnOnce(&mut Self) -> $crate::Result<bool>,
            ) -> $crate::Result<bool> {
                let flushed = if !self.base.pushed().is_empty() {
                    $crate::AnyStoredVec::write(self)?
                } else {
                    false
                };
                let wrote = write_inner(self)?;
                self.base.unwritten_baseline = false;
                Ok(flushed || wrote)
            }
        }
    };
}

/// Implements `ReadableVec` for a raw or compressed stored vec, or a read-only clone of one,
/// through its [`StoredReads`](crate::variants::stored_reads::StoredReads).
macro_rules! impl_stored_readable {
    ($vec:ident, $strategy:ident) => {
        impl<I, T, S, C: $crate::cache::CachePolicy> $vec<I, T, S, C>
        where
            I: $crate::VecIndex,
            T: $crate::VecValue,
            S: $strategy<T>,
        {
            /// Starts reading the stored pages of a batch of point reads at sorted indexes, so
            /// the device serves them together (see [`rawdb::Reader::prefetch`]).
            pub fn prefetch(&self, indexes: impl IntoIterator<Item = I>) {
                $crate::variants::stored_reads::prefetch(
                    self,
                    indexes.into_iter().map($crate::VecIndex::to_usize),
                )
            }
        }

        impl<I, T, S, C: $crate::cache::CachePolicy> $crate::ReadableVec<I, T> for $vec<I, T, S, C>
        where
            I: $crate::VecIndex,
            T: $crate::VecValue,
            S: $strategy<T>,
        {
            #[inline]
            fn read_cached_into_at(&self, from: usize, to: usize, out: &mut Vec<T>) -> bool {
                $crate::variants::stored_reads::read_cached(self, from, to, out)
            }

            #[inline(always)]
            fn cursor_chunk_size(&self) -> usize {
                <Self as $crate::variants::stored_reads::StoredReads<T>>::CHUNK_SIZE
            }

            #[inline(always)]
            fn collect_one_at(&self, index: usize) -> Option<T> {
                $crate::variants::stored_reads::collect_one(self, index)
            }

            #[inline]
            fn collect_one_resident_at(&self, index: usize) -> Option<Option<T>> {
                $crate::variants::stored_reads::collect_one_resident(self, index)
            }

            #[inline(always)]
            fn read_into_at(&self, from: usize, to: usize, buf: &mut Vec<T>) {
                $crate::variants::stored_reads::read_into(self, from, to, buf)
            }

            #[inline]
            fn read_uncached_into_at(&self, from: usize, to: usize, buf: &mut Vec<T>) {
                $crate::variants::stored_reads::read_into_uncached(self, from, to, buf)
            }

            #[inline]
            fn prefetch_all_at(&self, indices: &[usize]) {
                $crate::variants::stored_reads::prefetch_all(self, indices);
            }

            #[inline]
            fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<T>) {
                $crate::variants::stored_reads::read_sorted(self, indices, out)
            }

            $crate::chunk_read_methods!(
                T,
                $crate::variants::stored_reads::for_each_chunk,
                $crate::variants::stored_reads::try_fold
            );
        }
    };
}
