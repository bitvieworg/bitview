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

    /// What people call its series or ask of them, in words their fields don't say: a series' whole
    /// id, `*` standing for anything in it (`"age_*_supply_share"`), and a sentence that ends its
    /// description and that the search reads. What it isn't goes after a blank line (`"\n\n"`): the
    /// search finds the series by it, and never takes it for the answer. An id no series of the plugin has is a mistake in it
    /// (mistyped, or renamed since): debug builds stop there.
    fn also(&self) -> &'static [(&'static str, &'static str)] {
        &[]
    }

    /// The released ids and places its series answer to now (see [`SeriesAlias`]).
    fn aliases(&self) -> Vec<SeriesAlias> {
        Vec::new()
    }

    /// The series that no longer answer over a longer period, with what does (see [`Retired`]).
    fn retired(&self) -> Vec<Retired> {
        Vec::new()
    }
}
