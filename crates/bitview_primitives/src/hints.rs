/// `value`, with the branch where it holds marked rare (`std::hint::unlikely` is still unstable).
#[inline(always)]
pub(crate) fn unlikely(value: bool) -> bool {
    if value {
        std::hint::cold_path();
    }
    value
}
