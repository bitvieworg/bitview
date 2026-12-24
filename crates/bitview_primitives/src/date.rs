use std::{borrow::Cow, fmt, str::FromStr};

use bitview_error::{Error, Result as ErrorResult};
use crate::Timestamp;
use jiff::{Timestamp as JiffTimestamp, civil::Date as JiffDate};
#[cfg(feature = "schemars")]
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error as DeError, Visitor},
};

#[cfg(feature = "storage")]
use vecdb::{Formattable, Pco};

/// Date in YYYYMMDD format stored as u32
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "storage", derive(Pco))]
pub struct Date(u32);

#[cfg(feature = "schemars")]
impl JsonSchema for Date {
    fn schema_name() -> Cow<'static, str> {
        "Date".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "Calendar date in YYYY-MM-DD format.",
            "type": "string",
            "format": "date",
            "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
            "examples": ["2009-01-03", "2024-04-20"]
        })
    }
}

impl Date {
    const INDEX_ZERO: Self = Self(20090101);

    pub fn new(year: u16, month: u8, day: u8) -> Self {
        Self(year as u32 * 1_00_00 + month as u32 * 1_00 + day as u32)
    }

    pub fn year(&self) -> u16 {
        (self.0 / 1_00_00) as u16
    }

    pub fn month(&self) -> u8 {
        ((self.0 % 1_00_00) / 1_00) as u8
    }

    pub fn day(&self) -> u8 {
        (self.0 % 1_00) as u8
    }

    /// `YYYY-MM-DD`, zero-padded.
    fn to_ascii(self) -> DateAscii {
        let year = self.year();
        debug_assert!(year <= 9999, "year {year} has more than four digits");
        let digit = |value: u16| b'0' + (value % 10) as u8;
        let (month, day) = (self.month() as u16, self.day() as u16);
        DateAscii([
            digit(year / 1000),
            digit(year / 100),
            digit(year / 10),
            digit(year),
            b'-',
            digit(month / 10),
            digit(month),
            b'-',
            digit(day / 10),
            digit(day),
        ])
    }

    /// The start of the UTC day, in 64 bits: a date can lie before 1970 or past a [`Timestamp`]'s
    /// 2106.
    pub(crate) fn unix_seconds(self) -> i64 {
        JiffDate::from(self).duration_since(JiffDate::constant(1970, 1, 1)).as_secs()
    }

    /// The UTC calendar date `days` after 1970-01-01, by integer civil-from-days arithmetic
    /// (H. Hinnant): hot loops convert billions of timestamps, and a time-zone conversion costs far
    /// more.
    #[inline]
    pub(crate) fn from_unix_days(days: i64) -> Self {
        let days = days + 719_468;
        let era = days.div_euclid(146_097);
        let day_of_era = days - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Self::new(year as u16, month as u8, day as u8)
    }

    /// Validate dates constructed directly or decoded from persisted values.
    pub fn try_into_jiff(self) -> ErrorResult<JiffDate> {
        let year = i16::try_from(self.0 / 10_000).map_err(|_| Error::UnindexableDate)?;
        JiffDate::new(year, self.month() as i8, self.day() as i8)
            .map_err(|_| Error::UnindexableDate)
    }
}

/// A date's `YYYY-MM-DD` bytes: ASCII digits and dashes only.
struct DateAscii([u8; 10]);

impl DateAscii {
    #[inline]
    fn as_str(&self) -> &str {
        // SAFETY: built only by `Date::to_ascii`, from ASCII digits and dashes.
        unsafe { std::str::from_utf8_unchecked(&self.0) }
    }
}

impl Default for Date {
    fn default() -> Self {
        Self::INDEX_ZERO
    }
}

impl From<JiffDate> for Date {
    #[inline]
    fn from(value: JiffDate) -> Self {
        Self::new(value.year() as u16, value.month() as u8, value.day() as u8)
    }
}

impl From<Date> for JiffDate {
    #[inline]
    fn from(value: Date) -> Self {
        Self::new(value.year() as i16, value.month() as i8, value.day() as i8).unwrap()
    }
}

impl From<Date> for JiffTimestamp {
    #[inline]
    fn from(value: Date) -> Self {
        Self::from(Timestamp::from(value))
    }
}

impl From<Timestamp> for Date {
    #[inline]
    fn from(value: Timestamp) -> Self {
        Self::from_unix_days(i64::from(*value) / 86_400)
    }
}

impl Serialize for Date {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.to_ascii().as_str())
    }
}

impl<'de> Deserialize<'de> for Date {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DateVisitor;

        impl Visitor<'_> for DateVisitor {
            type Value = Date;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a date string in YYYY-MM-DD format")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: DeError,
            {
                v.parse().map_err(E::custom)
            }
        }

        deserializer.deserialize_str(DateVisitor)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.to_ascii().as_str())
    }
}

impl FromStr for Date {
    type Err = &'static str;

    /// Parse a date from YYYY-MM-DD format.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();
        if bytes.len() != 10
            || bytes[4] != b'-'
            || bytes[7] != b'-'
            || bytes
                .iter()
                .enumerate()
                .any(|(i, byte)| i != 4 && i != 7 && !byte.is_ascii_digit())
        {
            return Err("expected YYYY-MM-DD format");
        }
        let year: u16 = s[0..4].parse().map_err(|_| "invalid year")?;
        let month: u8 = s[5..7].parse().map_err(|_| "invalid month")?;
        let day: u8 = s[8..10].parse().map_err(|_| "invalid day")?;
        JiffDate::new(year as i16, month as i8, day as i8)
            .map(Self::from)
            .map_err(|_| "invalid calendar date")
    }
}

#[cfg(feature = "storage")]
impl Formattable for Date {
    #[inline]
    fn write_to(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_ascii().0);
    }

    fn fmt_json(&self, buf: &mut Vec<u8>) {
        buf.push(b'"');
        self.write_to(buf);
        buf.push(b'"');
    }
}

impl From<Date> for Timestamp {
    #[inline]
    fn from(value: Date) -> Self {
        Self::new(value.unix_seconds() as u32)
    }
}
