#[cfg(unix)]
mod indexed;
mod inner;
pub(crate) mod metadata;
mod reader;
pub(crate) mod residency;

pub use metadata::RegionMetadata;
pub use reader::Reader;

use std::{
    collections::BTreeMap,
    fs::File,
    slice,
    sync::{Arc, atomic::Ordering},
};

use parking_lot::RwLockReadGuard;

use crate::{Database, Error, PAGE_SIZE, Result, TAIL_BYTES};

use self::{
    inner::RegionInner,
    metadata::MAX_RESERVED_SIZE,
    residency::{MMAP_RESIDENCY_MIN_BYTES, is_range_resident},
};

/// Named, dynamically-sized region within a database.
#[derive(Debug, Clone)]
#[must_use]
pub struct Region(pub(crate) Arc<RegionInner>);

impl Region {
    pub(crate) fn new(db: &Database, index: usize, meta: RegionMetadata) -> Self {
        Self(Arc::new(RegionInner::new(db, index, meta)))
    }

    pub fn create_reader(&self) -> Reader {
        Reader::new(self)
    }

    /// Holds the region stable for a scoped read, including buffered file I/O.
    /// Drop the guard before mutating this region.
    #[inline]
    pub fn read_lock(&self) -> RwLockReadGuard<'_, ()> {
        self.0.access.read_recursive()
    }

    #[inline(always)]
    fn read_range_locked<R>(
        &self,
        _access: &RwLockReadGuard<'_, ()>,
        offset: usize,
        len: usize,
        require_resident: bool,
        f: impl FnOnce(&[u8]) -> R,
    ) -> Option<R> {
        // SAFETY: `_access` keeps start and reservation stable; the length only grows under it.
        let (start, region_len, _) = unsafe { self.0.bounds() };
        if len > region_len || offset > region_len - len {
            return None;
        }
        let db = self.db();
        let mmap = db.inner.data.mapping();
        // A page can still be evicted between this check and the read: one harmless fault.
        if require_resident && !residency::is_mmap_range_resident(mmap, start + offset, len) {
            return None;
        }
        // SAFETY: the range lies within the region, `_access` prevents changes to these bytes (but
        // for unread writes, which never write them), and the mapping never moves.
        Some(f(unsafe {
            slice::from_raw_parts(mmap.as_ptr().add(start + offset), len)
        }))
    }

    /// Runs `f` on the `len` bytes at `offset`, borrowing nothing else: a value read this way
    /// never overlaps [`Self::write_indexed_unread`]'s writes of other values. `None` when the
    /// region does not hold them (a truncation may win the race against a length read earlier).
    pub fn with_read_range<R>(
        &self,
        offset: usize,
        len: usize,
        f: impl FnOnce(&[u8]) -> R,
    ) -> Option<R> {
        self.read_range_locked(&self.read_lock(), offset, len, false, f)
    }

    /// Runs `f` on the bytes in `range`, without blocking on the region lock and only when every
    /// VM page covering `range` is resident in memory (`mincore`).
    pub fn try_read_resident<R>(
        &self,
        range: std::ops::Range<usize>,
        f: impl FnOnce(&[u8]) -> R,
    ) -> Option<R> {
        let len = range.end.checked_sub(range.start)?;
        self.read_range_locked(
            &self.0.access.try_read_recursive()?,
            range.start,
            len,
            true,
            f,
        )
    }

    pub fn open_db_read_only_file(&self) -> Result<File> {
        self.db().open_read_only_file()
    }

    /// Returns whether mmap is preferred for a sequential region-relative byte range.
    ///
    /// Small ranges use mmap directly. Larger ranges use mmap only when conservative
    /// sampling finds the first and last pages plus one page per 16 MiB resident.
    /// Any missing sample or probing error prefers buffered I/O.
    /// This is a performance hint, not range validation: short ranges skip bounds
    /// checks. The caller must still validate reads against the region length.
    pub fn prefers_mmap(&self, offset: usize, len: usize) -> bool {
        if len < MMAP_RESIDENCY_MIN_BYTES {
            return true;
        }

        let db = self.db();
        let _access = self.read_lock();
        let meta = self.meta();
        let Some(end) = offset.checked_add(len) else {
            return false;
        };
        if end > meta.byte_len() {
            return false;
        }
        let absolute_start = meta.start() + offset;
        drop(meta);

        is_range_resident(db.inner.data.mapping(), absolute_start, len)
    }

    /// Ensures the region has at least `capacity` bytes of reserved space.
    ///
    /// Reserving capacity does not change the region's logical length or write
    /// into the added space. When the region cannot grow in place, its current
    /// contents are moved once to a sufficiently large contiguous range.
    pub fn reserve_capacity(&self, capacity: usize) -> Result<()> {
        if capacity <= self.meta().reserved() {
            return Ok(());
        }
        let db = self.db();
        let _access = self.0.access.write();
        let capacity = capacity
            .checked_next_multiple_of(PAGE_SIZE)
            .filter(|&size| size <= MAX_RESERVED_SIZE)
            .ok_or_else(|| Error::RegionSizeOverflow {
                current: self.meta().reserved(),
                requested: capacity,
            })?;
        let meta = self.meta();
        if capacity <= meta.reserved() {
            return Ok(());
        }
        let len = meta.byte_len();
        drop(meta);
        let _writes = self.reserve_inner(&db, capacity, len)?;
        db.regions().update_bounds(self.index(), &self.meta());
        Ok(())
    }

    /// Grows the in-memory allocation while the caller holds region access.
    /// Keep the returned barrier until replacement bytes and metadata are written;
    /// a truncating write copies only its prefix. Metadata slots stay unchanged here.
    fn reserve_inner<'a>(
        &self,
        db: &'a Database,
        capacity: usize,
        copy_len: usize,
    ) -> Result<RwLockReadGuard<'a, ()>> {
        let meta = self.meta();
        let start = meta.start();
        let reserved = meta.reserved();
        drop(meta);
        let writes = db.inner.mutation();
        let mut layout = db.layout_mut();
        let added = capacity - reserved;
        let next = start + reserved;
        let layout_end = layout.end();
        let following = layout.hole_size(next);
        let adjacent = following.is_some_and(|hole| hole >= added);
        // A smaller hole that ends the layout grows as the end does: taken whole, then past it.
        let end_hole = following.filter(|&hole| hole < added && next + hole == layout_end);
        let in_place = next == layout_end || adjacent || end_hole.is_some();
        let hole = if in_place {
            None
        } else {
            layout.find_smallest_adequate_hole(capacity)
        };
        let new_start = if in_place {
            start
        } else {
            hole.unwrap_or(layout_end)
        };
        let end = new_start
            .checked_add(capacity)
            .ok_or(Error::FileSizeOverflow {
                requested: capacity,
            })?;
        // Growth stays inside the mapping: it waits for no one.
        db.inner.data.ensure_len(end)?;
        if adjacent {
            layout.consume_hole(next, added);
        } else if let Some(hole) = end_hole {
            layout.consume_hole(next, hole);
        } else if !in_place {
            if hole.is_some() {
                layout.consume_hole(new_start, capacity);
            }
            layout.move_region(new_start, self);
        }
        let mut meta = self.0.meta.write();
        meta.set_start(new_start);
        meta.set_reserved(capacity);
        self.mark_tail_punch(db);
        drop(meta);
        drop(layout);
        if !in_place {
            // The layout now reserves the destination. Region access keeps readers out, and
            // the old range stays unallocated until the copy finishes.
            unsafe { db.inner.data.copy(start, new_start, copy_len) };
            db.layout_mut().free_hole(start, reserved);
        }
        Ok(writes)
    }

    /// Writes at or before the current end, extending the length if needed.
    #[inline]
    pub fn write_at(&self, data: &[u8], at: usize) -> Result<()> {
        self.write_with(data, at, false)
    }

    /// Writes fixed-size values at `at + index * value_len` within the current region length, in no
    /// particular order. All bounds are checked before writing. On unix the values go in whole-page
    /// chunks on a few threads (see `indexed`); elsewhere they are stored through the mapping. If a
    /// callback or value destructor panics, what was already written stays written. Callbacks and
    /// destructors must not access this database: this region's access and the database's mutation
    /// barrier are held throughout, so waiting on either from a callback would deadlock.
    pub fn write_indexed<T: Sync>(
        &self,
        values: BTreeMap<usize, T>,
        value_len: usize,
        at: usize,
        write_fn: impl Fn(&T, &mut [u8]) + Sync,
    ) -> Result<()> {
        self.write_indexed_with(values, value_len, at, write_fn, true)
    }

    /// [`Self::write_indexed`] while readers keep reading the region (the rest of the written pages
    /// is rewritten with its own bytes).
    ///
    /// # Safety
    /// Until it returns, nothing reads or borrows the written values: the region's readers borrow
    /// only the values they read ([`Self::with_read_range`]), never the written ones, and hold no
    /// [`Reader`] or wider slice.
    pub unsafe fn write_indexed_unread<T: Sync>(
        &self,
        values: BTreeMap<usize, T>,
        value_len: usize,
        at: usize,
        write_fn: impl Fn(&T, &mut [u8]) + Sync,
    ) -> Result<()> {
        self.write_indexed_with(values, value_len, at, write_fn, false)
    }

    fn write_indexed_with<T: Sync>(
        &self,
        values: BTreeMap<usize, T>,
        value_len: usize,
        at: usize,
        write_fn: impl Fn(&T, &mut [u8]) + Sync,
        exclude_readers: bool,
    ) -> Result<()> {
        let Some((&last, _)) = values.last_key_value() else {
            return Ok(());
        };
        let end = last
            .checked_mul(value_len)
            .and_then(|n| at.checked_add(n))
            .and_then(|n| n.checked_add(value_len))
            .expect("batch offset overflow");
        let db = self.db();
        let storage = &**db.inner;
        // Exclusive access keeps readers and other writers out; shared access with the writer lock,
        // only other writers. Either keeps the region's bounds stable.
        let _exclusive = exclude_readers.then(|| self.0.access.write());
        let _shared =
            (!exclude_readers).then(|| (self.0.access.read_recursive(), self.0.writer.lock()));
        let _writes = storage.mutation();
        // SAFETY: access keeps bounds stable; the barrier keeps hole punching out.
        let (region_start, region_len, _reserved) = unsafe { self.0.bounds() };
        assert!(end <= region_len, "batch bounds exceed region");
        let base = region_start + at;
        // SAFETY: at <= end <= region_len, so every value lies within this region; no reader reads
        // these values (access excludes readers, or the caller vouches for them), and the mapping
        // never moves.
        let store = |index: usize, value: &T| {
            let bytes = unsafe {
                let ptr = storage
                    .data
                    .mapping()
                    .as_mut_ptr()
                    .add(base + index * value_len);
                slice::from_raw_parts_mut(ptr, value_len)
            };
            write_fn(value, bytes);
        };
        #[cfg(unix)]
        indexed::write(
            &storage.data,
            region_start,
            _reserved,
            base,
            value_len,
            values,
            &store,
            &write_fn,
        )?;
        #[cfg(not(unix))]
        for (index, value) in &values {
            store(*index, value);
        }
        Ok(())
    }

    /// Keeps the first `from` bytes without changing reserved capacity.
    /// Returns an error if `from` exceeds the current length.
    pub fn truncate(&self, from: usize) -> Result<()> {
        if from == self.meta().byte_len() {
            return Ok(());
        }
        let db = self.db();
        let _access = self.0.access.write();
        let _writes = db.inner.mutation();
        let regions = db.regions();
        let meta = self.0.meta.read();
        if from > meta.byte_len() {
            return Err(Error::TruncateInvalid {
                from,
                current_len: meta.byte_len(),
            });
        }
        if from != meta.byte_len() {
            meta.set_len(from);
            self.mark_tail_punch(&db);
            regions.update_bounds(self.index(), &meta);
        }
        Ok(())
    }

    /// Truncates to `at`, then writes data there.
    #[inline]
    pub fn truncate_write(&self, at: usize, data: &[u8]) -> Result<()> {
        self.write_with(data, at, true)
    }

    /// An append within the reservation shares region access with readers: it writes past every
    /// reader's bounds, then publishes the length. Anything else, or growth past the reservation,
    /// takes access exclusively.
    #[inline]
    fn write_with(&self, data: &[u8], offset: usize, truncate: bool) -> Result<()> {
        if data.is_empty() {
            let len = self.meta().byte_len();
            if offset > len {
                return Err(Error::WriteOutOfBounds {
                    position: offset,
                    region_len: len,
                });
            }
            if !truncate || offset == len {
                return Ok(());
            }
        }
        let db = self.db();
        {
            let _access = self.0.access.read_recursive();
            let _writer = self.0.writer.lock();
            // SAFETY: shared access keeps start and reservation stable; the writer lock, the length.
            let (start, len, reserved) = unsafe { self.0.bounds() };
            let end = offset.saturating_add(data.len());
            let new_len = if truncate { end } else { end.max(len) };
            if offset == len && new_len <= reserved {
                let _writes = db.inner.mutation();
                // SAFETY: past every reader's bounds (`offset == len`), and `write_tail` only
                // writes and invalidates bytes strictly inside `[start + offset, start + end)`.
                unsafe { db.inner.data.write_tail(start + offset, data)? };
                if new_len != len {
                    self.publish_len(&db, new_len, len);
                }
                return Ok(());
            }
        }
        let _access = self.0.access.write();
        // SAFETY: access keeps metadata stable until this operation updates it.
        let (mut start, len, reserved) = unsafe { self.0.bounds() };
        if offset > len {
            return Err(Error::WriteOutOfBounds {
                position: offset,
                region_len: len,
            });
        }
        let end = offset
            .checked_add(data.len())
            .filter(|&end| end <= MAX_RESERVED_SIZE)
            .ok_or(Error::RegionSizeOverflow {
                current: reserved,
                requested: data.len(),
            })?;
        let new_len = if truncate { end } else { end.max(len) };
        let (reserved_copy_len, _writes) = if new_len > reserved {
            let mut capacity = reserved;
            while capacity < new_len {
                capacity = (capacity * 2).min(MAX_RESERVED_SIZE);
            }
            let copy_len = if truncate { offset } else { len };
            let writes = self.reserve_inner(&db, capacity, copy_len)?;
            start = self.meta().start();
            (Some(copy_len), writes)
        } else {
            (None, db.inner.mutation())
        };
        if new_len == end {
            // SAFETY: access excludes readers and overlapping writes to this region, and
            // `write_tail` only touches `[start + offset, start + end)`.
            if let Err(err) = unsafe { db.inner.data.write_tail(start + offset, data) } {
                if let Some(copy_len) = reserved_copy_len {
                    self.publish_len(&db, copy_len, len);
                }
                return Err(err.into());
            }
        } else {
            // SAFETY: access excludes readers and overlapping writes to this region.
            unsafe { db.inner.data.write(start + offset, data) };
        }
        if new_len != len {
            self.publish_len(&db, new_len, len);
        }
        Ok(())
    }

    /// Records a length the written bytes now cover, after them.
    fn publish_len(&self, db: &Database, new_len: usize, len: usize) {
        let regions = db.regions();
        let meta = self.0.meta.read();
        meta.set_len(new_len);
        if new_len < len {
            self.mark_tail_punch(db);
        }
        regions.update_bounds(self.index(), &meta);
    }

    /// How many bytes this region's tail holds, for its owner to ask as it opens the region. A tail
    /// written at another mark than `mark` doesn't follow what the region holds now: it is emptied.
    pub fn open_tail(&self, mark: u64) -> usize {
        let db = self.db();
        let _access = self.0.access.write();
        let (written_at, len) = db.inner.tails.header(self.index());
        if written_at == mark && len <= TAIL_BYTES as u64 {
            return len as usize;
        }
        self.empty_tail(&db);
        0
    }

    pub(crate) fn empty_tail(&self, db: &Database) {
        if db.inner.tails.header(self.index()).1 != 0 {
            db.inner.tails.write(self.index(), 0, 0, &[]);
        }
    }

    /// Runs `f` on the first `len` bytes of this region's tail.
    pub fn with_tail<R>(&self, len: usize, f: impl FnOnce(&[u8]) -> R) -> R {
        let db = self.db();
        let _access = self.read_lock();
        f(db.inner.tails.read(self.index(), len))
    }

    /// Keeps the first `keep` bytes of this region's tail and writes `data` after them,
    /// [`TAIL_BYTES`] at most together. `mark` says what the region holds without them
    /// ([`Self::open_tail`]).
    pub fn write_tail(&self, mark: u64, keep: usize, data: &[u8]) {
        let db = self.db();
        let _access = self.0.access.write();
        db.inner.tails.write(self.index(), mark, keep, data);
    }

    /// Removes this region and makes its space reusable. On failure the region
    /// and its allocation are unchanged.
    pub fn remove(self) -> Result<()> {
        let db = self.db();
        let _writes = db.inner.mutation();
        let mut layout = db.layout_mut();
        let mut regions = db.regions_mut();
        regions.check_removable(&self)?;
        layout.remove_region(&self);
        regions.remove(&self);
        db.mark_reclaim_pending();
        Ok(())
    }

    /// Marks the space past this region's length for the next compaction.
    pub(crate) fn mark_tail_punch(&self, db: &Database) {
        self.0.tail_needs_punch.store(true, Ordering::Relaxed);
        db.mark_reclaim_pending();
    }

    pub(crate) fn ptr_eq(&self, other: &Region) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// This region's number among its database's, the lowest free one when it was made.
    pub fn index(&self) -> usize {
        self.0.index
    }

    /// Borrows the region's current metadata. Drop this guard before mutations.
    /// Hold [`Self::read_lock`] as well when using its bounds for buffered I/O.
    pub fn meta(&self) -> RwLockReadGuard<'_, RegionMetadata> {
        self.0.meta.read()
    }

    #[inline]
    pub fn db(&self) -> Database {
        self.0.db.upgrade()
    }
}
