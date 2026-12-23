use std::sync::atomic::{AtomicU64, Ordering};

/// How far a start's reading is: told by the indexer at each block of a walk over the whole chain, and by any start once
/// it has every block.
#[derive(Default)]
pub struct Progress(AtomicU64);

impl Progress {
    /// The block read, of the last to read.
    pub fn set(&self, height: u32, end: u32) {
        self.0.store(u64::from(end) << 32 | u64::from(height), Ordering::Relaxed);
    }

    /// The last block read and the last to read; `None` before either is told.
    pub fn get(&self) -> Option<(u32, u32)> {
        let both = self.0.load(Ordering::Relaxed);
        (both != 0).then_some((both as u32, (both >> 32) as u32))
    }
}
