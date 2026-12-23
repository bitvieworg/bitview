/// `b`, with the branch where it fails marked rare (`std::hint::likely` is still unstable).
#[inline]
pub fn likely(b: bool) -> bool {
    if !b {
        std::hint::cold_path();
    }
    b
}

/// `b`, with the branch where it holds marked rare (`std::hint::unlikely` is still unstable).
#[inline]
pub fn unlikely(b: bool) -> bool {
    if b {
        std::hint::cold_path();
    }
    b
}
