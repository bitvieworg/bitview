//! The last time a series was as high and as low as on a day, or as a given figure.

use std::{
    cmp::Ordering,
    fmt::{self, Write},
    rc::Rc,
};

use bitview_api::{DayValue, DaysBefore, LastTimeQuery, LikeDay, SeriesLastTime};
use bitview_primitives::{Accumulation, Date, Index, SeriesName, Timestamp};
use bitview_traversable::{Blocks, Window};
use rustc_hash::FxHashMap;
use serde_json::{Number, Value, from_slice};
use vecdb::BoundedVec;

use super::{
    Figure, ResolvedQuery, SeriesRead,
    sentence::{day, grouped, worded},
};
use crate::{Error, Query, Result, check_bound};

/// How many days before are summed up, and how many of them need a value.
const DAYS_BEFORE: usize = 90;
const LEAST_DAYS_BEFORE: usize = DAYS_BEFORE / 2;

/// A day's place among all is said when it is one of so many, a tenth of the days or less.
const PLACES_SAID: usize = 10;

/// The values read so far for one call, by series. Each is read once, however often and by whatever name it is asked for: a
/// day's high or low is worked out from all of its blocks. So a call reads its 32 series and a high and a low at most.
type Seen = FxHashMap<String, Rc<[f64]>>;

/// A column's values by day, NaN for none.
struct Days<'a> {
    column: BoundedVec<'a>,
    values: Rc<[f64]>,
}

impl<'a> Days<'a> {
    fn read(column: BoundedVec<'a>, end: usize, series: &SeriesName, seen: &mut Seen) -> Result<Self> {
        if let Some(values) = seen.get(column.name()).filter(|values| values.len() >= end) {
            return Ok(Self { column, values: Rc::clone(values) });
        }
        let mut values = column.read_f64(0, end)?.ok_or_else(|| {
            Error::InvalidParam(format!("`{series}` holds {} values, not numbers: they have no order", column.value_type_name()))
        })?;
        // A rollback is rewriting the rows it hides.
        if values.len() < end {
            return Err(Error::updating());
        }
        for value in &mut values {
            if !value.is_finite() {
                *value = f64::NAN;
            }
        }
        let values = Rc::from(values);
        seen.insert(column.name().to_owned(), Rc::clone(&values));
        Ok(Self { column, values })
    }

    /// The value of `row`, as the API writes it.
    fn number(&self, row: usize) -> Result<Number> {
        let mut json = Vec::new();
        self.column.write_json_value_at(row, &mut json)?;
        Ok(from_slice(&json)?)
    }

    fn like(&self, row: usize) -> Result<LikeDay> {
        Ok(LikeDay { date: date(row), value: self.number(row)? })
    }

    /// The last of the rows `from..to` whose value `is_like` holds for. (It never does for NaN: comparisons don't.)
    fn last(&self, from: usize, to: usize, is_like: impl Fn(f64) -> bool) -> Option<usize> {
        self.values[from..to].iter().rposition(|&value| is_like(value)).map(|row| from + row)
    }

    fn count(&self, from: usize, to: usize, is_like: impl Fn(f64) -> bool) -> usize {
        self.values[from..to].iter().filter(|&&value| is_like(value)).count()
    }

    /// The rows of `from..to` at a tenth, half and nine tenths of their order.
    fn spread(&self, from: usize, to: usize) -> Option<[usize; 3]> {
        let mut rows = (from..to).filter(|&row| !self.values[row].is_nan()).collect::<Vec<_>>();
        if rows.len() < LEAST_DAYS_BEFORE {
            return None;
        }
        rows.sort_unstable_by(|&a, &b| self.values[a].total_cmp(&self.values[b]));
        let (last, tenth) = (rows.len() - 1, rows.len() / 10);
        Some([rows[tenth], rows[last / 2], rows[last - tenth]])
    }
}

/// The day of a row of [`Index::Day1`].
fn date(row: usize) -> Date {
    Index::Day1.index_to_date(row).expect("a day has a date")
}

fn in_words(date: Date) -> String {
    day(Timestamp::from(date).into())
}

impl Query {
    /// One answer per series asked, in that order and in the publication `resolved` was read in. Each is read alone, so
    /// none changes another's.
    pub fn last_times(&self, resolved: &ResolvedQuery, asked: &LastTimeQuery) -> Result<Vec<Result<SeriesLastTime>>> {
        let mut seen = Seen::default();
        let mut last_time = |name| {
            let entry = self.get_entry(name, Index::Day1)?;
            self.last_time(&resolved.read.alone(self, entry), name, asked, &mut seen)
        };
        asked.series.iter().map(|name| self.check_deadline().map(|()| last_time(name))).collect()
    }

    /// `read` is of `name` by day, alone.
    fn last_time(
        &self,
        read: &SeriesRead,
        name: &SeriesName,
        asked: &LastTimeQuery,
        seen: &mut Seen,
    ) -> Result<SeriesLastTime> {
        let index = Index::Day1;
        let info = self.resolve_series_info(name).ok_or_else(|| self.missing_series_error(name))?;
        let (window, blocks) = (info.window(), info.blocks());
        let info = info.into_info();
        let total = read.rows()?;
        let asked_row = match asked.at {
            Some(at) => {
                let none = || Error::NotFound(format!("No block on {at}"));
                let row = index.date_to_index(at).ok_or_else(none)?;
                check_bound(read.pin(), row, total)?;
                if row >= total {
                    return Err(none());
                }
                Some((at, row))
            }
            None => None,
        };
        let end = asked_row.map_or(total, |(_, row)| row + 1);
        let days = Days::read(read.columns().next().expect("one series was selected"), end, name, seen)?;

        // The rows with a value to compare: all, but for a last one that is of all of its day's blocks. (One read at the
        // day's last block, or over a window to it, has one, though the next block can change it.)
        let is_whole = window.is_some() || matches!(blocks, Blocks::First | Blocks::Last);
        let last = total.checked_sub(1).zip(read.tip_height());
        let unfinished = last.and_then(|(row, tip)| self.unfinished_row(index, row, tip));
        let whole = total - usize::from(!is_whole && unfinished.is_some());
        // What didn't exist yet was counted 0.
        let start = days.values.iter().position(|&value| value != 0.0 && !value.is_nan()).unwrap_or(end);
        let row = match asked_row {
            Some((at, row)) => {
                if row >= whole && row > 0 {
                    // The day a rollback cuts is over, whatever is left of it.
                    check_bound(read.pin(), row, whole)?;
                    return Err(Error::InvalidParam(format!(
                        "`{name}` on {at} is of all of the day's blocks, and the day isn't over: ask for {}, or leave \
                         `at` out for the last whole day",
                        date(row - 1)
                    )));
                }
                if days.values[row].is_nan() {
                    return Err(Error::NotFound(format!("`{name}` has no value on {at}")));
                }
                row
            }
            None => days.last(0, whole, |value| !value.is_nan()).ok_or(Error::NoData)?,
        };
        if row < start {
            let to = date(row);
            return Err(Error::NotFound(format!("`{name}` was 0 on every day up to {to}: there is nothing to compare")));
        }

        let own = days.number(row)?;
        // A figure is reached at any block of a day, so its high and low are looked through where they are known.
        let range = if asked.value.is_some() { self.day_range(read, name, total, seen)? } else { None };
        let (value, to, sought) = match &asked.value {
            Some(value) => (value.clone(), row + 1, value.as_f64().ok_or(Error::Internal("a number has no f64"))?),
            None => (own.clone(), row, days.values[row]),
        };
        let (highs, lows) = range.as_ref().map_or((&days, &days), |[highs, lows]| (highs, lows));
        let as_high = highs.last(start, to, |value| value >= sought);
        let as_low = lows.last(start, to, |value| value <= sought);
        let recent = row.saturating_sub(DAYS_BEFORE).max(start);
        let spread = days.spread(recent, row);

        let figure = self.figure_in(read, name, index, row)?;
        let mut answer = SeriesLastTime {
            series: SeriesName::from(figure.series.as_str()),
            at: date(row),
            height: figure.height,
            value,
            compares: match blocks {
                _ if range.is_some() => DayValue::HighAndLow,
                Blocks::First => DayValue::FirstBlock,
                Blocks::Last => DayValue::LastBlock,
                Blocks::Highest => DayValue::High,
                Blocks::Lowest => DayValue::Low,
                // (The hash rate's longer periods are of all their blocks; its day is the 24 hours to the last one.)
                Blocks::All if window.is_some() => DayValue::LastBlock,
                Blocks::All if info.accumulation == Accumulation::Flow => DayValue::Total,
                Blocks::All => DayValue::WholeDay,
            },
            last_as_high: as_high.map(|row| highs.like(row)).transpose()?,
            last_as_low: as_low.map(|row| lows.like(row)).transpose()?,
            since: date(start),
            days: days.count(start, row + 1, |value| !value.is_nan()),
            days_higher: highs.count(start, row + 1, |value| value > sought),
            days_lower: lows.count(start, row + 1, |value| value < sought),
            unfinished: unfinished.filter(|_| row + 1 == total && blocks != Blocks::First),
            last_90_days: spread
                .map(|[p10, median, p90]| {
                    Ok::<_, Error>(DaysBefore {
                        p10: days.number(p10)?,
                        median: days.number(median)?,
                        p90: days.number(p90)?,
                    })
                })
                .transpose()?,
            text: String::new(),
        };
        let against_usual = spread.map(|[p10, _, p90]| {
            let (p10, p90) = (days.values[p10], days.values[p90]);
            if sought > p90 { Ordering::Greater } else if sought < p10 { Ordering::Less } else { Ordering::Equal }
        });
        let mut text = String::new();
        let said = Said {
            answer: &answer,
            figure: &figure,
            window,
            value_type: &info.value_type,
        };
        match asked.value {
            Some(_) => said.write_figure(&mut text, sought >= days.values[row]),
            None => {
                let recent = Recent {
                    first: date(recent),
                    days: days.count(recent, row, |value| !value.is_nan()),
                    higher: days.count(recent, row, |value| value > sought),
                    lower: days.count(recent, row, |value| value < sought),
                };
                said.write_day(&mut text, against_usual, &recent)
            }
        }
        .and_then(|()| figure.write_notes(&mut text))
        .map_err(|_| Error::Internal("a text wasn't written"))?;
        answer.text = text;
        Ok(answer)
    }

    /// The highest and the lowest of each day's blocks for `series`, one's value at a day's last block, where they are
    /// series too.
    fn day_range<'a>(
        &self,
        read: &'a SeriesRead,
        series: &SeriesName,
        total: usize,
        seen: &mut Seen,
    ) -> Result<Option<[Days<'a>; 2]>> {
        let Some([highest, lowest]) = self.registry().range(series) else {
            return Ok(None);
        };
        let mut days = |name| Days::read(read.column(&self.get_entry(name, Index::Day1)?), total, name, seen);
        Ok(Some([days(highest)?, days(lowest)?]))
    }
}

/// The 90 days before the one asked for, from the first with a value other than 0: how many have a value, and how many
/// of those were higher and lower.
struct Recent {
    first: Date,
    days: usize,
    higher: usize,
    lower: usize,
}

/// What the sentences are made of.
struct Said<'a> {
    answer: &'a SeriesLastTime,
    figure: &'a Figure,
    window: Option<Window>,
    value_type: &'a str,
}

impl Said<'_> {
    /// `Transactions: 280,963 on 18 December 2026, the fewest since 24 June 2025. The middle of the 90 days before was …`
    /// `against_usual` is where the value stands beside the 90 days before: under, within or over what 8 in 10 were.
    fn write_day(&self, f: &mut String, against_usual: Option<Ordering>, recent: &Recent) -> fmt::Result {
        write!(f, "{}: ", self.name())?;
        self.write_own(f)?;
        if against_usual == Some(Ordering::Equal) {
            f.write_str(", not unusual: the")?;
        } else {
            self.write_unusual(f, against_usual, recent)?;
            f.write_str(".")?;
            if self.answer.last_90_days.is_some() {
                f.write_str(" The")?;
            }
        }
        if let Some(DaysBefore { p10, median, p90 }) = &self.answer.last_90_days {
            let [p10, median, p90] = [p10, median, p90].map(|number| self.worded(number));
            write!(f, " middle of the 90 days before was {median}, and 8 in 10 were between {p10} and {p90}.")?;
        }
        Ok(())
    }

    /// `, the fewest since 24 June 2025, the 7th fewest of 6,559 days`: as a high over the usual and as a low under it.
    /// A day among the 90 before is no news (a record's next day is the highest since the record): then `, higher than at
    /// the end of 87 of the 90 days before`. Without a usual, the day that is news, the farther of the two if both are; else
    /// what holds for more of the days, and that they are few.
    fn write_unusual(&self, f: &mut String, against_usual: Option<Ordering>, recent: &Recent) -> fmt::Result {
        let SeriesLastTime { last_as_high: high, last_as_low: low, days, days_higher, days_lower, .. } = self.answer;
        let [high_date, low_date] = [high, low].map(|last| last.as_ref().map(|last| last.date));
        if against_usual.is_none() && high_date == low_date {
            return match high_date {
                Some(date) => write!(f, ", the same as on {}", in_words(date)),
                None => f.write_str(", the first day with a value"),
            };
        }
        // (`None`, never, is before any day.)
        let is_news = |last: Option<Date>| last < Some(recent.first);
        let is_high = match against_usual {
            Some(against) => against == Ordering::Greater,
            None if is_news(high_date) || is_news(low_date) => high_date < low_date,
            None => recent.lower > recent.higher,
        };
        let [most, least] = if self.is_count() { [("most", "more"), ("fewest", "fewer")] } else { [("highest", "higher"), ("lowest", "lower")] };
        let ((word, than), last, beyond, passed) =
            if is_high { (most, high_date, *days_higher, recent.lower) } else { (least, low_date, *days_lower, recent.higher) };
        let [compared, on] = self.compared();
        let is_news = is_news(last);
        let Some(last) = last else {
            return write!(f, ", the {word} ever{compared} ({})", self.first_day());
        };
        if is_news {
            write!(f, ", the {word}{compared} since {}", in_words(last))?;
        }
        let place = beyond + 1;
        if (2..=PLACES_SAID).contains(&place) && *days >= PLACES_SAID * PLACES_SAID {
            let ending = match place {
                2 => "nd",
                3 => "rd",
                _ => "th",
            };
            write!(f, ", the {place}{ending} {word} of {} days", grouped(days))?;
        }
        if !is_news {
            write!(f, ", {than} than {on} {passed} of the {} days before", recent.days)?;
            if recent.days < DAYS_BEFORE {
                f.write_str(" with a value")?;
            }
            if against_usual.is_none() {
                f.write_str(", too few to say what is usual")?;
            }
        }
        Ok(())
    }

    /// `Transactions: last as many as 700,000 on 13 November 2026 (712,034); 280,963 on 18 December 2026.`
    fn write_figure(&self, f: &mut String, is_high: bool) -> fmt::Result {
        let (last, word) = match (is_high, self.is_count()) {
            (true, false) => (&self.answer.last_as_high, "high"),
            (true, true) => (&self.answer.last_as_high, "many"),
            (false, false) => (&self.answer.last_as_low, "low"),
            (false, true) => (&self.answer.last_as_low, "few"),
        };
        let (name, sought, compared) = (self.name(), self.worded(&self.answer.value), self.compared()[0]);
        match last {
            Some(LikeDay { date, value }) => {
                let (date, value) = (in_words(*date), self.worded(value));
                write!(f, "{name}: last as {word} as {sought}{compared} on {date} ({value}); ")?;
            }
            None => write!(f, "{name}: never as {word} as {sought}{compared} ({}); ", self.first_day())?,
        }
        self.write_own(f)?;
        f.write_str(".")
    }

    /// `280,963 on 18 December 2026`: the day's own value; `so far` after a day that isn't over.
    fn write_own(&self, f: &mut String) -> fmt::Result {
        self.figure.write_value(f)?;
        match self.window {
            None => f.write_str(" on ")?,
            Some(Window::Days(1)) => f.write_str(" over the 24 hours to ")?,
            Some(Window::Days(days)) => write!(f, " over the {} days to ", grouped(days))?,
            Some(Window::Chain) => f.write_str(" in all by ")?,
        }
        f.write_str(&in_words(self.answer.at))?;
        if self.answer.unfinished.is_some() { f.write_str(" so far") } else { Ok(()) }
    }

    /// The name its description opens with, `Transactions: how many were confirmed.`, when that sentence is all it says
    /// first: with a second one, the name is of something else, or of a part. Its id without one.
    fn name(&self) -> &str {
        let meaning = self.figure.meaning.as_deref().unwrap_or_default();
        let name = meaning.split_once(": ").filter(|_| !meaning.contains(". ")).map(|(name, _)| name);
        name.unwrap_or(&self.figure.series)
    }

    /// Which of a day's values this is, where its day alone would mislead (a price was lower within it): after a `lowest`
    /// and before a number of days.
    fn compared(&self) -> [&'static str; 2] {
        match self.answer.compares {
            DayValue::FirstBlock if self.window.is_none() => [" at a day's start", "at the start of"],
            DayValue::LastBlock if self.window.is_none() => [" at a day's end", "at the end of"],
            _ => ["", "on"],
        }
    }

    fn first_day(&self) -> String {
        format!("the days go back to {}", in_words(self.answer.since))
    }

    fn is_count(&self) -> bool {
        matches!(self.value_type, "Count" | "Count32" | "CountFract" | "NullableCount")
    }

    fn worded(&self, number: &Number) -> String {
        worded(&Value::Number(number.clone()), self.value_type).0
    }
}
