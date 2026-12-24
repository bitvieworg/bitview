use std::any::Any;

use bitview_traversable::{MetadataFragment, Retired, SeriesAlias};

use crate::{PluginData, PluginId, PluginStorage};

/// The compatibility contract shared by Bitview's built-in and external plugins.
pub trait Plugin: PluginData + Any + Send + Sync {
    fn storage(&self) -> PluginStorage;

    fn id(&self) -> PluginId {
        self.storage().id()
    }

    /// Where the Catalog shows its series, unless a field on their path says otherwise: a sheet and,
    /// if it has one, a group. One without is shown under its own name, apart from the sheets.
    fn place(&self) -> Vec<MetadataFragment> {
        Vec::new()
    }

    /// The released ids and places its series answer to now (see [`SeriesAlias`]).
    fn aliases(&self) -> Vec<SeriesAlias> {
        Vec::new()
    }

    /// The released ids and periods that no longer answer, with what does (see [`Retired`]).
    fn retired(&self) -> Vec<Retired> {
        Vec::new()
    }
}
