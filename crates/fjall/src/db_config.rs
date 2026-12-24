use std::{
    path::{self as StdPath, Path, PathBuf},
    sync::Arc,
};

use lsm_tree::{Cache, DescriptorTable};

/// Shared database configuration.
pub struct Config {
    /// Database root.
    pub path: PathBuf,
    /// Shared LSM block cache.
    pub cache: Arc<Cache>,
    /// Shared table descriptor cache.
    pub descriptor_table: Arc<DescriptorTable>,
}

impl Config {
    /// Creates Bitview's default database configuration.
    pub fn new(path: &Path) -> Self {
        Self {
            path: StdPath::absolute(path).expect("database path should be absolute"),
            cache: Arc::new(Cache::with_capacity_bytes(32 * 1_024 * 1_024)),
            descriptor_table: Arc::new(DescriptorTable::new(Self::default_open_file_limit())),
        }
    }

    const fn default_open_file_limit() -> usize {
        if cfg!(target_os = "macos") { 150 } else { 900 }
    }
}
