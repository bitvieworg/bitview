#[cfg(unix)]
use std::sync::{
    OnceLock,
    atomic::{AtomicU64, Ordering},
};
#[cfg(unix)]
use std::time::Instant;

#[cfg(unix)]
use libc::{_SC_PAGESIZE, mincore, sysconf};
use memmap2::MmapRaw;

pub(crate) const MMAP_RESIDENCY_MIN_BYTES: usize = 128 * 1024;
#[cfg(unix)]
const SAMPLE_BYTES: usize = 16 * 1024 * 1024;
#[cfg(unix)]
static VM_PAGE_SIZE: OnceLock<Option<usize>> = OnceLock::new();

/// The VM page size, if it divides the sampling window.
#[cfg(unix)]
pub(crate) fn vm_page_size() -> Option<usize> {
    *VM_PAGE_SIZE.get_or_init(|| {
        // SAFETY: this query has no pointer or ownership requirements.
        usize::try_from(unsafe { sysconf(_SC_PAGESIZE) })
            .ok()
            .filter(|&size| size > 0 && SAMPLE_BYTES.is_multiple_of(size))
    })
}

/// Whether a single page of the mapping is resident. The caller checked the bounds.
#[cfg(unix)]
pub(crate) fn is_page_resident(mmap: &MmapRaw, at: usize, page_size: usize) -> bool {
    let mut state = 0u8;
    // SAFETY: the page is within the mapping, and mincore writes one byte.
    let result = unsafe {
        mincore(
            mmap.as_ptr().add(at).cast_mut().cast(),
            page_size,
            (&raw mut state).cast(),
        )
    };
    result == 0 && state & 1 != 0
}

/// Samples the first, last, and one page per window of a non-empty in-bounds mapped range.
/// Unsupported page geometry, missing pages, and probe errors return false.
#[cfg(unix)]
pub(crate) fn is_range_resident(mmap: &MmapRaw, offset: usize, len: usize) -> bool {
    debug_assert!(len > 0);
    let Some(page_size) = vm_page_size() else {
        return false;
    };
    let start = offset / page_size * page_size;
    let end = (offset + len).next_multiple_of(page_size);
    let sampled_len = end - start;

    if end > mmap.len() {
        return false;
    }

    let is_resident = |at| is_page_resident(mmap, at, page_size);

    if !is_resident(start) || !is_resident(end - page_size) {
        return false;
    }

    let chunks = sampled_len.div_ceil(SAMPLE_BYTES);
    let mut state = (start as u64)
        .wrapping_mul(0x9e37_79b9_7f4a_7c15)
        .wrapping_add(sampled_len as u64);
    for chunk in 0..chunks {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;

        let chunk_start = chunk * SAMPLE_BYTES;
        let chunk_len = (sampled_len - chunk_start).min(SAMPLE_BYTES);
        let pages = chunk_len / page_size;
        let page = state as usize % pages;
        if !is_resident(start + chunk_start + page * page_size) {
            return false;
        }
    }

    true
}

/// Probes `[ptr, ptr + len)` with `mincore` and returns whether every touched page is resident.
///
/// # Safety
/// `ptr` must be page-aligned, `[ptr, ptr + len)` must lie within a live mapping, and `buf` must
/// have one byte per touched page.
#[cfg(unix)]
unsafe fn mincore_all_resident(ptr: *const u8, len: usize, buf: &mut [u8]) -> bool {
    // SAFETY: caller upholds page alignment, live mapping bounds, and status buffer size.
    let result = unsafe { mincore(ptr.cast_mut().cast(), len, buf.as_mut_ptr().cast()) };
    result == 0 && buf.iter().all(|state| state & 1 != 0)
}

#[cfg(unix)]
fn probe_resident(ptr: *const u8, mapping_len: usize, offset: usize, len: usize) -> bool {
    const STACK_PAGES: usize = 256;
    let Some(page_size) = vm_page_size() else {
        return false;
    };
    let Some(end) = offset.checked_add(len) else {
        return false;
    };
    if !ptr.addr().is_multiple_of(page_size) || end > mapping_len {
        return false;
    }
    if len == 0 {
        return true;
    }
    let aligned_start = offset / page_size * page_size;
    let mut stack = [0u8; STACK_PAGES];
    let chunk_bytes = STACK_PAGES * page_size;
    let mut pos = aligned_start;
    while pos < end {
        let chunk_len = (end - pos).min(chunk_bytes);
        let chunk_pages = chunk_len.div_ceil(page_size);
        // SAFETY: `ptr` and `pos` are page-aligned, `[pos, pos + chunk_len)` lies within the
        // mapping, and `stack[..chunk_pages]` has one byte per touched page.
        if !unsafe { mincore_all_resident(ptr.add(pos), chunk_len, &mut stack[..chunk_pages]) } {
            return false;
        }
        pos += chunk_len;
    }
    true
}

/// Whether every page of a page-aligned mapped range is in memory.
#[cfg(unix)]
pub(crate) fn is_fully_resident(mmap: &MmapRaw, offset: usize, len: usize) -> bool {
    let Some(page_size) = vm_page_size() else {
        return false;
    };
    offset.is_multiple_of(page_size) && probe_resident(mmap.as_ptr(), mmap.len(), offset, len)
}

#[cfg(unix)]
const ADVISE_SLOTS: usize = 32_768;
#[cfg(unix)]
const ADVISE_TICK_SECS: u64 = 4;
#[cfg(unix)]
const ADVISE_TTL_TICKS: u16 = 15;
#[cfg(unix)]
const ADVISE_TAG_MASK: u64 = (1u64 << 48) - 1;
#[cfg(unix)]
const ADVISE_MAX_TRACKED_PAGES: usize = 64;

#[cfg(unix)]
static ADVISE_EPOCH: OnceLock<Instant> = OnceLock::new();
#[cfg(unix)]
static ADVISE_TABLE: [AtomicU64; ADVISE_SLOTS] = [const { AtomicU64::new(0) }; ADVISE_SLOTS];

#[cfg(unix)]
#[inline]
fn advise_tick() -> u16 {
    let secs = ADVISE_EPOCH.get_or_init(Instant::now).elapsed().as_secs();
    ((secs / ADVISE_TICK_SECS) % 65_535) as u16 + 1
}

#[cfg(unix)]
#[inline]
fn advise_tick_fresh(stored: u16, now: u16) -> bool {
    if stored == 0 {
        return false;
    }
    let age = if now >= stored {
        now - stored
    } else {
        (65_535 - stored) + now
    };
    age <= ADVISE_TTL_TICKS
}

#[cfg(unix)]
#[inline]
fn mix64(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// Returns `true` when at least one VM page in `[offset, offset + len)` has not been advised
/// recently (within ~60s), recording those pages as advised before returning. Warm reads and
/// immediate duplicate `prefetch` calls skip both `mincore` and `F_RDADVISE` with zero syscalls;
/// cold reads issue `F_RDADVISE` directly without paying a preceding `mincore`.
pub fn should_advise_range(space_id: u64, offset: usize, len: usize) -> bool {
    #[cfg(unix)]
    {
        if len == 0 {
            return false;
        }
        let Some(page_size) = vm_page_size() else {
            return true;
        };
        let Some(end) = offset.checked_add(len) else {
            return true;
        };
        let first_page = offset / page_size;
        let last_page = (end - 1) / page_size;
        if last_page - first_page + 1 > ADVISE_MAX_TRACKED_PAGES {
            return true;
        }
        let now = advise_tick();
        let mut need_advise = false;
        let base = space_id.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        for page in first_page..=last_page {
            let h = mix64(base ^ (page as u64));
            let slot = &ADVISE_TABLE[(h as usize) & (ADVISE_SLOTS - 1)];
            let expected_tag = (h >> 16) & ADVISE_TAG_MASK;
            let cur = slot.load(Ordering::Relaxed);
            if (cur & ADVISE_TAG_MASK) != expected_tag
                || !advise_tick_fresh((cur >> 48) as u16, now)
            {
                need_advise = true;
                slot.store(((now as u64) << 48) | expected_tag, Ordering::Relaxed);
            }
        }
        need_advise
    }
    #[cfg(not(unix))]
    {
        let _ = (space_id, offset, len);
        true
    }
}

#[cfg(unix)]
pub(crate) fn is_mmap_range_resident(mmap: &MmapRaw, offset: usize, len: usize) -> bool {
    probe_resident(mmap.as_ptr(), mmap.len(), offset, len)
}

#[cfg(not(unix))]
pub(crate) fn is_mmap_range_resident(_mmap: &MmapRaw, _offset: usize, _len: usize) -> bool {
    false
}

/// Whether every page touching `[offset, offset + len)` of a page-aligned mapping is resident in
/// memory, using a 256-page stack buffer (zero allocation). Out-of-bounds ranges, unaligned
/// slices, probe errors, and non-Unix platforms return `false`.
pub fn is_mapped_range_resident(mapping: &[u8], offset: usize, len: usize) -> bool {
    #[cfg(unix)]
    {
        probe_resident(mapping.as_ptr(), mapping.len(), offset, len)
    }
    #[cfg(not(unix))]
    {
        let _ = (mapping, offset, len);
        false
    }
}

#[cfg(not(unix))]
pub(crate) fn is_range_resident(_mmap: &MmapRaw, _offset: usize, _len: usize) -> bool {
    false
}
