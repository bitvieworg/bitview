use std::ops::Range;

use bitview_api::HeightOrDate;
use bitview_primitives::{BlockHash, Date, Day1, Height};
use vecdb::ReadableVec;

use crate::{Error, OptionData, Query, ReadPin, Result, check_bound};

/// The published blocks a request names: one, a UTC day's, or the latest. It keeps the pin it was
/// resolved under, which the answer reads under: the tag and the body come from one publication.
pub struct ResolvedPoint {
    pub(super) pin: ReadPin,
    pub(super) first: Height,
    pub(super) last: Height,
    pub(super) hash: BlockHash,
    settled: bool,
}

impl ResolvedPoint {
    /// The last block the answer covers.
    pub fn last(&self) -> Height {
        self.last
    }

    /// That block's hash.
    pub fn hash(&self) -> &BlockHash {
        &self.hash
    }

    /// Whether the request pins its blocks below the reorg window: appends never change them.
    pub fn is_settled(&self) -> bool {
        self.settled
    }

    pub(super) fn blocks(&self) -> Range<usize> {
        self.first.into()..usize::from(self.last) + 1
    }
}

impl Query {
    pub fn resolve_point(&self, point: Option<HeightOrDate>) -> Result<ResolvedPoint> {
        let pin = self.pin_safe_lengths()?;
        let end = pin.lengths().height.into();
        self.resolve_point_below(end, point, pin)
    }

    /// `point` among the blocks below `end`, those that what is read of them holds under `pin`; the
    /// last of them without one. A day not over is its blocks so far. 404 when there is no such
    /// block, 503 while a lowered publication hides it or, as [`Self::absent`] says, a block to come may be it,
    /// and for a day held in part while [`Self::check_caught_up`] doesn't pass: it isn't the day so far.
    pub(super) fn resolve_point_below(
        &self,
        end: usize,
        point: Option<HeightOrDate>,
        pin: ReadPin,
    ) -> Result<ResolvedPoint> {
        let lengths = pin.lengths();
        let (blocks, settled) = match point {
            None if end == 0 => return Err(Error::NotFound("No published block".into())),
            None => (end - 1..end, false),
            Some(HeightOrDate::Height(height)) => {
                self.check_published(height, Height::from(end), &pin)?;
                let block = usize::from(height);
                (block..block + 1, lengths.is_settled(height))
            }
            Some(HeightOrDate::Date(date)) => {
                let day = Day1::try_from(date)?;
                let starts = &self.plugins().mappings.day1.first_height;
                let first = starts.collect_one(day).map_or(usize::MAX, usize::from);
                // The next day's first block ends the day.
                let boundary = starts.collect_one_at(usize::from(day) + 1);
                let next = boundary.map_or(end, usize::from).min(end);
                if first >= next {
                    check_bound(&pin, first, end)?;
                    let absent = Error::NotFound(format!("No published block on {}", Date::from(day)));
                    return Err(self.absent(absent));
                }
                let whole = boundary.filter(|&boundary| usize::from(boundary) <= end);
                if whole.is_none() {
                    self.check_caught_up(&pin)?;
                }
                let settled = whole.is_some_and(|boundary| lengths.is_settled(boundary));
                (first..next, settled)
            }
        };
        let last = Height::from(blocks.end - 1);
        let hash = self.indexer().vecs().blocks.blockhash.collect_one(last).data()?;
        Ok(ResolvedPoint { pin, first: blocks.start.into(), last, hash, settled })
    }

    /// The UTC date of a published block's monotonic timestamp.
    pub(super) fn block_date(&self, height: Height) -> Result<Date> {
        let timestamp = self.plugins().mappings.timestamp.monotonic.collect_one(height).data()?;
        Ok(Date::from(timestamp))
    }
}
