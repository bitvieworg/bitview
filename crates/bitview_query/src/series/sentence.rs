//! One value of a series, said in words.

use std::{
    borrow::Cow,
    fmt::{self, Display, Formatter, Write},
    sync::Arc,
};

use bitview_api::RangeIndex;
use bitview_oracle::{MEASURED_TO, START_HEIGHT_SLOW, year_errors};
use bitview_primitives::{Calendar, Date, Height, Index, SeriesName, Timestamp};
use bitview_traversable::{Blocks, Statistic, Window};
use bitview_vecs::first_price_height;
use jiff::Timestamp as JiffTimestamp;
use serde_json::{Number, Value};
use vecdb::{ReadableVec, i64_to_usize};

use super::{SeriesRead, table::hours_or_minutes};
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
    pub(super) meaning: Option<Arc<str>>,
    parsed: Value,
    value_type: Cow<'static, str>,
    unit: Option<Arc<str>>,
    index: Index,
    row: usize,
    /// The time of the block at `height`; `None` without the mappings plugin.
    time: Option<Timestamp>,
    /// What it is taken over, up to `height`; `None` when `blocks` alone says it.
    window: Option<Window>,
    /// Which figure of its window's blocks it is.
    statistic: Option<Statistic>,
    /// Which of its row's blocks it is of.
    blocks: Blocks,
    /// The row is the last: the next block can still be in its period.
    is_open: bool,
    is_priced: bool,
    /// The price itself, which rests on no older one: the time of the earliest block its value can be of.
    price_since: Option<Timestamp>,
    /// The row ends before the price it rests on starts, or before its window is priced.
    is_early: bool,
}

impl Query {
    /// `price, mvrv: made with Bitview's own price, …`: how far off those of `series` that rest on the price can be, from
    /// row `start` of `index` to block `height`, and where there is no price yet; `None` when none does, or on
    /// exchanges' own prices alone.
    pub(super) fn price_note(
        &self,
        series: &[SeriesName],
        index: Index,
        start: usize,
        height: Height,
    ) -> Option<String> {
        let priced = series
            .iter()
            .filter_map(|name| Some((name.as_str(), self.series(name)?)))
            .filter(|(_, series)| series.is_priced())
            .collect::<Vec<_>>();
        if priced.is_empty() {
            return None;
        }
        let mappings = self.plugins().series_mappings?;
        let time_of = |height| mappings.timestamp.monotonic.collect_one(height);
        let from = if index == Index::Height { Some(Height::from(start)) } else { mappings.first_height_at(index, start) };
        let since = from.filter(|_| priced.iter().all(|(_, series)| series.is_price)).and_then(time_of);
        let accuracy = price_accuracy(since, height, time_of(height)?).map(|accuracy| format!("made with {accuracy}"));
        let said = accuracy.into_iter().chain(from.and_then(no_price_words)).collect::<Vec<_>>();
        let names = priced.into_iter().map(|(name, _)| name).collect::<Vec<_>>();
        (!said.is_empty()).then(|| format!("{}: {}", names.join(", "), said.join(" ")))
    }

    /// The value of `series` in the row of `index` that `at` names.
    pub fn figure(&self, series: &SeriesName, index: Index, at: RangeIndex) -> Result<Figure> {
        let read = SeriesRead::new(self, vec![self.get_entry(series, index)?])?;
        let total = read.rows()?;
        let row = i64_to_usize(self.range_index_to_i64(at, index, read.pin())?.0, total);
        check_bound(read.pin(), row, total)?;
        self.figure_in(&read, series, index, row)
    }

    /// The value of `series` in `row` of `index`, in a read of it alone.
    pub(super) fn figure_in(&self, read: &SeriesRead, series: &SeriesName, index: Index, row: usize) -> Result<Figure> {
        let total = read.rows()?;
        let null_rows = self.get_entry(series, index)?.null_rows;
        let resolved = self.series(series).ok_or_else(|| self.missing_series_error(series))?;
        let (is_priced, blocks) = (resolved.is_priced(), resolved.blocks());
        let (window, statistic) = (resolved.window(), resolved.statistic);
        let info = resolved.info();

        if row >= total {
            return Err(Error::NoData);
        }
        let mut value = Vec::new();
        read.columns().next().expect("one series was selected").write_json_value_at(row, &mut value)?;
        if value.is_empty() {
            return Err(Error::NoData);
        }
        let height = self.as_of(read, index, row, row + 1, total).ok_or(Error::NoData)?;
        let time_of = |height| self.plugins().series_mappings?.timestamp.monotonic.collect_one(height);
        let time = time_of(height);
        // Whether the row, from the last block before it, is at least that long.
        let spans = |days: u16| {
            let before = match row.checked_sub(1) {
                Some(row) => self.last_height_through(index, row, height)?,
                None => Height::ZERO,
            };
            Some(time?.days_since(time_of(before)?) >= f64::from(days))
        };
        // What is of all of a period's blocks is the window's only while the period is shorter.
        let window = window.filter(|window| match window {
            Window::Days(days) if blocks == Blocks::All && !is_within_a_day(index) => spans(*days) != Some(true),
            _ => true,
        });
        // A period's high can be of any of its blocks, its close of the last alone.
        let price_since = if !resolved.is_price {
            None
        } else if index == Index::Height || blocks == Blocks::Last {
            time
        } else {
            self.plugins().series_mappings.and_then(|mappings| mappings.first_height_at(index, row)).and_then(time_of)
        };
        Ok(Figure {
            series: self.canonical_series(series).unwrap_or(series).to_owned(),
            parsed: serde_json::from_slice(&value)?,
            value: String::from_utf8(value).map_err(|_| Error::Internal("a series value isn't UTF-8"))?,
            height,
            meaning: info.description.map(|text| text.split("\n\n").next().unwrap_or_default().into()),
            value_type: info.value_type,
            unit: resolved.measure.clone(),
            index,
            row,
            time,
            window,
            statistic,
            blocks,
            is_open: row + 1 == total,
            is_priced,
            price_since,
            is_early: row < null_rows,
        })
    }
}

impl Display for Figure {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.series)?;
        if self.parsed.is_null() {
            f.write_str(if self.first_price().is_some() { " had no value yet" } else { " had no value" })?;
        } else {
            f.write_str(" was ")?;
            self.write_value(f)?;
        }
        self.write_when(f)?;
        f.write_str(".")?;
        self.write_notes(f)
    }
}

/// `There is no price before block 74,641…`, for rows from block `from` on that start before it.
pub(crate) fn no_price_words(from: Height) -> Option<String> {
    let first = first_price_height().filter(|&first| usize::from(from) < first)?;
    Some(format!("There is no price before block {}, in August 2010.", grouped(first)))
}

/// `Bitview's own price, worked out from the chain. In 2026 half the blocks were within…`: how near exchanges' the prices
/// are that a figure of block `height`, at `time`, rests on: those since `since`, or any before it, as what holders paid
/// does. `None` where they are exchanges' own.
pub(crate) fn price_accuracy(since: Option<Timestamp>, height: Height, time: Timestamp) -> Option<String> {
    let height = usize::from(height);
    if height < START_HEIGHT_SLOW {
        return None;
    }
    let year = |time| Date::from(time).year();
    let years = || year_errors(since.map_or(0, year), year(time));
    let last = years().next_back()?;
    let worst = years().max_by(|a, b| a.worst.total_cmp(&b.worst))?;
    let mut text = format!(
        "Bitview's own price, worked out from the chain. In {} half the blocks were within {}% of exchanges' prices, and \
         the worst was {}% off.",
        last.year, last.median, last.worst
    );
    if worst != last {
        text.push_str(&format!(" Older prices were further off, at worst {}%, in {}.", worst.worst, worst.year));
    }
    if height > MEASURED_TO {
        text.push_str(&format!(" (Checked up to block {}.)", grouped(MEASURED_TO)));
    }
    Some(text)
}

impl Figure {
    /// The first priced block, where the row ends before it. (On a chain without a price, it never starts.)
    fn first_price(&self) -> Option<usize> {
        first_price_height().filter(|_| self.is_early)
    }

    /// `1,204 sats for the median block`: the value, and which figure of its blocks it is.
    pub(super) fn write_value(&self, f: &mut impl Write) -> fmt::Result {
        f.write_str(&worded(&self.parsed, &self.value_type).0)?;
        if let Some(statistic) = self.statistic {
            match statistic {
                Statistic::Lowest => f.write_str(" per block at its lowest"),
                Statistic::Highest => f.write_str(" per block at its highest"),
                Statistic::Median => f.write_str(" for the median block"),
                Statistic::Percentile(percent) => write!(f, " for the block at the {percent}th percentile"),
                Statistic::Average => f.write_str(" per block on average"),
                // (Its meaning says so.)
                Statistic::Change | Statistic::Said(_) => Ok(()),
            }?;
        }
        if self.window.is_none() && self.index.is_period() {
            f.write_str(match self.blocks {
                Blocks::Highest => " at its highest",
                Blocks::Lowest => " at its lowest",
                Blocks::First | Blocks::Last | Blocks::All => "",
            })?;
            if self.is_open && self.is_of_all_blocks() {
                f.write_str(" so far")?;
            }
        }
        Ok(())
    }

    /// What it means and, when it rests on the price, how far off that can be: sentences, each after a space.
    pub(super) fn write_notes(&self, f: &mut impl Write) -> fmt::Result {
        if let Some(meaning) = &self.meaning {
            write!(f, " {meaning}")?;
        }
        if !self.parsed.is_null()
            && !worded(&self.parsed, &self.value_type).1
            && let Some(unit) = &self.unit
        {
            write!(f, " Unit: {unit}")?;
        }
        if let Some(first) = self.first_price() {
            write!(f, " Bitview's price starts at block {}, in August 2010.", grouped(first))?;
        } else if !self.parsed.is_null()
            && self.is_priced
            && let Some(time) = self.time
            && let Some(accuracy) = price_accuracy(
                self.price_since,
                self.height,
                self.price_since.filter(|_| self.blocks == Blocks::First).unwrap_or(time),
            )
        {
            write!(f, " Made with {accuracy}")?;
        }
        Ok(())
    }

    /// Whether every block of its row counts, so that the next one can still change it.
    fn is_of_all_blocks(&self) -> bool {
        !matches!(self.blocks, Blocks::First | Blocks::Last)
    }

    /// ` on 22 December 2026 (block 981,244)`: the row's day or period, and the block its value holds for, with its
    /// day unless the row names it. ` over the 365 days to block 981,244 (22 December 2026)`: what a window's value is
    /// taken over ends at that block, whatever the row.
    fn write_when(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let block = grouped(self.height);
        let block_day = self.time.map(day);
        let over = match self.window {
            Some(Window::Days(1)) => Some("over the 24 hours to".into()),
            Some(Window::Days(days)) => Some(format!("over the {} days to", grouped(days))),
            Some(Window::Chain) if self.is_priced => Some("in all from the first price to".into()),
            Some(Window::Chain) => Some("in all from the first block to".into()),
            None => (self.index == Index::Height && self.is_of_all_blocks()).then(|| "in".into()),
        };
        if let Some(over) = over {
            write!(f, " {over} block {block}")?;
            return block_day.map_or(Ok(()), |day| write!(f, " ({day})"));
        }
        if self.index == Index::Height {
            return match block_day {
                Some(day) => write!(f, " on {day} (block {block})"),
                None => write!(f, " at block {block}"),
            };
        }
        let (within, on) = match self.blocks {
            Blocks::First => ("at the start of", "at the start of"),
            _ => ("in", "on"),
        };
        let from = self.index.index_to_timestamp(self.row).map(JiffTimestamp::from);
        match (self.index.calendar(), from) {
            (Some(Calendar::Seconds(seconds)), Some(from)) => {
                let length = if seconds == 3600 { "hour".to_owned() } else { hours_or_minutes(seconds) };
                write!(f, " {within} the {length} from {} UTC on {}", from.strftime("%H:%M"), day(from))?;
            }
            (Some(Calendar::Days { size: 1, .. }), Some(from)) => write!(f, " {on} {}", day(from))?,
            (Some(Calendar::Days { size, .. }), Some(from)) => write!(f, " {within} the {size} days from {}", day(from))?,
            (Some(Calendar::Months { size: 1, .. }), Some(from)) => write!(f, " {within} {}", from.strftime("%B %Y"))?,
            (Some(Calendar::Months { size: 12, .. }), Some(from)) => write!(f, " {within} {}", from.strftime("%Y"))?,
            // The first decade starts in 2009: its year's last digit is dropped.
            (Some(Calendar::Months { size: 120, .. }), Some(from)) => {
                write!(f, " {within} the {:.3}0s", from.strftime("%Y").to_string())?;
            }
            (Some(Calendar::Months { size, .. }), Some(from)) => {
                write!(f, " {within} the {size} months from {}", from.strftime("%B %Y"))?;
            }
            // A difficulty or halving epoch, or else a transaction, an output, an address.
            _ => {
                let at = if self.index.is_period() { within } else { "at" };
                write!(f, " {at} {} {}", self.index.name().replace('_', " "), grouped(self.row))?;
            }
        }
        write!(f, " (as of block {block}")?;
        // (A day without a block holds an earlier one's.)
        let named = from.filter(|_| is_within_a_day(self.index)).map(day);
        if let Some(block_day) = block_day.filter(|day| named.as_ref() != Some(day)) {
            write!(f, ", on {block_day}")?;
        }
        f.write_str(")")
    }
}

/// Whether a row of `index` is a block or a period no longer than a day.
pub(super) fn is_within_a_day(index: Index) -> bool {
    index == Index::Height || matches!(index.calendar(), Some(Calendar::Seconds(_) | Calendar::Days { size: 1, .. }))
}

/// `22 December 2026`.
pub fn day(time: impl Into<JiffTimestamp>) -> String {
    time.into().strftime("%-d %B %Y").to_string()
}

/// `22 December 2026, 14:05 UTC`.
pub fn minute(time: impl Into<JiffTimestamp>) -> String {
    time.into().strftime("%-d %B %Y, %H:%M UTC").to_string()
}

/// A value of `value_type` as a sentence writes it, and whether that says what the number measures: the unit's own words
/// are for one left as the API writes it.
pub(super) fn worded(value: &Value, value_type: &str) -> (String, bool) {
    let written = match (value_type, value) {
        ("Date", Value::String(date)) => {
            date.parse::<Date>().map_or_else(|_| date.clone(), |date| day(Timestamp::from(date)))
        }
        ("Timestamp", Value::Number(seconds)) => seconds
            .as_u64()
            .and_then(|seconds| u32::try_from(seconds).ok())
            .map_or_else(|| seconds.to_string(), |seconds| minute(Timestamp::new(seconds))),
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
        "Sats" | "SatsFract" => ("", " sats"),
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
            0.01..1e3 if before == "$" => grouped(format!("{size:.2}")),
            _ => rounded(size),
        };
        // (1 day, not 1 days. "hashes" would lose too little, but no block's work is 1.)
        let after = if written == "1" { after.strip_suffix('s').unwrap_or(after) } else { after };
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
