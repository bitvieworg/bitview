//! The mimalloc allocator (vendored C, see mimalloc/UPSTREAM.md) and eager memory collection for Bitview.
//!
//! Binaries choose mimalloc themselves:
//! `#[global_allocator] static GLOBAL: bitview_alloc::MiMalloc = bitview_alloc::MiMalloc;`.
//! This crate never installs an allocator, so libraries depending on it leave the choice to the
//! final binary. [`collect`] only affects memory mimalloc manages.

use std::{
    alloc::{GlobalAlloc, Layout},
    ffi::{c_int, c_long},
};

/// `mi_option_purge_delay` in `mimalloc/include/mimalloc.h` (`mi_option_e`).
const MI_OPTION_PURGE_DELAY: c_int = 15;
/// Milliseconds; arenas wait four times as long (`arena_purge_mult`). mimalloc's own is 1000.
const PURGE_DELAY_MS: c_long = 100;

unsafe extern "C" {
    safe fn mi_collect(force: bool);
    safe fn mi_option_set_default(option: c_int, value: c_long);
    fn mi_malloc_aligned(size: usize, alignment: usize) -> *mut u8;
    fn mi_zalloc_aligned(size: usize, alignment: usize) -> *mut u8;
    fn mi_realloc_aligned(ptr: *mut u8, new_size: usize, alignment: usize) -> *mut u8;
    fn mi_free(ptr: *mut u8);
}

pub struct MiMalloc;

unsafe impl GlobalAlloc for MiMalloc {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { mi_malloc_aligned(layout.size(), layout.align()) }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        unsafe { mi_zalloc_aligned(layout.size(), layout.align()) }
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        unsafe { mi_free(ptr) }
    }

    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        unsafe { mi_realloc_aligned(ptr, new_size, layout.align()) }
    }
}

/// Returns freed memory to the OS after 0.4 s in place of 4, unless `MIMALLOC_PURGE_DELAY` is set.
/// Call it first in `main`.
pub fn tune() {
    mi_option_set_default(MI_OPTION_PURGE_DELAY, PURGE_DELAY_MS);
}

/// Eagerly returns mimalloc's free memory to the OS.
/// Only call at natural pause points.
#[inline]
pub fn collect() {
    mi_collect(true)
}
