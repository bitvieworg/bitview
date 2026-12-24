use bitview_plugin_indexer::SafeLengths;
use bitview_primitives::BlockHashPrefix;
use bitview_primitives::Height;
use vecdb::{BoundedVec, ReadBounds};

use super::SeriesAnchor;
use crate::{Error, Query, Result, SeriesEntry, pin::ReadPin};

/// Selected series and their published read protection.
///
/// Column readers borrow this view, so they cannot outlive its read protection.
/// The underlying unbounded vectors and bounds are deliberately private.
pub struct SeriesRead {
    entries: Vec<SeriesEntry<'static>>,
    bounds: ReadBounds,
    is_mutable: bool,
    pin: SafeLengths,
}

impl SeriesRead {
    pub(super) fn new(query: &Query, entries: Vec<SeriesEntry<'static>>) -> Result<Self> {
        // Every plugin's rows below the published lengths stay put while the pin is held: updates
        // append past them, and only a rollback (which waits for the pin) rewrites them.
        Ok(Self::pinned(query.pin_safe_lengths()?, entries))
    }

    /// One series read alone, in the same publication as this read.
    #[cfg(feature = "full-api")]
    pub(super) fn alone(&self, query: &Query, entry: SeriesEntry<'static>) -> Self {
        Self::pinned(query.read_pin(self.pin.clone()), vec![entry])
    }

    fn pinned(pin: ReadPin, entries: Vec<SeriesEntry<'static>>) -> Self {
        let mut bounds = pin.bounds().clone();
        // A bulk selection only covers rows shared by every requested series.
        for entry in &entries {
            if !entry.available {
                bounds.set(entry.index.name(), 0);
            }
        }
        let is_mutable = entries.iter().any(|entry| entry.is_mutable);
        debug_assert!(
            entries.iter().all(|entry| bounds.bind(entry.vec).is_some()),
            "every series index has a published bound"
        );
        Self {
            entries,
            bounds,
            is_mutable,
            pin: pin.into_inner(),
        }
    }

    /// The rows every column holds. `StateUpdating` when a lowered publication ends a column
    /// below its index's bound: a rollback is rewriting the day it hides (the tip's open day),
    /// which is hidden, not missing, as in [`crate::check_bound`].
    pub(crate) fn rows(&self) -> Result<usize> {
        if self.pin.is_lowered() && self.columns().any(|vec| vec.visible_len() < vec.bound()) {
            return Err(Error::updating());
        }
        Ok(self.columns().map(|vec| vec.visible_len()).min().unwrap_or(0))
    }

    pub(super) fn pin(&self) -> &SafeLengths {
        &self.pin
    }

    pub(super) fn is_mutable(&self) -> bool {
        self.is_mutable
    }

    /// Tied to the published tip: changed by every block.
    pub(super) fn tip_anchor(&self) -> SeriesAnchor {
        SeriesAnchor::Tip(BlockHashPrefix::from(&self.pin.tip()))
    }

    /// The published tip's height; none before genesis.
    pub(super) fn tip_height(&self) -> Option<Height> {
        self.pin.lengths().last_height()
    }

    pub(crate) fn columns(&self) -> impl ExactSizeIterator<Item = BoundedVec<'_>> + '_ {
        self.entries.iter().map(|entry| self.column(entry))
    }

    /// A series at an index of those selected, itself one of them or not, in the same read.
    pub(super) fn column(&self, entry: &SeriesEntry<'static>) -> BoundedVec<'_> {
        self.bounds
            .bind(entry.vec)
            .expect("selected series bounds were checked at construction")
            .with_null_rows(entry.null_rows, entry.version())
    }
}
