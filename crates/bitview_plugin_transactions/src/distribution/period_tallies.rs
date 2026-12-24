use std::ops::Range;

use bitview_compute::NumericValue;
use bitview_error::Result;
use bitview_primitives::{Day1, Height, TxIndex};
use bitview_vecs::RangeMapVec;
use rayon::prelude::*;
use vecdb::{Pco, ReadableVec};

use super::{Kind, Rows, Tally};

/// Days counted side by side, each into a [`Tally`] of its own (4 or 8 MB). Fees, sizes and rates are counted at once: three
/// times this is about a processor's worth.
const SIDE_BY_SIDE: usize = 4;
/// Closed days between two writes: what a stop waits for, and loses.
const WRITE_DAYS: usize = 128;

/// The blocks of each day, week, month and year left to work out, the last of each being open.
pub type Left = [Vec<Range<usize>>; 4];
/// Percentiles of days, weeks, months and years, in order.
pub type Closed<T> = [Vec<[T; 5]>; 4];

/// Counts the open day, week, month and year, reading each transaction once: weeks, months and years are whole days (UTC),
/// so a day's counts are added to theirs when it closes, and to what is read of them while it is open.
pub struct PeriodTallies<T, K: Kind> {
    /// The open day's. More while days are counted side by side.
    days: Vec<Tally<T, K>>,
    /// The closed days' of the open week, month and year.
    closed: [Tally<T, K>; 3],
    /// What they hold; none while an update is under way, so that one that fails leaves nothing that looks whole.
    held: Option<Held>,
}

struct Held {
    /// The first block of the open week, month and year.
    starts: [usize; 3],
    /// The open day's blocks.
    day: Range<usize>,
}

impl<T, K: Kind> Default for PeriodTallies<T, K> {
    fn default() -> Self {
        Self {
            days: vec![Tally::default()],
            closed: Default::default(),
            held: None,
        }
    }
}

impl<T, K> PeriodTallies<T, K>
where
    T: NumericValue + Pco<NumberType = u64>,
    K: Kind,
{
    /// Works out what is `left`, the blocks from `changed` on being new or changed since the last update: `write` takes the
    /// closed periods, now and then, and the open ones are returned.
    ///
    /// What is held serves where the same periods are still open. After a restart or a reorg into a closed day it doesn't,
    /// and the days are counted again from the first block of the earliest period left. After a reorg within the open day,
    /// that day alone is.
    pub fn count<V, F>(
        &mut self,
        left: &Left,
        changed: usize,
        first_height: &RangeMapVec<Day1, Height>,
        rows: &Rows<'_, V, F>,
        mut write: impl FnMut(&mut Closed<T>) -> Result<()>,
    ) -> Result<[[T; 5]; 4]>
    where
        V: ReadableVec<TxIndex, T>,
        F: ReadableVec<Height, TxIndex>,
    {
        let [days, longer @ ..] = left;
        let starts = longer.each_ref().map(|periods| periods[0].start);
        let day = days[0].start;
        let held = self
            .held
            .take()
            .filter(|held| held.starts == starts && held.day.start == day && changed <= held.day.end);
        // The first day to go through, and the first block not counted yet.
        let (from, next) = match held {
            Some(held) if held.day.end == changed => (day, changed),
            Some(_) => (day, day),
            None => {
                self.closed.iter_mut().for_each(Tally::clear);
                let from = starts.into_iter().fold(day, usize::min);
                (from, from)
            }
        };
        let end = days[days.len() - 1].end;
        let index = first_height.load();
        let reached = index.reached(end);
        // Days before it are stored, and counted for the longer periods alone.
        let first_left = reached - days.len();
        let first_day = first_left.min(index.reached(from + 1) - 1);
        let days = (first_day..reached)
            .map(|day| (day, index.range(day, end)))
            .collect::<Vec<_>>();

        let mut done = [0; 3];
        let mut closed = Closed::default();
        for wave in days.chunks(SIDE_BY_SIDE) {
            if self.days.len() < wave.len() {
                self.days.resize_with(wave.len(), Tally::default);
            }
            self.days.par_iter_mut().zip(wave).for_each(|(tally, (_, blocks))| {
                // All but the day that was open.
                if blocks.start >= next {
                    tally.clear();
                }
                rows.each(blocks.start.max(next)..blocks.end, |value, weight| tally.add(value, weight));
            });
            for (tally, (day, blocks)) in self.days.iter().zip(wave) {
                for (((sum, periods), done), closed) in
                    self.closed.iter_mut().zip(longer).zip(&mut done).zip(&mut closed[1..])
                {
                    while *done + 1 < periods.len() && periods[*done].end <= blocks.start {
                        closed.push(Tally::percentiles(&[sum]));
                        sum.clear();
                        *done += 1;
                    }
                    if day + 1 < reached && blocks.start >= periods[0].start {
                        sum.absorb(tally);
                    }
                }
                if day + 1 < reached && *day >= first_left {
                    closed[0].push(Tally::percentiles(&[tally]));
                }
            }
            let is_last = wave[wave.len() - 1].0 + 1 == reached;
            if closed[0].len() >= WRITE_DAYS || (is_last && closed.iter().any(|periods| !periods.is_empty())) {
                write(&mut closed)?;
            }
        }

        self.days.swap(0, (days.len() - 1) % SIDE_BY_SIDE);
        self.days.truncate(1);
        self.held = Some(Held {
            starts: longer.each_ref().map(|periods| periods[periods.len() - 1].start),
            day: days[days.len() - 1].1.clone(),
        });
        let day = &self.days[0];
        let [week, month, year] = self.closed.each_ref().map(|sum| Tally::percentiles(&[sum, day]));
        Ok([Tally::percentiles(&[day]), week, month, year])
    }
}
