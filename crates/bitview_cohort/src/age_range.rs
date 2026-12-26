use std::ops::Range;

#[cfg(feature = "storage")]
use bitview_traversable::Traversable;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Age, CohortId, CohortName};

/// The line between short-term and long-term holders: 150 days.
const TERM_THRESHOLD_HOURS: usize = 24 * 150;

cohort_table! {
    #[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
    #[cfg_attr(feature = "storage", derive(Traversable))]
    pub struct AgeRange<T> as AgeRangeId;
    choice "Time since they moved", opens _1y_to_18m;
    /// Age boundaries in hours. Defines the cohort ranges:
    /// [0, 1h), [1h, 1d), [1d, 1w), [1w, 1m), ..., [15y, ∞)
    /// Years are 365 days, months 30.
    edges AGE_BOUNDARIES: usize;
    names AGE_RANGE_NAMES;

    /// Uses UTXOs less than 1 hour old.
    Under1H => pub under_1h("<1h", "Under 1 Hour Old", "Coins that moved within the last hour.") ..1,
    /// Uses UTXOs at least 1 hour and less than 1 day old.
    From1HTo1D => pub _1h_to_1d("1h-1d", "1 Hour to 1 Day Old", "Coins last moved 1 hour to 1 day ago.") ..24,
    /// Uses UTXOs at least 1 day and less than 7 days old.
    From1DTo1W => pub _1d_to_1w("1d-1w", "1 Day to 1 Week Old", "Coins last moved 1 day to 1 week ago.") ..24 * 7,
    /// Uses UTXOs at least 7 days and less than 30 days old.
    From1WTo1M => pub _1w_to_1m("1w-1m", "1 Week to 1 Month Old", "Coins last moved 1 week to 1 month ago.") ..24 * 30,
    /// Uses UTXOs at least 30 days and less than 60 days old.
    From1MTo2M => pub _1m_to_2m("1m-2m", "1 to 2 Months Old", "Coins last moved 1 to 2 months ago.") ..24 * 60,
    /// Uses UTXOs at least 60 days and less than 90 days old.
    From2MTo3M => pub _2m_to_3m("2m-3m", "2 to 3 Months Old", "Coins last moved 2 to 3 months ago.") ..24 * 90,
    /// Uses UTXOs at least 90 days and less than 120 days old.
    From3MTo4M => pub _3m_to_4m("3m-4m", "3 to 4 Months Old", "Coins last moved 3 to 4 months ago.") ..24 * 120,
    /// Uses UTXOs at least 120 days and less than 150 days old.
    From4MTo5M => pub _4m_to_5m("4m-5m", "4 to 5 Months Old", "Coins last moved 4 to 5 months ago.") ..TERM_THRESHOLD_HOURS,
    /// Uses UTXOs at least 150 days and less than 180 days old.
    From5MTo6M => pub _5m_to_6m("5m-6m", "5 to 6 Months Old", "Coins last moved 5 to 6 months ago.") ..24 * 180,
    /// Uses UTXOs at least 180 days and less than 270 days old.
    From6MTo9M => pub _6m_to_9m("6m-9m", "6 to 9 Months Old", "Coins last moved 6 to 9 months ago.") ..24 * 270,
    /// Uses UTXOs at least 270 days and less than 365 days old.
    From9MTo1Y => pub _9m_to_1y("9m-1y", "9 Months to 1 Year Old", "Coins last moved 9 months to 1 year ago.") ..24 * 365,
    /// Uses UTXOs at least 365 days and less than 545 days old.
    From1YTo18M => pub _1y_to_18m("1y-18m", "1 Year to 18 Months Old", "Coins last moved 1 year to 18 months ago.") ..24 * 545,
    /// Uses UTXOs at least 545 days and less than 730 days old.
    From18MTo2Y => pub _18m_to_2y("18m-2y", "18 Months to 2 Years Old", "Coins last moved 18 months to 2 years ago.") ..24 * 2 * 365,
    /// Uses UTXOs at least 2 years and less than 3 years old, using 365-day
    /// years.
    From2YTo3Y => pub _2y_to_3y("2y-3y", "2 to 3 Years Old", "Coins last moved 2 to 3 years ago.") ..24 * 3 * 365,
    /// Uses UTXOs at least 3 years and less than 4 years old, using 365-day
    /// years.
    From3YTo4Y => pub _3y_to_4y("3y-4y", "3 to 4 Years Old", "Coins last moved 3 to 4 years ago.") ..24 * 4 * 365,
    /// Uses UTXOs at least 4 years and less than 5 years old, using 365-day
    /// years.
    From4YTo5Y => pub _4y_to_5y("4y-5y", "4 to 5 Years Old", "Coins last moved 4 to 5 years ago.") ..24 * 5 * 365,
    /// Uses UTXOs at least 5 years and less than 6 years old, using 365-day
    /// years.
    From5YTo6Y => pub _5y_to_6y("5y-6y", "5 to 6 Years Old", "Coins last moved 5 to 6 years ago.") ..24 * 6 * 365,
    /// Uses UTXOs at least 6 years and less than 7 years old, using 365-day
    /// years.
    From6YTo7Y => pub _6y_to_7y("6y-7y", "6 to 7 Years Old", "Coins last moved 6 to 7 years ago.") ..24 * 7 * 365,
    /// Uses UTXOs at least 7 years and less than 8 years old, using 365-day
    /// years.
    From7YTo8Y => pub _7y_to_8y("7y-8y", "7 to 8 Years Old", "Coins last moved 7 to 8 years ago.") ..24 * 8 * 365,
    /// Uses UTXOs at least 8 years and less than 10 years old, using 365-day
    /// years.
    From8YTo10Y => pub _8y_to_10y("8y-10y", "8 to 10 Years Old", "Coins last moved 8 to 10 years ago.") ..24 * 10 * 365,
    /// Uses UTXOs at least 10 years and less than 12 years old, using 365-day
    /// years.
    From10YTo12Y => pub _10y_to_12y("10y-12y", "10 to 12 Years Old", "Coins last moved 10 to 12 years ago.") ..24 * 12 * 365,
    /// Uses UTXOs at least 12 years and less than 15 years old, using 365-day
    /// years.
    From12YTo15Y => pub _12y_to_15y("12y-15y", "12 to 15 Years Old", "Coins last moved 12 to 15 years ago.") ..24 * 15 * 365,
    /// Uses UTXOs at least 15 years old, using 365-day years.
    Over15Y => pub over_15y("15y+", "15+ Years Old", "Coins unmoved for 15 years or more."),
}

pub const AGE_RANGE_COUNT: usize = AgeRangeId::ALL.len();
pub const AGE_RANGE_IDS: [AgeRangeId; AGE_RANGE_COUNT] = *AgeRangeId::ALL.first_chunk().unwrap();
const STH_AGE_RANGE_COUNT: usize = AgeRangeId::From5MTo6M.index();
// The named row is the first long-term one only while the band before it ends at the threshold.
const _: () = assert!(AGE_BOUNDARIES[STH_AGE_RANGE_COUNT - 1] == TERM_THRESHOLD_HOURS);

pub(crate) const STH_AGE_RANGE_IDS: &[AgeRangeId] = AgeRangeId::ALL.split_at(STH_AGE_RANGE_COUNT).0;
pub(crate) const LTH_AGE_RANGE_IDS: &[AgeRangeId] = AgeRangeId::ALL.split_at(STH_AGE_RANGE_COUNT).1;

impl AgeRangeId {
    pub const fn cohort(self) -> CohortId {
        CohortId::Age(self)
    }

    /// The band's cohort name, its series' prefix (`age_2y_to_3y`).
    pub fn full_name(self) -> String {
        format!("age_{}", self.name().id)
    }

    pub fn from_full_name(name: &str) -> Option<Self> {
        let name = name.strip_prefix("age_")?;
        Self::ALL.iter().copied().find(|id| id.name().id == name)
    }

    /// The age the range starts at, as its id spells it: `12y` of `12y_to_15y`, `15y` of
    /// `over_15y`, `0` of the youngest.
    pub fn start_name(self) -> &'static str {
        let id = self.name().id;
        id.strip_prefix("over_").or_else(|| id.split_once("_to_").map(|(start, _)| start)).unwrap_or("0")
    }

    #[inline]
    pub fn bounds(self) -> &'static Range<usize> {
        &AGE_RANGE_BOUNDS[self.index()]
    }

    #[inline]
    pub fn name(self) -> &'static CohortName {
        self.select(&AGE_RANGE_NAMES)
    }
}

impl From<Age> for AgeRangeId {
    // A binary search over the edges: 1.75 against 5.2 ns per lookup for a `match` over the ranges (rustc -O, ages
    // half under a day, the rest spread to 16 years).
    #[inline]
    fn from(age: Age) -> Self {
        let hours = age.hours();
        Self::ALL[AGE_BOUNDARIES.partition_point(|&edge| edge <= hours)]
    }
}

/// Each range's bounds from [`AGE_BOUNDARIES`] (end = usize::MAX means unbounded). Building them checks at compile
/// time that the edges ascend, which the classifier's binary search needs.
const AGE_RANGE_BOUNDS: [Range<usize>; AGE_RANGE_COUNT] = {
    let mut bounds = [const { 0..0 }; AGE_RANGE_COUNT];
    let mut i = 0;
    while i < AGE_RANGE_COUNT {
        let start = if i == 0 { 0 } else { AGE_BOUNDARIES[i - 1] };
        let end = if i < AGE_BOUNDARIES.len() {
            AGE_BOUNDARIES[i]
        } else {
            usize::MAX
        };
        assert!(start < end);
        bounds[i] = start..end;
        i += 1;
    }
    bounds
};

impl<T> AgeRange<T> {
    /// The value of the band `age` falls in.
    #[inline]
    pub fn get_mut(&mut self, age: Age) -> &mut T {
        AgeRangeId::from(age).select_mut(self)
    }
}
