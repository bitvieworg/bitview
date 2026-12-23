//! One value of a series, said in words.

use std::{
    borrow::Cow,
    fmt::{self, Display, Formatter},
    sync::Arc,
};

use bitview_api::RangeIndex;
use bitview_oracle::{MEASURED_TO, WorstError, worst_error};
use bitview_primitives::{Accumulation, Calendar, Date, Height, Index, SeriesName, Timestamp};
use bitview_vecs::first_price_height;
use jiff::Timestamp as JiffTimestamp;
use serde_json::{Number, Value};
use vecdb::{ReadableVec, i64_to_usize};

use super::SeriesRead;
use crate::{Error, Query, Result, check_bound};

/// One value of a series, with all it takes to repeat it rightly. `Display` says it: the value and its unit, the day
/// and block it holds for, what it means and, when it rests on the price, how far off that can be.
pub struct Figure {
    /// The id of the series, its current one.
    pub series: String,
    /// The value, as the API writes it.
    pub value: String,
    /// The last block it holds data of.
    pub height: Height,
    /// What it is: the first paragraph of the series' description.
    pub meaning: Option<Arc<str>>,
    parsed: Value,
    value_type: Cow<'static, str>,
    unit: Option<Arc<str>>,
    index: Index,
    row: usize,
    /// The time of the block at `height`; `None` without the mappings plugin.
    time: Option<Timestamp>,
    /// Counted over a period or a block, rather than read at it.
    is_flow: bool,
    /// The row is the last: the next block can still be in its period.
    is_open: bool,
    is_priced: bool,
}

impl Query {
    /// The value of `series` in the row of `index` that `at` names.
    pub fn figure(&self, series: &SeriesName, index: Index, at: RangeIndex) -> Result<Figure> {
        let entry = self.get_entry(series, index)?;
        let resolved = self.resolve_series_info(series).ok_or_else(|| self.missing_series_error(series))?;
        let is_priced = resolved.is_priced();
        let info = resolved.into_info();

        let read = SeriesRead::new(self, vec![entry])?;
        let total = read.rows()?;
        let row = i64_to_usize(self.range_index_to_i64(at, index, &read)?.0, total);
        check_bound(read.pin(), row, total)?;
        if row >= total {
            return Err(Error::NoData);
        }
        let mut value = Vec::new();
        read.columns().next().expect("one series was selected").write_json_value_at(row, &mut value)?;
        if value.is_empty() {
            return Err(Error::NoData);
        }
        let height = self.as_of(&read, index, row, row + 1, total).ok_or(Error::NoData)?;
        let time = self.plugins().series_mappings.and_then(|mappings| mappings.timestamp.monotonic.collect_one(height));
        Ok(Figure {
            series: self.canonical_series(series).unwrap_or(series).to_owned(),
            parsed: serde_json::from_slice(&value)?,
            value: String::from_utf8(value).map_err(|_| Error::Internal("a series value isn't UTF-8"))?,
            height,
            meaning: info.description.map(|text| text.split("\n\n").next().unwrap_or_default().into()),
            value_type: info.value_type,
            unit: info.unit,
            index,
            row,
            time,
            is_flow: info.accumulation == Accumulation::Flow,
            is_open: row + 1 == total,
            is_priced,
        })
    }
}

impl Display for Figure {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let height = usize::from(self.height);
        // Before the first price, the API answers what rests on it with 0 or null.
        let first_price = first_price_height().filter(|first| {
            self.is_priced && height < *first && self.parsed.as_f64().is_none_or(|value| value == 0.0)
        });
        let written =
            (first_price.is_none() && !self.parsed.is_null()).then(|| worded(&self.parsed, &self.value_type));
        f.write_str(&self.series)?;
        match &written {
            Some((value, _)) => write!(f, " was {value}")?,
            None => f.write_str(if first_price.is_some() { " had no value yet" } else { " had no value" })?,
        }
        if written.is_some() && self.is_flow && self.is_open && self.index.is_period() {
            f.write_str(" so far")?;
        }
        self.write_when(f)?;
        f.write_str(".")?;
        if let Some(meaning) = &self.meaning {
            write!(f, " {meaning}")?;
        }
        if let Some((_, false)) = written
            && let Some(unit) = &self.unit
        {
            write!(f, " Unit: {unit}")?;
        }
        if let Some(first) = first_price {
            write!(f, " Bitview's price starts at block {}, in August 2010.", grouped(first))?;
        } else if written.is_some()
            && self.is_priced
            && let Some(time) = self.time
            && let Some(WorstError { year, percent }) = worst_error(height, Date::from(time).year())
        {
            f.write_str(" Rests on Bitview's price, estimated from the chain: ")?;
            write!(f, "up to {percent}% off exchanges' prices in {year}")?;
            if height > MEASURED_TO {
                write!(f, ", measured up to block {}", grouped(MEASURED_TO))?;
            }
            f.write_str(".")?;
        }
        Ok(())
    }
}

impl Figure {
    /// ` on 22 December 2026 (block 981,244)`: the row's day or period, and the block its value holds for, with its
    /// day unless the row names it.
    fn write_when(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let block = grouped(self.height);
        if self.index == Index::Height {
            return match self.time.map(|time| day(time.into())) {
                Some(day) if self.is_flow => write!(f, " in block {block} ({day})"),
                Some(day) => write!(f, " on {day} (block {block})"),
                None => write!(f, " at block {block}"),
            };
        }
        let from = self.index.index_to_timestamp(self.row).map(JiffTimestamp::from);
        match (self.index.calendar(), from) {
            (Some(Calendar::Seconds(seconds)), Some(from)) => {
                let length = match seconds / 60 {
                    60 => "hour".to_owned(),
                    minutes @ ..60 => format!("{minutes} minutes"),
                    minutes => format!("{} hours", minutes / 60),
                };
                write!(f, " in the {length} from {} UTC on {}", from.strftime("%H:%M"), day(from))?;
            }
            (Some(Calendar::Days { size: 1, .. }), Some(from)) => write!(f, " on {}", day(from))?,
            (Some(Calendar::Days { size, .. }), Some(from)) => write!(f, " in the {size} days from {}", day(from))?,
            (Some(Calendar::Months { size: 1, .. }), Some(from)) => write!(f, " in {}", from.strftime("%B %Y"))?,
            (Some(Calendar::Months { size: 12, .. }), Some(from)) => write!(f, " in {}", from.strftime("%Y"))?,
            // The first decade starts in 2009: its year's last digit is dropped.
            (Some(Calendar::Months { size: 120, .. }), Some(from)) => {
                write!(f, " in the {:.3}0s", from.strftime("%Y").to_string())?;
            }
            (Some(Calendar::Months { size, .. }), Some(from)) => {
                write!(f, " in the {size} months from {}", from.strftime("%B %Y"))?;
            }
            // A difficulty or halving epoch, or else a transaction, an output, an address.
            _ => {
                let at = if self.index.is_period() { "in" } else { "at" };
                write!(f, " {at} {} {}", self.index.name().replace('_', " "), grouped(self.row))?;
            }
        }
        write!(f, " (as of block {block}")?;
        // (A day without a block holds an earlier one's.)
        let names_day = matches!(self.index.calendar(), Some(Calendar::Seconds(_) | Calendar::Days { size: 1, .. }));
        let named = from.filter(|_| names_day).map(day);
        if let Some(block_day) = self.time.map(|time| day(time.into())).filter(|day| named.as_ref() != Some(day)) {
            write!(f, ", on {block_day}")?;
        }
        f.write_str(")")
    }
}

/// `22 December 2026`.
fn day(time: JiffTimestamp) -> String {
    time.strftime("%-d %B %Y").to_string()
}

/// A value of `value_type` as a sentence writes it, and whether that says what the number measures: the unit's own words
/// are for one left as the API writes it.
fn worded(value: &Value, value_type: &str) -> (String, bool) {
    let written = match (value_type, value) {
        ("Date", Value::String(date)) => {
            date.parse::<Date>().map_or_else(|_| date.clone(), |date| day(Timestamp::from(date).into()))
        }
        ("Timestamp", Value::Number(seconds)) => seconds
            .as_u64()
            .and_then(|seconds| u32::try_from(seconds).ok())
            .map(|seconds| JiffTimestamp::from(Timestamp::new(seconds)))
            .map_or_else(|| seconds.to_string(), |time| format!("{}, {} UTC", day(time), time.strftime("%H:%M"))),
        ("Hashrate", Value::Number(rate)) => hashrate(rate.as_f64().unwrap_or_default()),
        ("OHLCDollars", Value::Array(prices)) => {
            let [open, high, low, close] = prices.as_slice() else {
                return (value.to_string(), false);
            };
            let price = |price| worded(price, "Dollars").0;
            format!(
                "{} at the open, {} at the highest, {} at the lowest and {} at the close",
                price(open),
                price(high),
                price(low),
                price(close)
            )
        }
        (_, Value::Number(number)) => match affixes(value_type) {
            Some((before, after)) => quantity(number, before, after),
            None if number.is_f64() => return (quantity(number, "", ""), false),
            // An index or a code: every digit counts.
            None => return (signed(number, |digits| grouped(digits)), false),
        },
        _ => {
            let text = value.to_string();
            if is_plain(&text) { text } else { "a text from the chain (not repeated here)".to_owned() }
        }
    };
    (written, true)
}

/// Whether a sentence of ours may repeat `value`: a number, a word (a slug, a date, a hash) or JSON made of them.
/// Anything else is text somebody put on the chain (a coinbase's), which would read as our words: it stays in the
/// answer's own field.
pub fn is_plain(value: &str) -> bool {
    value.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"{}[]\":,._+-".contains(&byte))
}

/// What a value type's number is written between. `None` for one that needs its unit's own words: an index, a mood,
/// a type of somebody else's plugin.
fn affixes(value_type: &str) -> Option<(&'static str, &'static str)> {
    Some(match value_type {
        "Count" | "Count32" | "CountFract" | "CountSigned" | "NullableCount" | "ExpectedCount" | "Difficulty"
        | "Float" | "Multiple" | "Ratio" | "Score" => ("", ""),
        "Dollars" => ("$", ""),
        "Percent" => ("", "%"),
        "Bitcoin" => ("", " BTC"),
        "Sats" => ("", " sats"),
        "FeeRate" => ("", " sat/vB"),
        "Bytes" | "BytesFract" => ("", " bytes"),
        "VSize" => ("", " vbytes"),
        "Weight" | "WeightFract" => ("", " weight units"),
        "Seconds" | "SecondsFract" => ("", " seconds"),
        "Days" => ("", " days"),
        "PerSecond" => ("", " per second"),
        "PerDay" => ("", " per day"),
        "CoinDays" => ("", " coin days"),
        "CoinBlocks" => ("", " coinblocks"),
        "Work" => ("", " hashes"),
        "HashPrice" => ("$", " per PH/s per day"),
        "HashValue" => ("", " sats per PH/s per day"),
        "Height" => ("block ", ""),
        _ => return None,
    })
}

/// `937.4 EH/s`.
fn hashrate(rate: f64) -> String {
    const UNITS: [&str; 7] = ["H/s", "kH/s", "MH/s", "GH/s", "TH/s", "PH/s", "EH/s"];
    let step = (rate.max(1.0).log10() / 3.0).min(6.0) as usize;
    format!("{} {}", rounded(rate / 1000_f64.powi(step as i32)), UNITS[step])
}

/// `-$45.2 billion`: a number a reader can hold, between what goes before and after it. Four digits, or all of a
/// whole part under a billion; cents for dollars.
fn quantity(number: &Number, before: &str, after: &str) -> String {
    signed(number, |size| {
        let size = size.parse::<f64>().unwrap_or_default();
        let written = match size {
            1e15.. => {
                let scientific = format!("{size:.3e}");
                let (digits, power) = scientific.split_once('e').unwrap_or((scientific.as_str(), "0"));
                format!("{digits} × 10^{power}")
            }
            1e12.. => format!("{} trillion", rounded(size / 1e12)),
            1e9.. => format!("{} billion", rounded(size / 1e9)),
            0.01..1e3 if before == "$" => format!("{size:.2}"),
            _ => rounded(size),
        };
        format!("{before}{written}{after}")
    })
}

/// `number` with its sign, zero without one, ahead of what `write` makes of the rest.
fn signed(number: &Number, write: impl FnOnce(&str) -> String) -> String {
    let sign = if number.as_f64().is_some_and(|number| number < 0.0) { "-" } else { "" };
    format!("{sign}{}", write(number.to_string().trim_start_matches('-')))
}

/// Four digits, or all of a longer whole part: `0.9712`, `41.83`, `161,003,121`.
fn rounded(size: f64) -> String {
    let decimals = if size > 0.0 { (3.0 - size.log10().floor()).clamp(0.0, 12.0) as usize } else { 0 };
    let written = format!("{size:.decimals$}");
    grouped(if decimals > 0 { written.trim_end_matches('0').trim_end_matches('.') } else { &written })
}

/// A number's text with its thousands apart: `981,244`.
pub fn grouped(number: impl ToString) -> String {
    let mut text = number.to_string();
    let mut at = text.find('.').unwrap_or(text.len());
    while at > 3 {
        at -= 3;
        text.insert(at, ',');
    }
    text
}
