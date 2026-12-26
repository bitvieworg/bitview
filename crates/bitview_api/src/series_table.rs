use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::UnfinishedRow;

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
    /// Or, with no rows, that the range starts after the latest block. Absent when none applies.
    #[serde(default)]
    pub note: Option<String>,
}

fn example_columns() -> [&'static str; 2] {
    ["date", "price"]
}
