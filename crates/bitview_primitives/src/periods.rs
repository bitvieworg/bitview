use bitview_error::{Error, Result};
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
#[cfg(feature = "storage")]
use vecdb::Pco;

use crate::{Calendar, Date, INDEX_EPOCH, Index, ONE_DAY_IN_SEC, Timestamp};

const EPOCH: i64 = INDEX_EPOCH as i64;
const DAY: i64 = ONE_DAY_IN_SEC as i64;

/// In Unix seconds of 64 bits: a [`Date`] reaches past both ends of a [`Timestamp`] (1970, 2106).
impl Calendar {
    /// When bucket `i` starts.
    fn start(self, i: usize) -> i64 {
        let i = i as i64;
        match self {
            Self::Seconds(size) => EPOCH + i * i64::from(size),
            Self::Days { size, phase } => EPOCH + (i * i64::from(size) - i64::from(phase)) * DAY,
            Self::Months { size, phase } => {
                let months = (i * i64::from(size) - i64::from(phase)).max(0);
                Date::new((2009 + months / 12) as u16, (months % 12 + 1) as u8, 1).unix_seconds()
            }
        }
    }

    /// The bucket holding `seconds`, `None` before the first.
    #[inline]
    fn bucket(self, seconds: i64) -> Option<usize> {
        let (since, size) = match self {
            Self::Seconds(size) => (seconds - EPOCH, size),
            Self::Days { size, phase } => {
                ((seconds - EPOCH).div_euclid(DAY) + i64::from(phase), size)
            }
            Self::Months { size, phase } => {
                let date = Date::from_unix_days(seconds.div_euclid(DAY));
                let years = date.year().checked_sub(2009)?;
                (i64::from(years) * 12 + i64::from(date.month()) - 1 + i64::from(phase), size)
            }
        };
        usize::try_from(since.div_euclid(i64::from(size))).ok()
    }
}

/// The calendar periods' indexes, each with its `Index` name, bucketing time by its [`Calendar`].
macro_rules! periods {
    ($($(#[$meta:meta])* $name:ident($inner:ident) = $index_name:literal,)+) => {$(
        $(#[$meta])*
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        #[derive(Serialize, Deserialize)]
        #[cfg_attr(feature = "schemars", derive(JsonSchema))]
        #[cfg_attr(feature = "storage", derive(Pco))]
        pub struct $name($inner);

        $crate::impl_integer_index!($name, $inner);
        $crate::impl_index!(pub(crate) $name, $index_name);

        impl $name {
            const CALENDAR: Calendar = Index::$name.calendar().unwrap();

            #[inline]
            pub fn to_timestamp(&self) -> Timestamp {
                Timestamp::new(Self::CALENDAR.start(usize::from(*self)) as u32)
            }

            #[inline]
            fn from_unix_seconds(seconds: i64) -> Result<Self> {
                let bucket = Self::CALENDAR.bucket(seconds).ok_or(Error::UnindexableDate)?;
                $inner::try_from(bucket).map(Self).map_err(|_| Error::UnindexableDate)
            }
        }

        impl TryFrom<Timestamp> for $name {
            type Error = Error;
            #[inline]
            fn try_from(value: Timestamp) -> Result<Self> {
                Self::from_unix_seconds(i64::from(*value))
            }
        }

        impl TryFrom<Date> for $name {
            type Error = Error;
            fn try_from(value: Date) -> Result<Self> {
                value.try_into_jiff()?;
                Self::from_unix_seconds(value.unix_seconds())
            }
        }

        impl From<$name> for Date {
            #[inline]
            fn from(value: $name) -> Self {
                Self::from_unix_days($name::CALENDAR.start(usize::from(value)).div_euclid(DAY))
            }
        }
    )+};
}

periods! {
    /// Index of a 10-minute period.
    Minute10(u32) = "minute10",
    /// Index of a 30-minute period.
    Minute30(u32) = "minute30",
    /// Index of an hour.
    Hour1(u32) = "hour1",
    /// Index of a 4-hour period.
    Hour4(u32) = "hour4",
    /// Index of a 12-hour period.
    Hour12(u32) = "hour12",
    /// Index of a day.
    Day1(u16) = "day1",
    /// Index of a 3-day period.
    Day3(u16) = "day3",
    /// Index of a week.
    Week1(u16) = "week1",
    /// Index of a month.
    Month1(u16) = "month1",
    /// Index of a quarter (3 months).
    Month3(u8) = "month3",
    /// Index of a half-year (6 months).
    Month6(u8) = "month6",
    /// Index of a year.
    Year1(u8) = "year1",
    /// Index of a decade.
    Year10(u8) = "year10",
}

/// The day (UTC) of the chain's genesis block, where a market age in days starts.
pub fn genesis_day() -> Day1 {
    Day1::try_from(crate::chain().genesis_time())
        .expect("every chain's genesis block is dated 2009 or later")
}
