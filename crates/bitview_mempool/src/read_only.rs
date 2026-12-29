use std::{sync::Arc, time::Instant};

use arc_swap::{ArcSwap, ArcSwapOption};

use crate::ReadOnlyState;

/// Cheap reader handle. Each load acquires one complete publication.
#[derive(Clone)]
pub struct ReadOnlyMempool {
    pub(crate) audits: Arc<ArcSwapOption<crate::audit::AuditReader>>,
    /// When the pool was last observed, apart from its publication: unchanged successful cycles
    /// refresh it, failed cycles do not, and an explicit Core reload revokes it.
    pub(crate) observed: Arc<ArcSwapOption<Instant>>,
    pub(crate) current: Arc<ArcSwap<ReadOnlyState>>,
    /// Told of the publications by a thread of its own ([`Self::keep_queue`]).
    pub(crate) queue: Arc<ArcSwapOption<crate::queue::Queue>>,
    pub(crate) queue_behind: Arc<ArcSwapOption<crate::queue::Queue>>,
}

impl ReadOnlyMempool {
    pub fn audits(&self) -> Option<Arc<crate::audit::AuditReader>> {
        self.audits.load_full()
    }

    /// Keep this version for the whole query, including deferred body work.
    pub fn load(&self) -> Arc<ReadOnlyState> {
        self.current.load_full()
    }
}
