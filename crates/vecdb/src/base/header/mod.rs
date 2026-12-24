use std::sync::Arc;

use bitview_exit::Exit;
use inner::HeaderInner;
use parking_lot::RwLock;
use rawdb::Region;

use super::Format;
use crate::{Result, Stamp, Version};

pub mod inner;

const HEADER_VERSION: Version = Version::new(3);
pub const HEADER_OFFSET: usize = size_of::<HeaderInner>();
// The serialized header writes `value_size` at bytes 22..24.
const _: () = assert!(HEADER_OFFSET >= 24);

#[derive(Debug, Clone)]
pub struct Header {
    inner: Arc<RwLock<HeaderInner>>,
    modified: bool,
}

impl Header {
    pub(crate) fn create_and_write(
        region: &Region,
        vec_version: Version,
        format: Format,
        value_size: u16,
    ) -> Result<Self> {
        HeaderInner::create_and_write(region, vec_version, format, value_size).map(Self::from_inner)
    }

    pub(crate) fn import_and_verify(
        region: &Region,
        vec_version: Version,
        format: Format,
        value_size: u16,
    ) -> Result<Self> {
        HeaderInner::import_and_verify(region, vec_version, format, value_size)
            .map(Self::from_inner)
    }

    /// Reads a region's leading bytes as a current-version vector header, without checking
    /// the vector's version, format or value size. For inspection tools: on a region that
    /// doesn't hold a vector the fields are meaningless.
    pub fn read_unverified(region: &Region) -> Result<Self> {
        HeaderInner::read(region).map(Self::from_inner)
    }

    fn from_inner(inner: HeaderInner) -> Self {
        Self {
            inner: Arc::new(RwLock::new(inner)),
            modified: false,
        }
    }

    pub(crate) fn update_stamp(&mut self, stamp: Stamp) {
        let mut inner = self.inner.write();
        if inner.stamp != stamp {
            self.modified = true;
            inner.stamp = stamp;
        }
    }

    pub(crate) fn update_computed_version(&mut self, computed_version: Version) {
        let mut inner = self.inner.write();
        if inner.computed_version != computed_version {
            self.modified = true;
            inner.computed_version = computed_version;
        }
    }

    #[inline(always)]
    pub(crate) fn modified(&self) -> bool {
        self.modified
    }

    #[inline(always)]
    pub fn vec_version(&self) -> Version {
        self.inner.read().vec_version
    }

    #[inline(always)]
    pub fn computed_version(&self) -> Version {
        self.inner.read().computed_version
    }

    #[inline(always)]
    pub fn header_version(&self) -> Version {
        self.inner.read().header_version
    }

    #[inline(always)]
    pub fn format(&self) -> Format {
        self.inner.read().format
    }

    /// `size_of` the stored value.
    #[inline(always)]
    pub fn value_size(&self) -> u16 {
        self.inner.read().value_size
    }

    /// Computed sources carry their provenance; raw sources carry their schema.
    #[inline(always)]
    pub(crate) fn source_version(&self) -> Version {
        let inner = self.inner.read();
        if inner.computed_version == Version::ZERO {
            inner.vec_version
        } else {
            inner.computed_version
        }
    }

    #[inline(always)]
    pub(crate) fn stamp(&self) -> Stamp {
        self.inner.read().stamp
    }

    pub(crate) fn write(&mut self, region: &Region) -> Result<()> {
        debug_assert!(Exit::is_locked(), "vecdb write outside the exit lock");
        self.inner.read().write(region)?;
        self.modified = false;
        Ok(())
    }
}
