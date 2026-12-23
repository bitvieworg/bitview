use std::collections::BTreeMap;

use bitview_primitives::Height;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// JSON response of `GET /api/series/{series}/{index}/table`: rows that can be read alone.
#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(extend("required" = ["columns", "rows", "unit", "unfinished"]))]
pub struct SeriesTable {
    /// The name of each cell of a row: what names the row (`date`, `time`, `height`, `epoch`, or the index's own name),
    /// its `time` beside a height or an epoch, then each series as it was asked, but for `date`, `timestamp` or the
    /// row's own number, which are there already.
    #[schemars(example = example_columns())]
    pub columns: Vec<String>,
    /// One row per period, epoch, block or entity, oldest first, its cells in the order of `columns`. `null` is no
    /// value.
    pub rows: Vec<Vec<Value>>,
    /// What each column holds, by its name: how long a row is; what the values measure, over which blocks, and how a
    /// period's blocks make one.
    pub unit: BTreeMap<String, String>,
    /// The last row, when its period isn't over: its values can still change, and a total is not to be compared with a
    /// whole period's. `null` when no row is a period still running.
    pub unfinished: Option<UnfinishedRow>,
    /// How far off exchanges' prices the columns made with Bitview's own price can be, and where they have no price yet.
    /// Absent when neither applies.
    #[serde(default)]
    pub note: Option<String>,
}

/// A table's row whose period isn't over.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct UnfinishedRow {
    /// Its first cell.
    pub row: Value,
    /// The time of the last block counted in it, UTC.
    #[schemars(example = &"2026-12-23T12:36:25Z")]
    pub until: String,
    /// The height of that block.
    pub height: Height,
}

fn example_columns() -> [&'static str; 2] {
    ["date", "price"]
}
