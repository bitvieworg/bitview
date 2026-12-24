use bitview_primitives::{Date, Index};
use bitview_primitives::Timestamp;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::SeriesItemError;

/// One series' answer among several, in the order asked: its data, or why there is none.
#[derive(Debug, JsonSchema, Deserialize)]
#[serde(untagged)]
pub enum SeriesDataItem {
    Data(SeriesData),
    Error(SeriesItemError),
}

impl SeriesDataItem {
    /// The series' data, or the error in its place.
    pub fn into_data(self) -> Result<SeriesData, SeriesItemError> {
        match self {
            Self::Data(data) => Ok(data),
            Self::Error(error) => Err(error),
        }
    }
}

/// JSON response of `GET /api/series/{series}/{index}`, and of each series a bulk query can give.
#[derive(Debug, JsonSchema, Deserialize)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct SeriesData<T = Value> {
    pub version: u32,
    pub index: Index,
    /// Value type (e.g. "Ratio", "Sats", "Cents")
    #[serde(rename = "type", default)]
    pub value_type: String,
    /// Start index (inclusive) of the returned range
    pub start: usize,
    /// End index (exclusive) of the returned range
    pub end: usize,
    /// The series data. A value is `null` where it is missing (a period before the first block) or
    /// undefined (e.g. NaN, a ratio over zero); CSV leaves such a cell empty.
    /// By a period of time (`day1`, `week1`), a series' last value is the current period's and
    /// changes until the period is over.
    pub data: Vec<T>,
}

impl<T> SeriesData<T> {
    fn dates(&self) -> Option<impl Iterator<Item = Date> + '_> {
        // Check first index to verify date conversion works (sub-daily returns None)
        self.index.index_to_date(self.start)?;
        let index = self.index;
        Some((self.start..self.end).map(move |i| index.index_to_date(i).unwrap()))
    }

    fn timestamps(&self) -> Option<impl Iterator<Item = Timestamp> + '_> {
        if !self.index.is_date_based() {
            return None;
        }
        let index = self.index;
        Some((self.start..self.end).map(move |i| index.index_to_timestamp(i).unwrap()))
    }

    /// `None` for non-date-based and sub-daily indexes (use `iter_timestamps()` instead).
    pub fn iter_dates(&self) -> Option<impl Iterator<Item = (Date, &T)> + '_> {
        Some(self.dates()?.zip(self.data.iter()))
    }

    /// Works for all date-based indexes including sub-daily; `None` for the others.
    pub fn iter_timestamps(&self) -> Option<impl Iterator<Item = (Timestamp, &T)> + '_> {
        Some(self.timestamps()?.zip(self.data.iter()))
    }
}
