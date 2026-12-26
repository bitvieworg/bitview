use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicU64, Ordering},
};

/// A long step of a start over data that is already there, from the first block on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The index's columns whose rule was put right are filled again.
    Recount,
    /// Every address's data is worked out.
    Addresses,
}

/// How far a start's reading is: told by the indexer at each block of a walk over the whole chain, and by any start once
/// it has every block; and how far its long step is.
#[derive(Default)]
pub struct Progress {
    first: OnceLock<u32>,
    read: AtomicU64,
    step: Mutex<Option<(Step, f32)>>,
}

impl Progress {
    /// A walk over the whole chain begins with block `first`: past 0, where an earlier run stopped.
    pub fn begin(&self, first: u32) {
        let _ = self.first.set(first);
    }

    /// The first block of this run's walk over the whole chain; `None` in a start without one.
    pub fn first(&self) -> Option<u32> {
        self.first.get().copied()
    }

    /// The block read, of the last to read.
    pub fn set(&self, height: u32, end: u32) {
        self.read.store(u64::from(end) << 32 | u64::from(height), Ordering::Relaxed);
    }

    /// The share of `step` done, 0 to 1.
    pub fn set_step(&self, step: Step, share: f32) {
        *self.step.lock().unwrap() = Some((step, share));
    }

    pub fn end_step(&self) {
        *self.step.lock().unwrap() = None;
    }

    /// The long step under way and the share of it done; `None` while there is none.
    pub fn step(&self) -> Option<(Step, f32)> {
        *self.step.lock().unwrap()
    }

    /// Nothing goes on for now.
    pub fn clear(&self) {
        self.read.store(0, Ordering::Relaxed);
        self.end_step();
    }

    /// The last block read and the last to read; `None` while neither is told.
    pub fn get(&self) -> Option<(u32, u32)> {
        let both = self.read.load(Ordering::Relaxed);
        (both != 0).then_some((both as u32, (both >> 32) as u32))
    }
}
