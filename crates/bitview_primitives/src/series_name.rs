use std::fmt::{Display, Formatter, Result};

use derive_more::{Deref, From};
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A series' id, such as `price_close`; `GET /api/series/search` finds them.
#[derive(Debug, Clone, Deref, From, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(transparent)]
#[cfg_attr(
    feature = "schemars",
    schemars(
        with = "String",
        extend("pattern" = "^[a-z0-9_]+$"),
        example = &"price_close",
        example = &"market_cap",
        example = &"realized_price"
    )
)]
pub struct SeriesName(String);

impl From<&str> for SeriesName {
    #[inline]
    fn from(series: &str) -> Self {
        Self(series.to_owned())
    }
}

impl Display for SeriesName {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}
