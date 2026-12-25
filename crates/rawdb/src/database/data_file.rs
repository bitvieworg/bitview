#[cfg(unix)]
use std::{
    ffi::CString,
    mem::MaybeUninit,
    os::{
        fd::AsRawFd,
        unix::{ffi::OsStrExt, fs::FileExt},
    },
};
#[cfg(target_os = "macos")]
use std::slice;
use std::{
    fs::File,
    io,
    path::Path,
    ptr,
    sync::atomic::{AtomicUsize, Ordering},
};

use memmap2::{MmapOptions, MmapRaw};
use parking_lot::Mutex;

use crate::{Error, PAGE_SIZE, Result};

use super::{hole_punch::punch_hole, locked_file::open_locked_file, mmap::write_to_mmap};

/// One OS page on Apple silicon, a multiple of the 4 KiB pages elsewhere.
#[cfg(unix)]
pub(crate) const IO_PAGE: usize = 16 * 1024;

/// Max pages per uncached tail-append chunk (4 MiB).
#[cfg(target_os = "macos")]
const MAX_TAIL_CHUNK_PAGES: usize = 256;

/// A page-aligned page, so uncached I/O can use the buffer directly instead of falling back to the cache.
#[cfg(target_os = "macos")]
#[derive(Clone, Copy)]
#[repr(C, align(16384))]
pub(crate) struct Page([u8; IO_PAGE]);

#[cfg(target_os = "macos")]
impl Page {
    pub(crate) const ZERO: Self = Self([0; IO_PAGE]);

    pub(crate) fn slice_as_bytes_mut(pages: &mut [Self]) -> &mut [u8] {
        // SAFETY: `Page` is `#[repr(C)]` over `[u8; IO_PAGE]` with size == IO_PAGE (checked below),
        // so a slice of `Page` is contiguous initialized bytes.
        unsafe { slice::from_raw_parts_mut(pages.as_mut_ptr().cast::<u8>(), pages.len() * IO_PAGE) }
    }
}

#[cfg(target_os = "macos")]
const _: () = {
    assert!(std::mem::align_of::<Page>() == IO_PAGE);
    assert!(std::mem::size_of::<Page>() == IO_PAGE);
};

/// Owns the data file and its mapping, plus, on macOS, a second descriptor that bypasses the page cache.
pub(crate) struct DataFile {
    file: File,
    /// On macOS dirtying a cached page (through the mapping or pwrite) costs about 100 us per 16 KiB
    /// page, while uncached reads and writes keep the SSD busy in parallel. An uncached write drops the
    /// cached copy; uncached reads see unflushed writes through the mapping.
    #[cfg(target_os = "macos")]
    uncached: File,
    /// Maps the file's reserved address space once: growing the file inside it needs no remap, so
    /// the mapping never moves.
    mmap: MmapRaw,
    len: AtomicUsize,
    grow: Mutex<()>,
}

impl DataFile {
    pub(crate) fn open(path: &Path) -> Result<Self> {
        let file = open_locked_file(path)?;
        let len = usize::try_from(file.metadata()?.len()).map_err(|_| Error::FileSizeOverflow {
            requested: usize::MAX,
        })?;
        let mmap = MmapOptions::new()
            .len(Self::reservation(len))
            .map_raw(&file)?;
        #[cfg(target_os = "macos")]
        let uncached = {
            let uncached = File::options().read(true).write(true).open(path)?;
            set_page_cache(&uncached, false);
            uncached
        };
        Ok(Self {
            file,
            #[cfg(target_os = "macos")]
            uncached,
            mmap,
            len: AtomicUsize::new(len),
            grow: Mutex::default(),
        })
    }

    /// Address space reserved for a file of `len` bytes: four times its length, at least 1 TiB.
    /// Pages past the file's end are mapped but never touched until the file grows over them.
    fn reservation(len: usize) -> usize {
        len.saturating_mul(4)
            .max(1 << 40)
            .next_multiple_of(PAGE_SIZE)
    }

    pub(crate) fn len(&self) -> usize {
        self.len.load(Ordering::Relaxed)
    }

    /// Physical blocks allocated to the data file on disk (`st_blocks` on Unix). Increases when a
    /// non-sparse copy fills holes, invalidating a copied `.compacted` marker.
    pub(crate) fn allocated_blocks(&self) -> Result<u64> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            Ok(self.file.metadata()?.blocks())
        }
        #[cfg(not(unix))]
        {
            Ok(0)
        }
    }

    /// Grows the file to at least `len` bytes inside its reserved mapping, so it never waits for
    /// readers: a writer may grow while holding locks readers wait on. Past the reservation (four
    /// times the file at open, at least 1 TiB) it fails; reopening reserves more.
    pub(crate) fn ensure_len(&self, len: usize) -> Result<()> {
        let len = Self::aligned_len(len)?;
        if self.len() >= len {
            return Ok(());
        }
        let reserved = self.mmap.len();
        if len > reserved {
            return Err(Error::ReservationExhausted {
                requested: len,
                reserved,
            });
        }
        let _grow = self.grow.lock();
        let current_len = self.len();
        if current_len >= len {
            return Ok(());
        }
        let target_len =
            Self::aligned_len(len.max(current_len.saturating_mul(2)).max(1024 * 1024))?
                .min(reserved);
        self.file.set_len(target_len as u64)?;
        self.len.store(target_len, Ordering::Relaxed);
        Ok(())
    }

    fn aligned_len(len: usize) -> Result<usize> {
        len.checked_next_multiple_of(PAGE_SIZE)
            .filter(|&len| len <= isize::MAX as usize)
            .ok_or(Error::FileSizeOverflow { requested: len })
    }

    /// The file's mapping: it never moves while the file is open.
    pub(crate) fn mapping(&self) -> &MmapRaw {
        &self.mmap
    }

    #[cfg(unix)]
    pub(crate) fn advise_read(&self, offset: usize, len: usize) {
        advise_read(&self.file, offset as u64, len);
    }

    /// # Safety
    /// Hold the mutation barrier and exclusive access to the destination bytes.
    pub(crate) unsafe fn write(&self, start: usize, bytes: &[u8]) {
        unsafe { write_to_mmap(&self.mmap, start, bytes) };
    }

    /// Writes `bytes` at `at`. On macOS, whole `IO_PAGE` pages strictly inside
    /// `[at, at + bytes.len())` go through the uncached descriptor and are invalidated from the
    /// mapping so large appends do not dirty the page cache; partial leading and trailing slices
    /// (including small writes spanning no whole `IO_PAGE`) use the mapping, keeping hot tip pages
    /// resident. Elsewhere this is a plain mapping write.
    ///
    /// Because `region_start <= at <= at + bytes.len() <= region_start + reserved`, any whole
    /// `IO_PAGE` inside `[at, at + bytes.len())` automatically lies within the region's own
    /// `IO_PAGE` pages (never touching a neighbor region) and strictly within `[at, at + bytes.len())`.
    ///
    /// # Safety
    /// Hold the mutation barrier and exclusive access to `[at, at + bytes.len())` (either past
    /// every concurrent reader's bounds on the shared append path, or with readers excluded on the
    /// exclusive path).
    pub(crate) unsafe fn write_tail(&self, at: usize, bytes: &[u8]) -> io::Result<()> {
        #[cfg(not(target_os = "macos"))]
        {
            // SAFETY: caller upholds `Self::write`'s contract for `[at, at + bytes.len())`.
            unsafe { self.write(at, bytes) };
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            let end = at + bytes.len();
            debug_assert!(end <= self.len());
            let aligned_start = at.next_multiple_of(IO_PAGE);
            let aligned_end = end / IO_PAGE * IO_PAGE;
            if aligned_start >= aligned_end {
                // SAFETY: caller holds the mutation barrier and exclusive access to `[at, end)`.
                unsafe { self.write(at, bytes) };
                return Ok(());
            }
            if aligned_start > at {
                // SAFETY: leading partial slice `[at, aligned_start)` lies inside `[at, end)`.
                unsafe { self.write(at, &bytes[..aligned_start - at]) };
            }

            let total_pages = (aligned_end - aligned_start) / IO_PAGE;
            let mut pages = vec![Page::ZERO; total_pages.min(MAX_TAIL_CHUNK_PAGES)];

            let mut chunk_pos = aligned_start;
            while chunk_pos < aligned_end {
                let chunk_pages = ((aligned_end - chunk_pos) / IO_PAGE).min(pages.len());
                let chunk_len = chunk_pages * IO_PAGE;
                let chunk_end = chunk_pos + chunk_len;
                let buf = Page::slice_as_bytes_mut(&mut pages[..chunk_pages]);

                buf.copy_from_slice(&bytes[chunk_pos - at..chunk_end - at]);
                self.write_uncached_and_invalidate(chunk_pos, buf)?;

                #[cfg(debug_assertions)]
                {
                    // SAFETY: `[chunk_pos, chunk_end)` lies inside `[at, end)` within the mapping,
                    // and the caller holds exclusive access to `[at, end)`.
                    let read_back = unsafe {
                        slice::from_raw_parts(self.mmap.as_ptr().add(chunk_pos), chunk_len)
                    };
                    assert!(
                        read_back == buf,
                        "write_tail read-back differs from uncached write at {chunk_pos}..{chunk_end}"
                    );
                }

                chunk_pos = chunk_end;
            }

            if aligned_end < end {
                // SAFETY: trailing partial slice `[aligned_end, end)` lies inside `[at, end)`.
                unsafe { self.write(aligned_end, &bytes[aligned_end - at..]) };
            }
            Ok(())
        }
    }

    /// # Safety
    /// Hold the mutation barrier and exclusively own the source and destination, two disjoint
    /// ranges within the mapping.
    pub(crate) unsafe fn copy(&self, src: usize, dst: usize, len: usize) {
        let mmap = &self.mmap;
        debug_assert!(src <= mmap.len() && len <= mmap.len() - src);
        debug_assert!(dst <= mmap.len() && len <= mmap.len() - dst);
        debug_assert!(src + len <= dst || dst + len <= src);
        // No shared reference over the entire mapping is formed.
        unsafe {
            ptr::copy_nonoverlapping(mmap.as_ptr().add(src), mmap.as_mut_ptr().add(dst), len)
        };
    }

    /// Reads through the uncached descriptor. Callers hold the mutation barrier and exclusive access to
    /// the range.
    #[cfg(target_os = "macos")]
    pub(crate) fn read_uncached(&self, start: usize, buf: &mut [u8]) -> io::Result<()> {
        self.uncached.read_exact_at(buf, start as u64)
    }

    /// Writes a page-aligned range through the uncached descriptor and drops its cached mapping
    /// pages (even on write failure, so a concurrent fault cannot retain stale bytes). Callers
    /// hold the mutation barrier and exclusive access to the range.
    #[cfg(target_os = "macos")]
    pub(crate) fn write_uncached_and_invalidate(
        &self,
        offset: usize,
        bytes: &[u8],
    ) -> io::Result<()> {
        debug_assert!(offset.is_multiple_of(IO_PAGE));
        debug_assert!(bytes.len().is_multiple_of(IO_PAGE));
        let written = self.write_uncached(offset, bytes);
        // Even after a failed write: a read racing it may have cached bytes the disk no longer
        // holds.
        let invalidated = self.invalidate(offset, bytes.len());
        written?;
        invalidated
    }

    /// Writes through the uncached descriptor. Callers hold the mutation barrier and exclusive access to
    /// the range.
    #[cfg(target_os = "macos")]
    fn write_uncached(&self, start: usize, buf: &[u8]) -> io::Result<()> {
        self.uncached.write_all_at(buf, start as u64)
    }

    /// Reads through the cached descriptor, leaving the range in the page cache. Callers hold the
    /// mutation barrier and exclusive access to the range.
    #[cfg(unix)]
    pub(crate) fn read_cached(&self, start: usize, buf: &mut [u8]) -> io::Result<()> {
        self.file.read_exact_at(buf, start as u64)
    }

    /// Drops cached mapping pages of a page-aligned range just written through the uncached
    /// descriptor, so the next mapping access reads the newly written bytes from disk. Callers
    /// hold the mutation barrier and exclusive access to the range.
    #[cfg(target_os = "macos")]
    fn invalidate(&self, start: usize, len: usize) -> io::Result<()> {
        // SAFETY: the caller's range lies within the mapping, and the uncached write has already
        // landed on disk through the unified buffer cache, so dropping cached pages only forces
        // subsequent accesses to reload what was just written.
        let result = unsafe {
            libc::msync(
                self.mmap.as_mut_ptr().add(start).cast(),
                len,
                libc::MS_INVALIDATE,
            )
        };
        if result == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    pub(crate) fn punch_hole(&self, start: usize, len: usize) -> Result<()> {
        punch_hole(&self.file, start, len)
    }
}

/// Toggles OS page caching on `file` (`F_NOCACHE` on macOS; no-op elsewhere). Passing `false`
/// prevents large sequential scans or temporary spills from evicting warm working-set pages;
/// pages already cached are still served from the cache.
pub fn set_page_cache(file: &File, cached: bool) {
    #[cfg(target_os = "macos")]
    // SAFETY: an advisory flag on an open descriptor; a failure only leaves caching unchanged.
    unsafe {
        libc::fcntl(file.as_raw_fd(), libc::F_NOCACHE, i32::from(!cached));
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (file, cached);
}

/// The bytes this process may still write on the disk `path` lies on.
#[cfg(unix)]
pub fn free_space(path: &Path) -> io::Result<u64> {
    let path = CString::new(path.as_os_str().as_bytes())?;
    let mut stat = MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: `path` is NUL-terminated and `stat` is a writable `statvfs`.
    if unsafe { libc::statvfs(path.as_ptr(), stat.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `statvfs` succeeded, so it initialized `stat`.
    let stat = unsafe { stat.assume_init() };
    Ok(u64::from(stat.f_bavail) * stat.f_frsize)
}

/// Asks the kernel to start reading a range of `file` into the page cache, without waiting for
/// it. On Linux `posix_fadvise(WILLNEED)` is the same call as macOS's `F_RDADVISE`: file offsets
/// on the descriptor, queued read-ahead, no mapping touched. Several ranges advised before any
/// is read reach the device as one batch rather than one read at a time.
#[cfg(unix)]
pub fn advise_read(file: &File, offset: u64, len: usize) {
    #[cfg(target_os = "macos")]
    let error = {
        // SAFETY: zero is valid for both integer fields and the padding.
        let mut request: libc::radvisory = unsafe { std::mem::zeroed() };
        request.ra_offset = offset as libc::off_t;
        request.ra_count = len.min(libc::c_int::MAX as usize) as libc::c_int;
        // SAFETY: the descriptor stays open and fcntl copies the request.
        let result = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_RDADVISE, &raw const request) };
        (result < 0).then(io::Error::last_os_error)
    };
    #[cfg(not(target_os = "macos"))]
    let error = {
        // SAFETY: the descriptor stays open; the call only reads its arguments.
        let result = unsafe {
            libc::posix_fadvise(
                file.as_raw_fd(),
                offset as libc::off_t,
                len as libc::off_t,
                libc::POSIX_FADV_WILLNEED,
            )
        };
        (result != 0).then(|| io::Error::from_raw_os_error(result))
    };
    // A hint, not a read: when it fails, the reads that follow fetch the same bytes one at a
    // time, so the answer is unchanged and only slower. Logged, never returned.
    if let Some(error) = error {
        log::debug!("read advice at {offset}+{len}: {error}");
    }
}
