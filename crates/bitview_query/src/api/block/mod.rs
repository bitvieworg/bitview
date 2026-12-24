use crate::{ReadPin, check_bound};
use bitview_plugin_indexer::SafeLengths;
use bitview_primitives::BlockHashPrefix;
use bitview_primitives::{BlockHash, Height};
use vecdb::ReadableVec;

use crate::{Error, Query, Result};

mod coinbase;
mod header;
pub mod info;
mod notes;
mod payments;
pub mod range;
pub mod range_v1;
pub mod raw;
mod sent;
mod stale;
mod summary;
pub mod status;
pub mod timestamp;
pub mod txs;

pub(crate) use payments::{Address, Coin};
pub use range::ResolvedBlocks;
pub(crate) use range_v1::blocks_v1_identity;
pub use range_v1::ResolvedBlocksV1;
pub(crate) use stale::StaleBlocks;
pub use timestamp::ResolvedBlockTimestamp;
pub(crate) use txs::PreparedConfirmedTxs;

/// `OutOfRange` for a height past the last block `pin` holds, naming that block; first
/// [`check_bound`]: while the pin is lowered a block there is being rewritten, not missing.
pub(crate) fn check_height(pin: &SafeLengths, height: Height) -> Result<()> {
    let blocks = pin.lengths().height;
    check_bound(pin, height, blocks)?;
    if height < blocks {
        return Ok(());
    }
    Err(Error::OutOfRange(match blocks.decremented() {
        Some(last) => format!("Block height out of range: the last block is at height {}", *last).into(),
        None => "Block height out of range".into(),
    }))
}

impl Query {
    /// A 404 for a block at or past `end`, where the published rows asked for stop; first [`check_bound`], and `StateUpdating`
    /// as [`Self::absent`] says.
    pub(crate) fn check_published(&self, height: Height, end: Height, pin: &SafeLengths) -> Result<()> {
        check_bound(pin, height, end)?;
        if height < end {
            return Ok(());
        }
        Err(self.absent(Error::NotFound(format!("Block {height} is not published"))))
    }
}

/// Sorted unique row indexes expanded with each row's successor (`row + 1 < len`) so a monotonic
/// `first_*_index` column yields every requested `(first, next)` span in one sorted batch read.
pub(crate) struct AdjacentRows {
    rows: Vec<usize>,
    len: usize,
}

impl AdjacentRows {
    pub(crate) fn new(indices: &[usize], len: usize) -> Self {
        debug_assert!(
            indices.windows(2).all(|w| w[0] < w[1]),
            "AdjacentRows requires strictly ascending indices"
        );
        let mut rows = Vec::with_capacity(indices.len() * 2);
        for &row in indices {
            if rows.last() != Some(&row) {
                rows.push(row);
            }
            if row + 1 < len {
                rows.push(row + 1);
            }
        }
        Self { rows, len }
    }

    pub(crate) fn as_slice(&self) -> &[usize] {
        &self.rows
    }

    /// Pairs each requested `row` (the sorted slice passed to [`Self::new`]) with
    /// `(values[row], values[row + 1] or end)`.
    pub(crate) fn spans<'a, T: Copy>(
        &'a self,
        indices: &'a [usize],
        values: &'a [T],
        end: T,
    ) -> impl Iterator<Item = (T, T)> + 'a {
        let mut pos = 0;
        indices.iter().map(move |&row| {
            while self.rows[pos] < row {
                pos += 1;
            }
            let first = values[pos];
            let next = if row + 1 < self.len {
                values[pos + 1]
            } else {
                end
            };
            (first, next)
        })
    }
}

impl Query {
    pub(crate) fn height_by_hash_at(&self, hash: &BlockHash, guard: &ReadPin) -> Result<Height> {
        self.height_by_hash_then(hash, guard, |_| {})
    }

    /// Resolves and validates `hash` like [`Self::height_by_hash_at`], running `prefetch` once
    /// the candidate height is bounded and before reading `blocks.blockhash` so callers can
    /// overlap sibling column prefetches with the hash verification read.
    fn height_by_hash_then(
        &self,
        hash: &BlockHash,
        guard: &ReadPin,
        prefetch: impl FnOnce(Height),
    ) -> Result<Height> {
        let height = self
            .indexer()
            .stores()
            .block_height(&BlockHashPrefix::from(hash))?
            .ok_or_else(|| self.absent(Error::NotFound("Block not found".into())))?;
        self.validate_block_at_height_with(hash, height, guard, prefetch)
            .map_err(|error| self.absent(error))?;
        Ok(height)
    }

    pub(crate) fn validate_block_at_height(
        &self,
        hash: &BlockHash,
        height: Height,
        guard: &ReadPin,
    ) -> Result<()> {
        self.validate_block_at_height_with(hash, height, guard, |_| {})
    }

    fn validate_block_at_height_with(
        &self,
        hash: &BlockHash,
        height: Height,
        guard: &ReadPin,
        prefetch: impl FnOnce(Height),
    ) -> Result<()> {
        check_bound(guard, height, guard.lengths().height)?;
        if height >= guard.lengths().height {
            return Err(Error::NotFound("Block not found".into()));
        }
        prefetch(height);

        // Validate one stored row without materializing the hash-history cache.
        if self.indexer().vecs().blocks.blockhash.collect_one(height) != Some(*hash) {
            return Err(Error::NotFound("Block not found".into()));
        }

        Ok(())
    }
}
