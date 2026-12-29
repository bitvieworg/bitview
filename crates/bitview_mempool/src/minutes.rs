//! What waits in this node's mempool, in totals, once a minute: the chain keeps no trace of it, so a minute not written is
//! lost.
//!
//! One file a year (UTC), its name the year, with a place of [`ROW`] bytes for each minute of it, some 116 MB when full. A
//! row's time alone says where it is, and nothing is read back to write it: a stop costs the minutes it lasts and
//! the first one after, a second start in a minute nothing more, and a clock set back writes over the minutes it passes
//! again. A row, its numbers little-endian:
//!
//! | Bytes | |
//! |---|---|
//! | 0 to 7 | what the payments waiting pay in fees, in sats |
//! | 8 to 11 | how many they are |
//! | 12 to 15 | the vB that came in since the last look, per second, rounded down (also what was mined or replaced since, or came back in a reorg) |
//! | 16 to 19 | the lowest rate the node takes, in 0.001 sat/vB |
//! | 20 to 23 | the rate in the middle of the next block, in 0.001 sat/vB |
//! | 24 to 215 | the vB waiting in each of [`BANDS`], 4 bytes each, by the rate of the chunk a payment is mined with |
//! | 216 to 219 | when, in Unix seconds; 0: this minute has no row |
//!
//! The time is written last: a row cut short, by a full disk or a hard stop, has none. The files name no version. Another
//! layout takes another folder, so that a release can neither misread nor harm what another one wrote.

use std::{
    fs::{self, File},
    os::unix::fs::FileExt,
    path::Path,
    thread,
    time::{Duration, Instant},
};

use bitview_error::Result;
use bitview_primitives::{Date, Timestamp, VSize};
use tracing::warn;

use crate::{ReadOnlyMempool, audit::Capture, state::Pool};

/// Where each band of rates begins, in 0.001 sat/vB; it ends where the next one does. From 1 sat/vB on they are those of
/// mempool.space's `/api/v1/statistics`. Below it, where nearly all waits these days, it has one and we keep ten.
const BANDS: [u64; 48] = [
    0, 100, 120, 150, 200, 300, 400, 500, 600, 800, //
    1_000, 2_000, 3_000, 4_000, 5_000, 6_000, 8_000, 10_000, 12_000, 15_000, 20_000, 30_000, 40_000, 50_000, 60_000, 70_000,
    80_000, 90_000, 100_000, 125_000, 150_000, 175_000, 200_000, 250_000, 300_000, 350_000, 400_000, 500_000, 600_000,
    700_000, 800_000, 900_000, 1_000_000, 1_200_000, 1_400_000, 1_600_000, 1_800_000, 2_000_000,
];
const ROW: usize = 28 + 4 * BANDS.len();

impl ReadOnlyMempool {
    /// Writes the record in `dir` for as long as the process lives. A minute without a fresh view of the node's mempool gets
    /// no row, nor does the first one after a start, or the first two after a gap in following the node, a clock set or a sleep
    /// of the machine: what came in them, or in how long, isn't known.
    pub fn keep_minutes(&self, dir: &Path) -> ! {
        let mut last = None;
        let mut failing = false;
        loop {
            // To the first second of the next minute, not its start: a clock slowed meanwhile would still say the last one.
            thread::sleep(Duration::from_secs(61 - u64::from(*Timestamp::now() % 60)));
            let Some(Capture { state, receipt: now, .. }) = self.capture_audit() else { continue };
            let pool = state.pool.as_deref().expect("a capture has a pool");
            let Some((at, then, since, arrived)) = last.replace((Instant::now(), now, pool.followed_since, pool.arrived)) else {
                continue;
            };
            let seconds = at.elapsed().as_secs();
            // The wall clock says otherwise once it was set or the machine slept. Begun again from the next look: this one may
            // still be of the pool before a sleep.
            if since != pool.followed_since || u64::from(now.saturating_sub(*then)).abs_diff(seconds) > 2 {
                last = None;
                continue;
            }
            let per_second = (pool.arrived - arrived) / seconds;
            let written = write(dir, now, &row(pool, now, per_second));
            if let Err(error) = &written && !failing {
                warn!(%error, dir = %dir.display(), "The mempool's record of each minute has a gap: tried again every minute");
            }
            failing = written.is_err();
        }
    }
}

fn row(pool: &Pool, now: Timestamp, arrived_per_second: u64) -> [u8; ROW] {
    let graph = &pool.graph;
    let mut bands = [0; BANDS.len()];
    for (rate, weight) in graph.waiting_weights() {
        bands[BANDS.partition_point(|&from| from <= rate.milli()) - 1] += u64::from(VSize::from(weight));
    }
    let head = [pool.info.count as u64, arrived_per_second, graph.min_fee.milli(), graph.next_middle.milli()];
    let numbers = head.into_iter().chain(bands).chain([u64::from(*now)]);
    let mut row = [0; ROW];
    let (fees, rest) = row.split_at_mut(8);
    fees.copy_from_slice(&u64::from(pool.info.total_fee).to_le_bytes());
    for (place, number) in rest.as_chunks_mut().0.iter_mut().zip(numbers) {
        *place = u32::try_from(number).unwrap_or(u32::MAX).to_le_bytes();
    }
    row
}

/// Opened anew for each row: a folder moved away or deleted meanwhile begins again.
fn write(dir: &Path, now: Timestamp, row: &[u8; ROW]) -> Result<()> {
    let year = Date::from(now).year();
    let minute = (*now - *Timestamp::from(Date::new(year, 1, 1))) / 60;
    fs::create_dir_all(dir)?;
    let file = File::options().write(true).create(true).truncate(false).open(dir.join(year.to_string()))?;
    Ok(file.write_all_at(row, u64::from(minute) * ROW as u64)?)
}
