use std::ops::Add;

use bitview_primitives::{Height, ONE_DAY_IN_SEC, Timestamp};
use rangeindex::{RangeMapWriter, SharedRangeMap};
use vecdb::{PrintableIndex, VecIndex};

use crate::BlockTimes;

/// How long before a midnight the kept blocks begin. The last block of a day comes minutes before
/// midnight, so a window of whole days that ends with it starts as long before another one. Over
/// the whole chain to December 2026, 90 minutes keep 67,717 blocks and miss the block before at most
/// 16 of the windows that end with a day, at each of 22 lengths from one day to ten years.
///
/// The stored rows' version doesn't know this rule: keeping other blocks, by this constant or in
/// [`Midnights::update`], needs a new version for them ([`crate::import_windowed`]).
const TAIL_SECONDS: u32 = 90 * 60;

/// Row of the blocks kept around midnights, in chain order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Midnight(u32);

impl From<usize> for Midnight {
    #[inline]
    fn from(value: usize) -> Self {
        Self(value as u32)
    }
}

impl From<Midnight> for usize {
    #[inline]
    fn from(value: Midnight) -> Self {
        value.0 as usize
    }
}

impl Add<usize> for Midnight {
    type Output = Self;

    #[inline]
    fn add(self, rhs: usize) -> Self {
        Self::from(usize::from(self) + rhs)
    }
}

impl PrintableIndex for Midnight {
    fn to_string() -> &'static str {
        "midnight"
    }
}

impl VecIndex for Midnight {}

/// The midnight that ends the day of `time`.
#[inline]
fn midnight_after(time: Timestamp) -> u32 {
    (*time / ONE_DAY_IN_SEC + 1) * ONE_DAY_IN_SEC
}

/// The blocks around each midnight: block `b` of an ended day is kept when the next one comes later
/// than [`TAIL_SECONDS`] before the midnight that ends `b`'s day. So a day keeps its last blocks
/// without a gap, its close always among them.
///
/// As a map of ranges, each ends with a kept block, as a day ends with its close: row `r` keeps the
/// block before range `r + 1` starts.
pub struct Midnights(RangeMapWriter<Height, Midnight>);

impl Midnights {
    pub fn new(times: &BlockTimes) -> Self {
        let mut starts = RangeMapWriter::default();
        starts.update_at(0, [Height::ZERO]);
        let mut this = Self(starts);
        this.update(times, Height::ZERO);
        this
    }

    pub fn starts(&self) -> SharedRangeMap<Height, Midnight> {
        self.0.shared()
    }

    /// Takes in `times`, changed from `starting_height`.
    pub fn update(&mut self, times: &BlockTimes, starting_height: Height) {
        let times = times.load();
        let shared = self.0.shared();
        let map = shared.load();
        let starts = map.starts();
        let mut rows = map.closed(times.len().min(starting_height.to_usize()));
        if rows + 1 < map.len() {
            // The day the change falls in may no longer have ended: all its rows are told again.
            let day_end = |row: usize| midnight_after(times[starts[row].to_usize() - 1]);
            let changed = rows;
            while rows > 0 && day_end(rows) == day_end(changed) {
                rows -= 1;
            }
        }

        let from = starts[rows].to_usize();
        let open_day_end = times.last().map_or(0, |&last| midnight_after(last));
        let next_times = times.iter(from + 1..times.len());
        let added = (from + 1..)
            .zip(times.iter(from..times.len()).zip(next_times))
            .filter(|&(_, (&time, &next_time))| {
                let day_end = midnight_after(time);
                day_end < open_day_end && *next_time + TAIL_SECONDS > day_end
            })
            .map(|(next_block, _)| Height::from(next_block))
            .collect::<Vec<_>>();
        if !added.is_empty() || rows + 1 < map.len() {
            self.0.update_at(rows + 1, added);
        }
    }
}
