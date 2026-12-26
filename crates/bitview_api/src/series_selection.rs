use bitview_primitives::Index;
use schemars::JsonSchema;
use serde::Deserialize;

use bitview_primitives::SeriesName;

use crate::{DataRangeFormat, SeriesList};

with_range_format! {
    #[derive(Clone, Debug, Deserialize, JsonSchema)]
    #[serde(deny_unknown_fields)]
    pub struct SeriesSelection {
        pub series: SeriesList,

        pub index: Index,
    }
}

impl From<(Index, SeriesName, DataRangeFormat)> for SeriesSelection {
    #[inline]
    fn from((index, series, range): (Index, SeriesName, DataRangeFormat)) -> Self {
        Self::from((index, SeriesList::from(series), range))
    }
}

impl From<(Index, SeriesList, DataRangeFormat)> for SeriesSelection {
    #[inline]
    fn from((index, series, range): (Index, SeriesList, DataRangeFormat)) -> Self {
        Self {
            index,
            series,
            start: range.start,
            end: range.end,
            limit: range.limit,
            format: range.format,
        }
    }
}

/// The longest formula `ComputeSelection` takes, in bytes.
pub const MAX_FORMULA_BYTES: usize = 1000;

with_range! {
    #[derive(Clone, Debug, Deserialize, JsonSchema)]
    #[serde(deny_unknown_fields)]
    pub struct ComputeSelection {
        /// The formula, over series ids: numbers, `+ - * / ^`, comparisons, `and`, `or` and
        /// functions. The first example names no series, so it answers alone; the others need
        /// `index`.
        #[schemars(
            example = &"(5896.5 - 7037.9) / 7037.9 * 100",
            example = &"count(price_close < realized_price)",
            example = &"market_cap / realized_cap",
            example = &"argmax(sma(tx_count, 7))",
            extend("maxLength" = MAX_FORMULA_BYTES)
        )]
        pub formula: String,

        /// The index the formula's series are read at: needed when it names one.
        #[serde(default)]
        pub index: Option<Index>,
    }
}
