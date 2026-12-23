use std::any::Any;

use bitview_traversable::{Retired, SeriesAlias};

use crate::{PluginData, PluginId, PluginStorage};

/// The compatibility contract shared by Bitview's built-in and external plugins.
pub trait Plugin: PluginData + Any + Send + Sync {
    fn storage(&self) -> PluginStorage;

    fn id(&self) -> PluginId {
        self.storage().id()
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
