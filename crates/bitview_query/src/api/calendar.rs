use std::ops::Range;

use bitview_plugin_indexer::SafeLengths;
use bitview_primitives::{BlockHash, Date, Day1, Height};
use vecdb::ReadableVec;

use crate::{Error, OptionData, Query, ReadPin, Result, TipPin, check_bound};

/// A UTC day's blocks, under the pin the answer about them reads under.
pub struct ResolvedDay {
    pub(super) pin: ReadPin,
    pub(super) blocks: Range<usize>,
    hash: BlockHash,
    settled: bool,
}

impl ResolvedDay {
    /// The last block the answer covers.
    pub fn last(&self) -> Height {
        Height::from(self.blocks.end - 1)
    }

    /// That block's hash.
    pub fn hash(&self) -> BlockHash {
        self.hash
    }

    /// Whether the day is over and below the reorg window: nothing changes it.
    pub fn is_settled(&self) -> bool {
        self.settled
    }
}

impl Query {
    /// The blocks of a UTC day, up to the tip for one not over.
    pub fn resolve_day(&self, date: Date) -> Result<ResolvedDay> {
        let TipPin { pin, height: tip } = self.pin_tip()?;
        let (blocks, settled) = self.day_heights(Day1::try_from(date)?, usize::from(tip) + 1, &pin)?;
        let last = Height::from(blocks.end - 1);
        let hash = self.indexer().vecs().blocks.blockhash.collect_one(last).data()?;
        Ok(ResolvedDay { pin, blocks, hash, settled })
    }

    /// The block heights `[first, end)` of calendar `day`, clamped to `end`, and whether the day
    /// is settled: it ends within `end` and the next day's first block, which ends it, lies below
    /// the reorg window. 404 when the day has no block below `end`; 503 while a lowered
    /// publication hides them, or [`Self::absent`] says the blocks to come may hold it.
    pub(super) fn day_heights(
        &self,
        day: Day1,
        end: usize,
        pin: &SafeLengths,
    ) -> Result<(Range<usize>, bool)> {
        let starts = &self.plugins().mappings.day1.first_height;
        let first = starts.collect_one(day).map_or(usize::MAX, usize::from);
        let boundary = starts.collect_one_at(usize::from(day) + 1);
        let next = boundary.map_or(end, usize::from).min(end);
        let settled = boundary.is_some_and(|boundary| {
            usize::from(boundary) <= end && pin.lengths().is_settled(boundary)
        });
        if first >= next {
            check_bound(pin, first, end)?;
            return Err(self.absent(Error::NotFound(format!(
                "No published block on {}",
                Date::from(day)
            ))));
        }
        Ok((first..next, settled))
    }

    /// A published block's hash, and the UTC date of its monotonic timestamp.
    pub(super) fn block_hash_and_date(&self, height: Height) -> Result<(BlockHash, Date)> {
        let hash = self.indexer().vecs().blocks.blockhash.collect_one(height).data()?;
        let timestamp = self.plugins().mappings.timestamp.monotonic.collect_one(height).data()?;
        Ok((hash, Date::from(timestamp)))
    }
}
