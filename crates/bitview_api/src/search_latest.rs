use bitview_primitives::{Height, Index, SeriesName};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::UnfinishedRow;

/// JSON response of `GET /api/series/search/latest`: the series found, best match first, each with its value at one block.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct SearchLatest<T = Value> {
    /// The last block every value counts.
    pub height: Height,
    /// That block's time, UTC, as its miner wrote it.
    #[schemars(example = &"2026-12-23T12:36:25Z")]
    pub time: String,
    /// The words searched for, where one that no series says was read as another: a typing error, or a word cut short.
    /// `null` when they are those asked.
    #[schemars(example = &"realized price")]
    pub searched_for: Option<String>,
    pub series: Vec<LatestValue<T>>,
}

/// Whether a series is what was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Match {
    /// Its name, its id or one sentence about it says every word of the question.
    Full,
    /// None does, or the question has a date or a "not", which a latest value can't answer: it is among the closest there are, and may not be what was meant.
    Closest,
}

/// A series and its newest value.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct LatestValue<T = Value> {
    pub id: SeriesName,
    /// `full` when its name, its id or one sentence about it says every word of the question; `closest` when none does, or the
    /// question has a date or a "not": it may not be what was meant.
    #[serde(rename = "match")]
    pub matched: Match,
    /// How much of the question the series says, 0 to 1, a rare word counting for more than a common one.
    #[schemars(example = &0.62)]
    pub met: f32,
    /// What the series is, the first paragraph of its description; `null` when it has none.
    pub summary: Option<String>,
    /// As `GET /api/series/{series}/{index}/latest` writes it; `null` where the series has no value at that block.
    pub value: T,
    /// What the value measures; `null` when undocumented.
    pub unit: Option<String>,
    /// The kind of row the value is read at: a block (`height`) where the series has one, else a day (`day1`), else the
    /// first index it is served at.
    pub index: Index,
    /// Which row: a block's height, a period's first day, or its number; `null` when that index has no row yet.
    pub row: Value,
    /// The row again when its period isn't over: its value can still change. `null` when only a reorganization can change it.
    pub unfinished: Option<UnfinishedRow>,
}
