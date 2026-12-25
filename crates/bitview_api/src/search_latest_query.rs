use schemars::JsonSchema;
use serde::Deserialize;

use crate::PageSize;

/// [`crate::SearchQuery`] with a limit of its own: each result is a read.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchLatestQuery {
    /// Words to find in series names and descriptions (`realized price`, `mvrv`), in any order
    #[schemars(example = &"realized price")]
    pub q: String,
    /// Maximum number of results, 1 to 50 (default: 10)
    #[serde(
        default = "SearchLatestQuery::default_limit",
        deserialize_with = "PageSize::from_url"
    )]
    #[schemars(extend("examples" = [5, 10]))]
    pub limit: PageSize<50>,
}

impl SearchLatestQuery {
    fn default_limit() -> PageSize<50> {
        PageSize::new(10)
    }
}
