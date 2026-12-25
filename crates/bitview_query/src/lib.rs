#![doc = include_str!("../README.md")]
#![allow(clippy::type_complexity)]

#[cfg(feature = "full-api")]
mod api;
mod r#async;
mod disk;
mod error;
mod output;
mod pin;
mod plugins;
#[cfg(feature = "full-api")]
mod publication_cache;
mod query;
mod representation_id;
mod series;

#[cfg(feature = "full-api")]
pub use api::*;
pub use r#async::*;
#[cfg(feature = "full-api")]
pub(crate) use error::{OptionData, read_range, read_sorted};
pub use error::{Error, Result, SeriesNotFound};
pub use output::*;
pub(crate) use pin::check_bound;
#[cfg(feature = "full-api")]
pub(crate) use pin::{ReadPin, block_span, end_span};
#[cfg(feature = "full-api")]
pub use pin::TipPin;
pub use plugins::QueryPluginSet;
#[cfg(feature = "full-api")]
pub use publication_cache::PublicationCache;
pub use query::Query;
pub use representation_id::RepresentationId;
#[cfg(feature = "full-api")]
pub use series::{Figure, grouped, is_plain};
pub use series::{
    FormerSeries, Formula, ResolvedQuery, ResolvedSeriesInfo, SeriesAnchor, SeriesEntry, SeriesRead, SeriesRegistry,
    SharedSeries, WeightLimit, row_key, row_key_name, row_key_weight,
};
pub use vecdb::ReadMode;
