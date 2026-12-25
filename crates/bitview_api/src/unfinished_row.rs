use bitview_primitives::Height;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A row whose period isn't over: its values can still change, and a total is not to be compared with a whole period's.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct UnfinishedRow {
    /// What names the row.
    #[schemars(example = &"2026-12-23")]
    pub row: Value,
    /// The time of the last block counted in it, UTC.
    #[schemars(example = &"2026-12-23T12:36:25Z")]
    pub until: String,
    /// The height of that block.
    pub height: Height,
}
