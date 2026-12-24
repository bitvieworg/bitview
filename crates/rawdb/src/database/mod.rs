mod background_tasks;
pub(crate) mod data_file;
mod hole_punch;
mod inner;
mod layout;
mod locked_file;
mod metadata_file;
mod mmap;
mod owner;
mod regions;
pub(crate) mod weak;

use std::{
    fmt,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use log::debug;
use parking_lot::{RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::{Error, PAGE_SIZE, Region, RegionMetadata, Result};

use self::{
    background_tasks::BackgroundTasks, data_file::DataFile, inner::DatabaseInner, layout::Layout,
    owner::DatabaseOwner, regions::Regions,
};

const COMPACTED_MARKER: &str = ".compacted";

fn read_compacted_stamp(path: &Path) -> Option<[u64; 3]> {
    let bytes = fs::read(path).ok()?;
    let bytes: [u8; 24] = bytes.try_into().ok()?;
    let ([a, b, c], []) = bytes.as_chunks::<8>() else {
        return None;
    };
    Some([
        u64::from_le_bytes(*a),
        u64::from_le_bytes(*b),
        u64::from_le_bytes(*c),
    ])
}

/// Memory-mapped database with region-based storage and hole punching.
#[derive(Clone)]
#[must_use]
pub struct Database {
    pub(crate) inner: Arc<DatabaseOwner>,
}

impl Database {
    /// Opens or creates a database at `path`.
    pub fn open(path: &Path) -> Result<Self> {
        fs::create_dir_all(path)?;
        let data = DataFile::open(&path.join("data"))?;
        let mut regions = Regions::open(path)?;
        let current_stamp = [
            regions.content_hash(),
            data.len() as u64,
            data.allocated_blocks()?,
        ];
        let needs_punch = !read_compacted_stamp(&path.join(COMPACTED_MARKER)).is_some_and(
            |[hash, len, blocks]| {
                hash == current_stamp[0] && len == current_stamp[1] && current_stamp[2] <= blocks
            },
        );

        let owner = Arc::new_cyclic(|foreground| {
            let storage = Arc::new(DatabaseInner {
                path: path.to_owned(),
                foreground: foreground.clone(),
                writes: RwLock::new(()),
                layout: RwLock::new(Layout::default()),
                regions: RwLock::new(regions),
                data,
                tasks: BackgroundTasks::default(),
                // Without a matching marker, the file past the layout and its gaps may hold data
                // from before opening (including after a rollback or a non-sparse copy).
                reclaim_pending: AtomicBool::new(needs_punch),
                removed_region: AtomicBool::new(false),
                compacted_dirty: AtomicBool::new(false),
            });
            let background = Arc::new(DatabaseOwner {
                storage: storage.clone(),
                background: None,
            });
            DatabaseOwner {
                storage,
                background: Some(background),
            }
        });
        let db = Self { inner: owner };

        let imported = db.regions_mut().fill(&db, needs_punch)?;
        *db.layout_mut() = Layout::from_regions(imported, needs_punch)?;

        debug!("{}: opened with {} regions", db, db.regions().len());

        Ok(db)
    }

    /// Cached mapped file length (no syscall).
    fn file_len(&self) -> usize {
        self.inner.data.len()
    }

    /// Grows the file if needed (doubles size, 1 MiB floor, sparse-file friendly).
    pub fn set_min_len(&self, len: usize) -> Result<()> {
        if len <= self.file_len() {
            return Ok(());
        }
        self.inner.data.ensure_len(len)
    }

    /// Identifiers of every region in the database, sorted.
    pub fn region_ids(&self) -> Vec<String> {
        let mut ids = self.regions().ids().map(str::to_owned).collect::<Vec<_>>();
        ids.sort_unstable();
        ids
    }

    pub fn region(&self, id: &str) -> Option<Region> {
        let region = self.regions().get(id).cloned();
        if let Some(region) = &region {
            region.0.mark_accessed();
        }
        region
    }

    pub fn create_region_if_needed(&self, id: &str) -> Result<Region> {
        if let Some(region) = self.region(id) {
            return Ok(region);
        }
        RegionMetadata::validate_id(id)?;
        let _writes = self.inner.mutation();
        let mut layout = self.layout_mut();
        let mut regions = self.regions_mut();
        if let Some(region) = regions.get(id).cloned() {
            region.0.mark_accessed();
            return Ok(region);
        }
        let hole = layout.find_smallest_adequate_hole(PAGE_SIZE);
        let start = hole.unwrap_or_else(|| layout.end());
        let end = start
            .checked_add(PAGE_SIZE)
            .ok_or(Error::FileSizeOverflow { requested: start })?;
        // Growth stays inside the mapping: it waits for no one.
        self.inner.data.ensure_len(end)?;
        let region = regions.create(self, Arc::from(id), start)?;
        if hole.is_some() {
            layout.consume_hole(start, PAGE_SIZE);
            region.mark_tail_punch(self);
        }
        layout.insert_region(start, &region);
        region.0.mark_accessed();
        Ok(region)
    }

    pub fn remove_region_if_exists(&self, id: &str) -> Result<()> {
        match self.remove_region(id) {
            Ok(()) | Err(Error::RegionNotFound) => Ok(()),
            Err(e) => Err(e),
        }
    }

    pub fn remove_region(&self, id: &str) -> Result<()> {
        let Some(region) = self.region(id) else {
            return Err(Error::RegionNotFound);
        };
        region.remove()
    }

    /// Removes every region that has not been returned by [`Self::region`]
    /// or [`Self::create_region_if_needed`] since this database was opened. Where that or anything
    /// before it removed a region, its room goes back to the disk now: what is computed next may
    /// need it. Otherwise the space to reclaim waits for a [`Self::compact`].
    pub fn retain_accessed_regions(&self) -> Result<()> {
        let layout = self.inner.layout.read();
        let regions_to_remove: Vec<_> = layout
            .regions()
            .filter(|region| !region.0.was_accessed())
            .cloned()
            .collect();
        drop(layout);
        debug!(
            "{}: removing {} unused regions",
            self,
            regions_to_remove.len()
        );
        for region in regions_to_remove {
            region.remove()?;
        }
        let writes = self.inner.exclusive_mutation();
        self.regions_mut().shrink_to_fit()?;
        self.inner.compacted_dirty.store(true, Ordering::Relaxed);
        drop(writes);
        if self.inner.removed_region.load(Ordering::Relaxed) {
            self.compact()?;
        }
        Ok(())
    }

    pub(crate) fn open_read_only_file(&self) -> Result<File> {
        File::open(self.path().join("data")).map_err(Error::from)
    }

    /// Cancellable wait for use inside `run_bg` closures: returns whether the whole `dur`
    /// passed, false at once when `sync_bg_tasks` is called.
    pub fn bg_sleep(&self, dur: Duration) -> bool {
        self.inner.tasks.sleep(dur)
    }

    /// Whether [`Self::compact`] has space to reclaim: false once it ran and nothing was freed
    /// since, so callers can skip scheduling it.
    pub fn needs_compaction(&self) -> bool {
        self.inner.reclaim_pending.load(Ordering::Relaxed)
    }

    fn compacted_marker_path(&self) -> PathBuf {
        self.inner.path.join(COMPACTED_MARKER)
    }

    fn remove_compacted_marker(&self) {
        if let Err(err) = fs::remove_file(self.compacted_marker_path())
            && err.kind() != io::ErrorKind::NotFound
        {
            log::warn!("{self}: failed to remove {COMPACTED_MARKER}: {err}");
        }
    }

    /// Callers hold the mutation barrier.
    pub(crate) fn mark_reclaim_pending(&self) {
        if !self.inner.reclaim_pending.swap(true, Ordering::Relaxed) {
            self.remove_compacted_marker();
        }
    }

    fn write_compacted_stamp(&self) -> Result<()> {
        let stamp = [
            self.regions_mut().content_hash(),
            self.inner.data.len() as u64,
            self.inner.data.allocated_blocks()?,
        ];
        let mut bytes = [0u8; 24];
        for (slot, value) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(stamp) {
            *slot = value.to_le_bytes();
        }
        fs::write(self.compacted_marker_path(), bytes)?;
        Ok(())
    }

    /// Punches holes to reclaim disk space.
    pub fn compact(&self) -> Result<()> {
        let _writes = self.inner.exclusive_mutation();
        if !self.inner.reclaim_pending.load(Ordering::Relaxed) {
            #[cfg(debug_assertions)]
            debug_assert!(self.inner.layout.read().is_clean());
            if self.inner.compacted_dirty.swap(false, Ordering::Relaxed) {
                self.write_compacted_stamp()?;
            }
            return Ok(());
        }
        let i = Instant::now();
        let r = self.punch_holes(&_writes);
        // A failed punch keeps its marks: the next compaction retries.
        if r.is_ok() {
            self.write_compacted_stamp()?;
            self.inner.reclaim_pending.store(false, Ordering::Relaxed);
            self.inner.removed_region.store(false, Ordering::Relaxed);
            self.inner.compacted_dirty.store(false, Ordering::Relaxed);
        }
        debug!("{}: compact in {:?}", self, i.elapsed());
        r
    }

    /// Runs `f` on a background thread. The last foreground owner joins pending
    /// tasks on drop. Use `sync_bg_tasks()` to observe errors explicitly.
    /// Background callbacks must not join their own database's tasks.
    pub fn run_bg(&self, f: impl FnOnce(&Self) -> Result<()> + Send + 'static) {
        // The worker owns the storage, but not the foreground shutdown guard.
        let db = Self {
            inner: self
                .inner
                .background
                .as_ref()
                .unwrap_or(&self.inner)
                .clone(),
        };
        self.inner.tasks.spawn(move || f(&db));
    }

    /// Wakes `bg_sleep` waiters and joins every pending task, even if one fails
    /// or panics. Returns the first error after all tasks have been joined.
    pub fn sync_bg_tasks(&self) -> Result<()> {
        self.inner.tasks.join()
    }

    fn punch_holes(&self, _writes: &RwLockWriteGuard<'_, ()>) -> Result<()> {
        let mut layout = self.layout_mut();
        let mut punched = 0usize;

        // Keep each region boundary stable while deriving and punching its tail.
        for region in layout.regions() {
            if !region.0.tail_needs_punch.load(Ordering::Relaxed) {
                continue;
            }

            // SAFETY: compaction holds the exclusive mutation barrier.
            let (rstart, len, reserved) = unsafe { region.0.bounds() };
            let ceil_len = len.next_multiple_of(PAGE_SIZE);

            if ceil_len < reserved {
                let start = rstart + ceil_len;
                let hole = reserved - ceil_len;
                self.inner.data.punch_hole(start, hole)?;
                punched += 1;
            }

            region.0.tail_needs_punch.store(false, Ordering::Relaxed);
        }

        // The layout write lock prevents holes from being allocated while they are punched. No
        // per-region lock is needed for free space.
        let file_end = self.file_len() / PAGE_SIZE * PAGE_SIZE;
        punched += layout.reclaim(file_end, |start, len| {
            self.inner.data.punch_hole(start, len)
        })?;

        drop(layout);

        // KEEP_SIZE preserves file length; the kernel zeroes punched pages.
        debug!("{}: punched {} holes", self, punched);
        Ok(())
    }

    pub(crate) fn regions(&self) -> RwLockReadGuard<'_, Regions> {
        self.inner.regions.read()
    }

    pub(crate) fn regions_mut(&self) -> RwLockWriteGuard<'_, Regions> {
        self.inner.regions.write()
    }

    pub(crate) fn layout_mut(&self) -> RwLockWriteGuard<'_, Layout> {
        self.inner.layout.write()
    }

    pub fn path(&self) -> &Path {
        &self.inner.path
    }

    #[inline]
    fn name(&self) -> &str {
        self.path()
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("unknown")
    }
}

impl fmt::Display for Database {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
