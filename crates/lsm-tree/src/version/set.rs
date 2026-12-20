use std::{
    path::Path,
    sync::{Arc, Mutex, PoisonError},
};

use arc_swap::{ArcSwap, Guard};

use crate::{Result, version::Version};

/// Atomically published latest table version.
pub struct Set {
    latest: ArcSwap<Version>,
    publish_lock: Mutex<()>,
}

impl Set {
    /// Creates a set containing `version`.
    #[must_use]
    pub fn new(version: Version) -> Self {
        Self {
            latest: ArcSwap::from_pointee(version),
            publish_lock: Mutex::default(),
        }
    }

    /// Loads the currently published version.
    #[must_use]
    pub fn load(&self) -> Arc<Version> {
        self.latest.load_full()
    }

    /// Borrows the currently published version for a short operation.
    #[must_use]
    pub fn guard(&self) -> Guard<Arc<Version>> {
        self.latest.load()
    }

    /// Persists and atomically publishes a version transition.
    pub fn publish(
        &self,
        tree_path: &Path,
        transition: impl FnOnce(&Version) -> Result<Version>,
    ) -> Result<()> {
        self.try_publish(tree_path, |current| transition(current).map(Some))?;
        Ok(())
    }

    /// Persists and atomically publishes a version transition when `transition` returns `Some`.
    /// Returns whether a new version was published.
    pub fn try_publish(
        &self,
        tree_path: &Path,
        transition: impl FnOnce(&Version) -> Result<Option<Version>>,
    ) -> Result<bool> {
        let _publish = self
            .publish_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let current = self.latest.load_full();
        let Some(next) = transition(&current)? else {
            return Ok(false);
        };

        next.persist(tree_path)?;
        self.latest.store(Arc::new(next));

        Ok(true)
    }
}
