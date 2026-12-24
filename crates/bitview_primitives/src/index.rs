use std::fmt::{self, Debug};

use bitview_error::Error;
use crate::{Height, ONE_HOUR_IN_SEC, Timestamp, TxIndex};
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error as DeError, Visitor},
};

use crate::{
    Date, Day1, Day3, DifficultyEpoch, EmptyScriptOutputIndex, HalvingEpoch, Hour1, Hour4, Hour12,
    Minute10, Minute30, Month1, Month3, Month6, OpReturnOutputIndex, P2AAddressIndex,
    P2MSOutputIndex, P2PK33AddressIndex, P2PK65AddressIndex, P2PKHAddressIndex, P2SHAddressIndex,
    P2TRAddressIndex, P2WPKHAddressIndex, P2WSHAddressIndex, TxInIndex, TxOutIndex,
    UnknownScriptOutputIndex, Week1, Year1, Year10,
};

/// 2009-01-01 00:00:00 UTC — epoch for fixed-interval time indexes.
pub const INDEX_EPOCH: u32 = 1230768000;
pub const HOUR4_INTERVAL: u32 = 4 * ONE_HOUR_IN_SEC;

/// Which clock puts a block in a period, for a reader of the periods' values.
pub const PERIOD_CLOCK: &str = "By hour, day or longer, a block counts at the latest time that it or any block before it gives: miners' clocks differ, and after a block dated ahead, the next ones count at its time until theirs pass it.";

/// How a date-based [`Index`] buckets time: the index types convert by it, and so do the clients
/// (bindgen emits it). Bucket `i` starts `i * size - phase`
/// units after 2009-01-01 00:00 UTC, except that a month calendar's bucket 0 starts at January
/// 2009.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calendar {
    /// Buckets of this many seconds (sub-daily indexes).
    Seconds(u32),
    /// Buckets of whole UTC days.
    Days { size: u32, phase: u32 },
    /// Buckets of calendar months.
    Months { size: u32, phase: u32 },
}

/// Expands the resolution family in its canonical order, [`Index`]'s too: the date-based
/// periods (time buckets, which may be empty), then the block-count epochs (never empty). The
/// callback receives each field name, index type and container type parameter, then any tokens
/// passed after the callback.
#[macro_export]
macro_rules! with_resolution_fields {
    ($callback:ident $(, $($rest:tt)*)?) => {
        $callback! {
            periods {
                minute10: Minute10 => M10,
                minute30: Minute30 => M30,
                hour1: Hour1 => H1,
                hour4: Hour4 => H4,
                hour12: Hour12 => H12,
                day1: Day1 => D1,
                day3: Day3 => D3,
                week1: Week1 => W1,
                month1: Month1 => Mo1,
                month3: Month3 => Mo3,
                month6: Month6 => Mo6,
                year1: Year1 => Y1,
                year10: Year10 => Y10,
            }
            epochs {
                halving_epoch: HalvingEpoch => HE,
                difficulty_epoch: DifficultyEpoch => DE,
            }
            $($($rest)*)?
        }
    };
}

/// Declares [`Index`] from the resolution family followed by the `other` index types, each
/// variant named after its type, with every period's [`Calendar`].
macro_rules! indexes {
    (
        periods { $($period_field:ident: $period:ident => $period_param:ident,)* }
        epochs { $($epoch_field:ident: $epoch:ident => $epoch_param:ident,)* }
        calendars { $($calendar:ident => $kind:ident $value:tt,)* }
        other: [$($(#[$attr:meta])* $other:ident),+ $(,)?]
    ) => {
        /// Aggregation dimension for querying series. Includes time-based (date, week, month, year),
        /// block-based (height, tx_index), and address/output type indexes. Written by its name
        /// (`Index::name`) everywhere: JSON, the OpenAPI enum and `Display`.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Index {
            $($period,)*
            $($epoch,)*
            $($(#[$attr])* $other,)+
        }

        impl Index {
            const COUNT: usize = [$(Self::$period,)* $(Self::$epoch,)* $(Self::$other,)+].len();

            pub const fn all() -> [Self; Self::COUNT] {
                [$(Self::$period,)* $(Self::$epoch,)* $(Self::$other,)+]
            }

            pub fn name(&self) -> &'static str {
                match self {
                    $(Self::$period => $period::index_name(),)*
                    $(Self::$epoch => $epoch::index_name(),)*
                    $(Self::$other => $other::index_name(),)+
                }
            }

            pub const fn is_date_based(&self) -> bool {
                matches!(self, $(Self::$period)|*)
            }

            /// A time period or a block-count epoch: an index a block-based series is summarized at.
            pub const fn is_period(&self) -> bool {
                matches!(self, $(Self::$period)|* $(| Self::$epoch)*)
            }

            /// How this index buckets time; `None` unless date-based.
            pub const fn calendar(self) -> Option<Calendar> {
                match self {
                    $(Self::$calendar => Some(Calendar::$kind $value),)*
                    $(Self::$epoch => None,)*
                    $(Self::$other => None,)+
                }
            }

            /// Convert a date to an index value for day-precision or coarser indexes.
            /// Returns None for sub-daily indexes (use `timestamp_to_index` instead),
            /// non-date-based indexes, or dates before the index's first one (2009-01-01;
            /// day3's is 2008-12-31, week1's 2008-12-29).
            pub fn date_to_index(&self, date: Date) -> Option<usize> {
                self.whole_days()?;
                match self {
                    $(Self::$period => $period::try_from(date).ok().map(usize::from),)*
                    _ => None,
                }
            }

            /// Convert a timestamp to an index value for any date-based index.
            /// Returns None for non-date-based indexes or times before the index's first one.
            pub fn timestamp_to_index(&self, ts: Timestamp) -> Option<usize> {
                match self {
                    $(Self::$period => $period::try_from(ts).ok().map(usize::from),)*
                    _ => None,
                }
            }

            /// Convert an index value to a timestamp for time-based indexes.
            /// Returns None for non-time-based indexes.
            pub fn index_to_timestamp(&self, i: usize) -> Option<Timestamp> {
                match self {
                    $(Self::$period => Some($period::from(i).to_timestamp()),)*
                    _ => None,
                }
            }

            /// Convert an index value to a date for day-precision or coarser indexes.
            /// Returns None for sub-daily indexes (use `index_to_timestamp` instead)
            /// and non-date-based indexes.
            pub fn index_to_date(&self, i: usize) -> Option<Date> {
                self.whole_days()?;
                match self {
                    $(Self::$period => Some($period::from(i).into()),)*
                    _ => None,
                }
            }
        }
    };
}

with_resolution_fields!(indexes, calendars {
    Minute10 => Seconds(600),
    Minute30 => Seconds(1_800),
    Hour1 => Seconds(ONE_HOUR_IN_SEC),
    Hour4 => Seconds(HOUR4_INTERVAL),
    Hour12 => Seconds(12 * ONE_HOUR_IN_SEC),
    Day1 => Days { size: 1, phase: 0 },
    // The first bucket starts on 2008-12-31.
    Day3 => Days { size: 3, phase: 1 },
    // ISO weeks: 2009-W01 starts on 2008-12-29.
    Week1 => Days { size: 7, phase: 3 },
    Month1 => Months { size: 1, phase: 0 },
    Month3 => Months { size: 3, phase: 0 },
    Month6 => Months { size: 6, phase: 0 },
    Year1 => Months { size: 12, phase: 0 },
    // Calendar decades, 2009 alone in the first.
    Year10 => Months { size: 120, phase: 108 },
} other: [
    Height,
    TxIndex,
    TxInIndex,
    TxOutIndex,
    EmptyScriptOutputIndex,
    OpReturnOutputIndex,
    P2AAddressIndex,
    P2MSOutputIndex,
    P2PK33AddressIndex,
    P2PK65AddressIndex,
    P2PKHAddressIndex,
    P2SHAddressIndex,
    P2TRAddressIndex,
    P2WPKHAddressIndex,
    P2WSHAddressIndex,
    UnknownScriptOutputIndex,
]);

impl Index {
    /// The other names v0.11 and v0.12 listed for this index: a request may still use them (see
    /// [`Self::from_former`]), and an error names the fix elsewhere.
    const fn former_names(self) -> &'static [&'static str] {
        match self {
            Self::Minute10 => &["10mn"],
            Self::Minute30 => &["30mn"],
            Self::Hour1 => &["1h", "hour", "hourly"],
            Self::Hour4 => &["4h"],
            Self::Hour12 => &["12h"],
            Self::Day1 => &["1d", "d", "day", "date", "daily", "dateindex"],
            Self::Day3 => &["3d"],
            Self::Week1 => &["1w", "w", "week", "weekly", "weekindex"],
            Self::Month1 => &["1m", "1mo", "m", "month", "monthly", "monthindex"],
            Self::Month3 => &["3m", "3mo", "q", "quarter", "quarterly", "quarterindex"],
            Self::Month6 => &["6m", "6mo", "s", "semester", "semesterindex"],
            Self::Year1 => &["1y", "y", "year", "yearly", "yearindex"],
            Self::Year10 => &["10y", "decade", "decadeindex"],
            Self::HalvingEpoch => &["halving", "halvingepoch", "halv"],
            Self::DifficultyEpoch => &["epoch", "difficulty", "difficultyepoch", "diff"],
            Self::Height => &["h", "blk", "block"],
            Self::TxIndex => &["tx"],
            Self::TxInIndex => &["txi", "txin"],
            Self::TxOutIndex => &["txo", "txout"],
            Self::EmptyScriptOutputIndex => &["emptyout", "empty_output_index"],
            Self::OpReturnOutputIndex => &["op", "opreturn", "op_return", "op_return_index"],
            Self::P2AAddressIndex => &["aaddr", "p2aaddr", "p2a_addr_index"],
            Self::P2MSOutputIndex => &["msout", "p2msout"],
            Self::P2PK33AddressIndex => &["pk33addr", "p2pk33addr", "p2pk33_addr_index"],
            Self::P2PK65AddressIndex => &["pk65addr", "p2pk65addr", "p2pk65_addr_index"],
            Self::P2PKHAddressIndex => &["pkhaddr", "p2pkhaddr", "p2pkh_addr_index"],
            Self::P2SHAddressIndex => &["shaddr", "p2shaddr", "p2sh_addr_index"],
            Self::P2TRAddressIndex => &["traddr", "p2traddr", "p2tr_addr_index"],
            Self::P2WPKHAddressIndex => &["wpkhaddr", "p2wpkhaddr", "p2wpkh_addr_index"],
            Self::P2WSHAddressIndex => &["wshaddr", "p2wshaddr", "p2wsh_addr_index"],
            Self::UnknownScriptOutputIndex => &["unknownout", "unknown_output_index"],
        }
    }

    /// The index a request means by a former name; `None` for any other name. `m` and `1m` were
    /// `month1`, and read as a minute today: refused, with the fix.
    pub fn from_former(name: &str) -> Option<Self> {
        if matches!(name, "m" | "1m") {
            return None;
        }
        Self::all().into_iter().find(|index| index.former_names().contains(&name))
    }

    /// [`Deserialize`] for a request's index, which may have a former name.
    pub fn deserialize_requested<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(IndexVisitor { former: true })
    }

    fn whole_days(self) -> Option<Calendar> {
        self.calendar().filter(|calendar| !matches!(calendar, Calendar::Seconds(_)))
    }
}

impl TryFrom<&str> for Index {
    type Error = Error;
    /// The index named exactly `value`; otherwise an error naming the index meant, if any (a
    /// former spelling, or the name in another case), and every index.
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if let Some(index) = Self::all().into_iter().find(|index| index.name() == value) {
            return Ok(index);
        }
        let meant = Self::all().into_iter().find(|index| {
            std::iter::once(index.name())
                .chain(index.former_names().iter().copied())
                .any(|name| name.eq_ignore_ascii_case(value))
        });
        let meant = meant.map_or_else(String::new, |index| format!(", use `{index}`"));
        let names: Vec<&str> = Self::all().iter().map(Self::name).collect();
        Err(Error::Parse(format!(
            "unknown index `{value}`{meant}: the indexes are {}",
            names.join(", ")
        )))
    }
}

impl fmt::Display for Index {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl Serialize for Index {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}

#[cfg(feature = "schemars")]
impl JsonSchema for Index {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Index".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let names: Vec<&str> = Self::all().iter().map(Self::name).collect();
        schemars::json_schema!({
            "description": "Aggregation dimension for querying series. Includes time-based (date, week, month, year), block-based (height, tx_index), and address/output type indexes.",
            "type": "string",
            "enum": names,
            "examples": ["day1"],
        })
    }
}

impl<'de> Deserialize<'de> for Index {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(IndexVisitor { former: false })
    }
}

struct IndexVisitor {
    /// Whether a former name is read too.
    former: bool,
}

impl Visitor<'_> for IndexVisitor {
    type Value = Index;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an index name")
    }

    fn visit_str<E: DeError>(self, name: &str) -> Result<Index, E> {
        if self.former && let Some(index) = Index::from_former(name) {
            return Ok(index);
        }
        Index::try_from(name).map_err(E::custom)
    }
}
