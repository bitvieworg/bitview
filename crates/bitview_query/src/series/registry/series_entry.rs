use bitview_primitives::{Index, Version};
use vecdb::AnyExportableVec;

/// A queryable vector and its index.
#[derive(Clone, Copy)]
pub struct SeriesEntry<'a> {
    pub(crate) vec: &'a dyn AnyExportableVec,
    pub(crate) index: Index,
    pub(crate) available: bool,
    /// How many of its first rows are null, whatever the vector holds there.
    pub(crate) null_rows: usize,
    /// Whether existing values may change, preventing an immutable cache prefix.
    pub(crate) is_mutable: bool,
}

impl SeriesEntry<'_> {
    /// Changes when the way the values served are made does: nulls in place of the vector's own
    /// rows are part of it.
    pub(crate) fn version(&self) -> Version {
        let version = self.vec.version();
        if self.null_rows > 0 { version + Version::ONE } else { version }
    }
}

pub enum SeriesEntryLookup<'a> {
    Found(SeriesEntry<'a>),
    Unsupported(Vec<Index>),
    Missing,
}
