use std::fmt;

use bitview_primitives::{Date, Height, SeriesName};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de::Error};
use serde_json::{Number, from_str};

use crate::{ErrorCode, SeriesList, UnfinishedRow};

/// The series, and what to look back from: a day, a figure of one's own, or neither for the latest day.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LastTimeQuery {
    pub series: SeriesList,
    /// The day whose value is looked for in the days before it, UTC. Without it, the latest day: today so far for a value
    /// read at a block or over a window to it, yesterday for a day's total, high, low or median, which need the whole day.
    #[serde(default)]
    pub at: Option<Date>,
    /// A figure to look for instead of a day's own, in the series' unit: `100000`. Not with `at`.
    #[serde(default, deserialize_with = "one_spelling")]
    #[schemars(with = "Option<f64>")]
    pub value: Option<Number>,
}

/// A number in the one way JSON writes it shortest.
fn one_spelling<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Number>, D::Error> {
    let text = String::deserialize(deserializer)?;
    let number = from_str::<Number>(&text).map_err(|_| D::Error::custom("expected a number, such as `100000`"))?;
    let shortest = number.to_string();
    let shortest = shortest.strip_suffix(".0").unwrap_or(&shortest);
    if text != shortest {
        return Err(D::Error::custom(format!("write this number as `{shortest}`")));
    }
    Ok(Some(number))
}

/// Which of a day's values are compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DayValue {
    /// The one at its first block.
    FirstBlock,
    /// The one at its last block.
    LastBlock,
    /// The highest of its blocks.
    High,
    /// The lowest of its blocks.
    Low,
    /// The sum of its blocks.
    Total,
    /// One worked out over the whole day, such as a median.
    WholeDay,
    /// Its high for `last_as_high`, its low for `last_as_low`.
    HighAndLow,
}

/// A day and its value.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LikeDay {
    pub date: Date,
    pub value: Number,
}

/// What the days before were like: of their values in order, the one a tenth of the way up, the middle one and the one a
/// tenth from the top. Eight days in ten were between `p10` and `p90`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DaysBefore {
    pub p10: Number,
    pub median: Number,
    pub p90: Number,
}

/// The last time a series was as high and as low as on a day, or as a given figure.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct SeriesLastTime {
    pub series: SeriesName,
    /// The day looked back from.
    pub at: Date,
    /// The last block that day's value holds data of.
    pub height: Height,
    /// That day's value, or the figure asked for.
    pub value: Number,
    pub compares: DayValue,
    /// The last day before `at` as high as `value` or higher; `at` itself counts for a figure asked for. `null` is never,
    /// since `since`.
    pub last_as_high: Option<LikeDay>,
    /// The last day before `at` as low as `value` or lower, in the same way.
    pub last_as_low: Option<LikeDay>,
    /// The first day with a value other than 0: how far back the search goes.
    pub since: Date,
    /// How many days have a value from `since` to `at`, `at` itself among them.
    pub days: usize,
    /// How many of those days were higher than `value`: with 9, it is the 10th highest.
    pub days_higher: usize,
    /// How many of those days were lower than `value`: with 9, it is the 10th lowest.
    pub days_lower: usize,
    /// The day `at` again when it isn't over: its next block can change its value. `null` when only a reorganization can.
    pub unfinished: Option<UnfinishedRow>,
    /// The 90 days before `at`; `null` when fewer than 45 of them have a value.
    pub last_90_days: Option<DaysBefore>,
    /// The answer in words, then what the series measures and, for one made with Bitview's own price, how far off that
    /// can be. It names the last day as high or as low when that is further back than `last_90_days`; else it says how the
    /// value stands among those.
    pub text: String,
}

/// One series' answer among several, in the order asked: the last time, or why there is none.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum LastTimeItem {
    LastTime(Box<SeriesLastTime>),
    Error(SeriesItemError),
}

/// A series that couldn't be answered while others were.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SeriesItemError {
    /// The name asked for.
    pub series: SeriesName,
    pub error: ItemError,
}

impl fmt::Display for SeriesItemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.series, self.error.message)
    }
}

impl std::error::Error for SeriesItemError {}

/// The code and message a request for this series alone would have failed with.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ItemError {
    pub code: ErrorCode,
    pub message: String,
}
