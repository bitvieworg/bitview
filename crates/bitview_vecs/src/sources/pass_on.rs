/// The methods of one trait that a series passes straight to the vector in its field `$inner`,
/// inside an `impl` block: what the block still writes out is what the series does itself.
macro_rules! pass_on {
    (AnyVec => $inner:ident) => {
        fn version(&self) -> ::vecdb::Version {
            self.$inner.version()
        }

        fn name(&self) -> &str {
            self.$inner.name()
        }

        fn is_mutable(&self) -> bool {
            self.$inner.is_mutable()
        }
    };
    (AnyStoredVec => $inner:ident) => {
        fn db_path(&self) -> ::std::path::PathBuf {
            self.$inner.db_path()
        }

        fn region(&self) -> &::vecdb::Region {
            self.$inner.region()
        }

        fn header(&self) -> &::vecdb::Header {
            self.$inner.header()
        }

        fn mut_header(&mut self) -> &mut ::vecdb::Header {
            self.$inner.mut_header()
        }

        fn saved_stamped_changes(&self) -> u16 {
            self.$inner.saved_stamped_changes()
        }

        fn db(&self) -> ::vecdb::Database {
            self.$inner.db()
        }

        fn real_stored_len(&self) -> usize {
            self.$inner.real_stored_len()
        }

        fn stored_len(&self) -> usize {
            self.$inner.stored_len()
        }

        fn any_save_changes(&self, stamp: ::vecdb::Stamp) -> ::vecdb::Result<()> {
            self.$inner.any_save_changes(stamp)
        }

        fn any_remove_changes_above(&self, stamp: ::vecdb::Stamp) -> ::vecdb::Result<()> {
            self.$inner.any_remove_changes_above(stamp)
        }
    };
    (WritableVec => $inner:ident) => {
        #[inline]
        fn push(&mut self, value: T) {
            self.$inner.push(value);
        }

        #[inline]
        fn pushed(&self) -> &[T] {
            self.$inner.pushed()
        }

        fn is_dirty(&self) -> bool {
            self.$inner.is_dirty()
        }

        fn rollback(&mut self) -> ::vecdb::Result<()> {
            self.$inner.rollback()
        }

        fn find_rollback_files(
            &self,
        ) -> ::vecdb::Result<::std::collections::BTreeMap<::vecdb::Stamp, ::std::path::PathBuf>> {
            self.$inner.find_rollback_files()
        }

        fn save_rollback_state(&mut self) {
            self.$inner.save_rollback_state();
        }
    };
    // (All but the sorted read, which a series with day closes does itself.)
    (ReadableVec => $inner:ident) => {
        #[inline]
        fn read_cached_into_at(&self, from: usize, to: usize, out: &mut Vec<T>) -> bool {
            self.$inner.read_cached_into_at(from, to, out)
        }

        #[inline]
        fn cursor_chunk_size(&self) -> usize {
            self.$inner.cursor_chunk_size()
        }

        #[inline]
        fn read_into_at(&self, from: usize, to: usize, buf: &mut Vec<T>) {
            self.$inner.read_into_at(from, to, buf);
        }

        fn for_each_chunk_at(&self, from: usize, to: usize, f: &mut dyn FnMut(usize, &[T])) {
            self.$inner.for_each_chunk_at(from, to, f);
        }

        fn for_each_range_dyn_at(&self, from: usize, to: usize, f: &mut dyn FnMut(T)) {
            self.$inner.for_each_range_dyn_at(from, to, f);
        }

        #[inline]
        fn try_fold_range_at<B, E, F: FnMut(B, T) -> ::std::result::Result<B, E>>(
            &self,
            from: usize,
            to: usize,
            init: B,
            f: F,
        ) -> ::std::result::Result<B, E> {
            self.$inner.try_fold_range_at(from, to, init, f)
        }

        #[inline]
        fn collect_one_at(&self, index: usize) -> Option<T> {
            self.$inner.collect_one_at(index)
        }

        #[inline]
        fn prefetch_all_at(&self, indices: &[usize]) {
            self.$inner.prefetch_all_at(indices);
        }
    };
}

pub(super) use pass_on;
