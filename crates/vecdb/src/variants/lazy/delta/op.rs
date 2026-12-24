/// How a window view ([`LazyDeltaVec`](super::LazyDeltaVec)) combines the current value with the
/// value before the window.
///
/// `S` is the source type read from the vec, `T` the output type produced.
pub trait DeltaOp<S, T>: Send + Sync + 'static {
    /// The count passed to `combine`; by default the window's length, 0 for an empty one (it
    /// starts just past `h`).
    #[inline]
    fn count(h: usize, start: usize) -> usize {
        h + 1 - start
    }

    fn combine(current: S, before: S, count: usize) -> T;
}
