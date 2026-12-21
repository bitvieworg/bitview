//! Batched affine inversion and 5-bit GLV comb-cache `libsecp256k1` bindings for Bitview silent
//! payments (see `UPSTREAM.md`).

use std::{
    ffi::{CStr, c_char, c_int, c_uchar, c_uint, c_void},
    ptr::{self, NonNull},
};

/// `SECP256K1_EC_COMPRESSED = SECP256K1_FLAGS_TYPE_COMPRESSION | SECP256K1_FLAGS_BIT_COMPRESSION`.
const SECP256K1_EC_COMPRESSED: c_uint = (1 << 1) | (1 << 8);

#[repr(C)]
struct RawContext {
    _opaque: c_int,
}

#[repr(C)]
struct RawGlvCombCache {
    _opaque: c_int,
}

/// Library-internal representation of a secp256k1 public key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublicKey([u8; 64]);

impl PublicKey {
    /// Parses a 33- or 65-byte SEC1-encoded public key.
    pub fn from_slice(bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() {
            return None;
        }
        let mut pk = Self([0; 64]);
        let ok = unsafe {
            brksecp256k1_ec_pubkey_parse(
                brksecp256k1_context_no_precomp,
                &mut pk,
                bytes.as_ptr(),
                bytes.len(),
            )
        };
        (ok == 1).then_some(pk)
    }

    /// Serializes this public key in 33-byte compressed SEC1 form.
    pub fn serialize(&self) -> [u8; 33] {
        let mut out = [0u8; 33];
        let mut len = out.len();
        let ok = unsafe {
            brksecp256k1_ec_pubkey_serialize(
                brksecp256k1_context_no_precomp,
                out.as_mut_ptr(),
                &mut len,
                self,
                SECP256K1_EC_COMPRESSED,
            )
        };
        debug_assert_eq!(ok, 1);
        debug_assert_eq!(len, 33);
        out
    }
}

/// Per-worker 1,024-slot 5-bit GLV comb cache with a 65,536-entry seen-once filter for
/// [`tweak_mul_batch`], allocated in C and freed on drop.
pub struct GlvCombCache {
    ptr: NonNull<RawGlvCombCache>,
}

// SAFETY: Each `GlvCombCache` exclusively owns its heap allocation and is only mutated through
// `&mut self`, so moving it across threads is safe.
unsafe impl Send for GlvCombCache {}

impl GlvCombCache {
    /// Allocates a zero-initialized comb cache, returning `None` on allocation failure.
    pub fn new() -> Option<Self> {
        let ptr = unsafe { brksecp256k1_glv_comb_cache_new() };
        NonNull::new(ptr).map(|ptr| Self { ptr })
    }
}

impl Drop for GlvCombCache {
    fn drop(&mut self) {
        unsafe { brksecp256k1_glv_comb_cache_free(self.ptr.as_ptr()) };
    }
}

/// Combines each candidate's keys `in_pks[offsets[i]..offsets[i + 1]]` into `out_pks[i]`, setting
/// `out_ok[i]` to `1` on success and `0` when a candidate has no keys or sums to infinity.
///
/// Multi-key sums share field inversions in chunks of 256.
pub fn combine_batch(
    in_pks: &[PublicKey],
    offsets: &[usize],
    out_pks: &mut Vec<PublicKey>,
    out_ok: &mut Vec<u8>,
) {
    let Some(count) = offsets.len().checked_sub(1) else {
        out_pks.clear();
        out_ok.clear();
        return;
    };
    if count == 0 {
        out_pks.clear();
        out_ok.clear();
        return;
    }
    assert!(
        offsets.windows(2).all(|w| w[0] <= w[1]) && offsets[count] <= in_pks.len(),
        "invalid combine_batch offsets"
    );
    out_pks.resize(count, PublicKey([0; 64]));
    out_ok.resize(count, 0);
    let ret = unsafe {
        brksecp256k1_ec_pubkey_combine_batch_var(
            brksecp256k1_context_no_precomp,
            out_pks.as_mut_ptr(),
            out_ok.as_mut_ptr(),
            in_pks.as_ptr(),
            offsets.as_ptr(),
            count,
        )
    };
    debug_assert_eq!(ret, 1);
}

/// Multiplies each `(pks[i], tweaks32[i])` into a compressed 33-byte point in `out_ser33[i]`,
/// setting `out_ok[i]` to `1` on success and `0` when the scalar overflows, is zero, or the
/// product is infinity.
///
/// Shares field inversions in chunks of 256 and accelerates repeated points through `comb_cache`
/// when provided.
pub fn tweak_mul_batch(
    pks: &[PublicKey],
    tweaks32: &[[u8; 32]],
    out_ser33: &mut Vec<[u8; 33]>,
    out_ok: &mut Vec<u8>,
    comb_cache: Option<&mut GlvCombCache>,
) {
    let count = pks.len();
    assert_eq!(tweaks32.len(), count);
    if count == 0 {
        out_ser33.clear();
        out_ok.clear();
        return;
    }
    out_ser33.resize(count, [0; 33]);
    out_ok.resize(count, 0);
    let comb_ptr = comb_cache.map_or(ptr::null_mut(), |cache| cache.ptr.as_ptr());
    let ret = unsafe {
        brksecp256k1_ec_pubkey_tweak_mul_batch_var(
            brksecp256k1_context_no_precomp,
            pks.as_ptr(),
            tweaks32.as_ptr().cast::<u8>(),
            out_ser33.as_mut_ptr().cast::<u8>(),
            out_ok.as_mut_ptr(),
            count,
            comb_ptr,
        )
    };
    debug_assert_eq!(ret, 1);
}

unsafe extern "C" {
    static brksecp256k1_context_no_precomp: *const RawContext;

    fn brksecp256k1_ec_pubkey_parse(
        cx: *const RawContext,
        pk: *mut PublicKey,
        input: *const c_uchar,
        in_len: usize,
    ) -> c_int;

    fn brksecp256k1_ec_pubkey_serialize(
        cx: *const RawContext,
        output: *mut c_uchar,
        out_len: *mut usize,
        pk: *const PublicKey,
        flags: c_uint,
    ) -> c_int;

    fn brksecp256k1_glv_comb_cache_new() -> *mut RawGlvCombCache;
    fn brksecp256k1_glv_comb_cache_free(cache: *mut RawGlvCombCache);

    fn brksecp256k1_ec_pubkey_combine_batch_var(
        cx: *const RawContext,
        out_pks: *mut PublicKey,
        out_ok: *mut c_uchar,
        in_pks: *const PublicKey,
        offsets: *const usize,
        count: usize,
    ) -> c_int;

    fn brksecp256k1_ec_pubkey_tweak_mul_batch_var(
        cx: *const RawContext,
        pks: *const PublicKey,
        tweaks32: *const c_uchar,
        out_ser33: *mut c_uchar,
        out_ok: *mut c_uchar,
        count: usize,
        comb_cache: *mut RawGlvCombCache,
    ) -> c_int;
}

// Default illegal-argument callback invoked by the vendored `libsecp256k1`.
// `message` must point to a valid NUL-terminated C string.
#[unsafe(no_mangle)]
unsafe extern "C" fn brksecp256k1_default_illegal_callback_fn(
    message: *const c_char,
    _data: *mut c_void,
) {
    // SAFETY: libsecp256k1 passes a static NUL-terminated ASCII string literal.
    let msg = unsafe { CStr::from_ptr(message) }.to_string_lossy();
    panic!("[bitview_secp256k1_sys] illegal argument: {msg}");
}

// Default internal-error callback invoked by the vendored `libsecp256k1`.
// `message` must point to a valid NUL-terminated C string.
#[unsafe(no_mangle)]
unsafe extern "C" fn brksecp256k1_default_error_callback_fn(
    message: *const c_char,
    _data: *mut c_void,
) {
    // SAFETY: libsecp256k1 passes a static NUL-terminated ASCII string literal.
    let msg = unsafe { CStr::from_ptr(message) }.to_string_lossy();
    panic!("[bitview_secp256k1_sys] internal consistency check failed: {msg}");
}
