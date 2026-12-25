//! How many answers the server gave and how many failed: totals in memory, gone at a restart.

use std::sync::atomic::{
    AtomicU64,
    Ordering::{Acquire, Relaxed, Release},
};

use bitview_api::Served;

#[derive(Default)]
pub struct Answers {
    given: AtomicU64,
    failed: AtomicU64,
}

impl Answers {
    pub fn count(&self, has_failed: bool) {
        self.given.fetch_add(1, Relaxed);
        if has_failed {
            self.failed.fetch_add(1, Release); // (after its count above, for `served`)
        }
    }

    pub fn served(&self) -> Served {
        // Read first: no answer has failed that isn't counted.
        let failed = self.failed.load(Acquire);
        Served { answers: self.given.load(Relaxed), failed }
    }
}
