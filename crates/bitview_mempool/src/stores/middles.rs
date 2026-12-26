//! The price in the middle of the next block, once a minute for the last four weeks: what no block
//! tells of the queue as it was. Kept in a file of its own, written at a clean shutdown.

use std::{fs, io::ErrorKind, path::Path};

use bitview_error::{Error, Result};
use bitview_primitives::{FeeRate, Timestamp};
use tracing::warn;

use super::cow::CowQueue;

/// The most minutes kept: four weeks'.
const MOST: usize = 28 * 1_440;
/// A minute in the file: its time (4 bytes), then its rate in 0.001 sat/vB (8), little-endian. The
/// file holds nothing else, no version either: another layout takes another file name.
const ROW: usize = 12;

/// [`Snapshot::next_middle`] as each minute first saw it, oldest first: none for one the pool
/// wasn't followed in.
///
/// [`Snapshot::next_middle`]: crate::Snapshot::next_middle
#[derive(Clone, Default)]
pub struct Middles(CowQueue<(Timestamp, FeeRate)>);

impl Middles {
    /// Those saved at `path`; none without a file, or with one that doesn't read. Each names its
    /// minute, so a file from an earlier run is never wrong, only short of what came since.
    pub fn load(path: &Path) -> Self {
        Self::read(path).unwrap_or_else(|error| {
            warn!(%error, path = %path.display(), "mempool middles: not read");
            Self::default()
        })
    }

    fn read(path: &Path) -> Result<Self> {
        let bytes = match fs::read(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            bytes => bytes?,
        };
        let (rows, rest) = bytes.as_chunks::<ROW>();
        if !rest.is_empty() {
            return Err(Error::Parse(format!("{} bytes", bytes.len())));
        }
        let mut middles = CowQueue::default();
        for row in rows {
            let (time, rate) = row.split_at(4);
            let time = u32::from_le_bytes(time.try_into().expect("4 bytes"));
            let rate = u64::from_le_bytes(rate.try_into().expect("8 bytes"));
            middles.push_back((Timestamp::new(time), FeeRate::from_milli(rate)));
        }
        Ok(Self(middles))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let mut bytes = Vec::with_capacity(self.0.len() * ROW);
        for (time, rate) in self.iter() {
            bytes.extend((*time).to_le_bytes());
            bytes.extend(rate.milli().to_le_bytes());
        }
        Ok(fs::write(path, bytes)?)
    }

    /// Adds `rate`, unless this minute has one.
    pub fn mark(&mut self, now: Timestamp, rate: FeeRate) {
        let minute = |time: Timestamp| *time / 60;
        if self.0.back().is_some_and(|&(last, _)| minute(last) == minute(now)) {
            return;
        }
        self.0.push_back((now, rate));
        if self.0.len() > MOST {
            self.0.pop_front();
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (Timestamp, FeeRate)> {
        self.0.iter().copied()
    }
}
