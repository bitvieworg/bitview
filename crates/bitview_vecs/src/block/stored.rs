use bitview_traversable::{AtLastBlock, Traversable};
use bitview_error::Result;
use bitview_primitives::Version;
use derive_more::{Deref, DerefMut};
use schemars::JsonSchema;
use vecdb::{Database, PcoVecValue, Rw, StorageMode};

use crate::{CachedSeries, IndexSources, Resolutions, import_cached, import_windowed};

/// A stored value per block and its period views, `W` saying how blocks make a period.
#[derive(Deref, DerefMut, Traversable)]
#[traversable(merge)]
pub struct PerBlock<T, W, M: StorageMode = Rw>
where
    T: PcoVecValue + PartialOrd + JsonSchema,
    W: AtLastBlock,
{
    #[traversable(period = W)]
    pub height: CachedSeries<T, M>,
    #[deref]
    #[deref_mut]
    #[traversable(flatten, period = W)]
    pub resolutions: Box<Resolutions<T, W>>,
}

impl<T, W> PerBlock<T, W>
where
    T: PcoVecValue + PartialOrd + JsonSchema + 'static,
    W: AtLastBlock,
{
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        indexes: &IndexSources,
    ) -> Result<Self> {
        let height = import_cached(db, name, version, indexes)?;
        Ok(Self::from_height(height, name, version, indexes))
    }

    /// [`Self::import`] for a series trailing windows are made from ([`import_windowed`]).
    pub(crate) fn import_windowed(
        db: &Database,
        name: &str,
        version: Version,
        indexes: &IndexSources,
    ) -> Result<Self> {
        let height = import_windowed(db, name, version, indexes)?;
        Ok(Self::from_height(height, name, version, indexes))
    }

    fn from_height(
        height: CachedSeries<T>,
        name: &str,
        version: Version,
        indexes: &IndexSources,
    ) -> Self {
        let resolutions = Resolutions::from_source(name, &height, version, indexes);
        Self {
            height,
            resolutions: Box::new(resolutions),
        }
    }
}
