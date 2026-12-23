use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SeriesCount {
    /// Number of series: each current id once, earlier ids (aliases) left out
    #[schemars(example = 3141)]
    pub distinct: usize,
    /// Total number of series-index combinations across all timeframes
    #[schemars(example = 21000)]
    pub total: usize,
    /// Number of lazy (computed on-the-fly) series-index combinations
    #[schemars(example = 5000)]
    pub lazy: usize,
    /// Number of series-index combinations with a table of their own on disk; the others are computed when read
    #[schemars(example = 16000)]
    pub stored: usize,
}
