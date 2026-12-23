use bitview_plugin_indexer::SafeLengths;
use bitview_api::{BlockInfo, BlockNotes, BlockSent, BlockTxIndex, BlockTxSummary};
use bitview_primitives::{BlockHash, Height, Txid};
use vecdb::{ReadableVec, VecIndex};

use crate::{Error, OptionData, Query, ReadPin, Result};

/// An immutable block range pinned at the published safe lengths.
pub struct ResolvedBlocks {
    guard: SafeLengths,
    begin: usize,
    end: usize,
    anchor: Option<BlockHash>,
}

impl ResolvedBlocks {
    /// The final block in this range, not necessarily the current chain tip.
    pub fn anchor(&self) -> Option<BlockHash> {
        self.anchor
    }

    pub fn last_height(&self) -> Option<Height> {
        self.end.checked_sub(1).map(Height::from)
    }

    /// Whether the range's last block lies below the reorg window: appends never change it.
    pub fn is_settled(&self) -> bool {
        self.last_height().is_some_and(|last| self.settles(last))
    }

    /// Whether block `height` lies below the reorg window of the chain the range was read at.
    pub(crate) fn settles(&self, height: Height) -> bool {
        self.guard.lengths().is_settled(height)
    }

    pub fn build(self, query: &Query) -> Result<Vec<BlockInfo>> {
        query.blocks_range_at(self.begin, self.end, &self.read_pin(query))
    }

    fn anchor_height(&self) -> Result<Height> {
        self.last_height()
            .ok_or_else(|| Error::NotFound("Block not found".into()))
    }

    fn anchor_pair(&self) -> Result<(Height, BlockHash)> {
        self.last_height()
            .zip(self.anchor)
            .ok_or_else(|| Error::NotFound("Block not found".into()))
    }

    /// Validate an in-block offset before HTTP conditional short-circuiting.
    pub fn validate_tx_index(&self, query: &Query, index: BlockTxIndex) -> Result<()> {
        let (_, count) = query.block_tx_range(self.anchor_height()?, &self.read_pin(query))?;
        if usize::from(index) >= count {
            return Err(Error::OutOfRange("Transaction index out of range".into()));
        }
        Ok(())
    }

    pub fn anchor_txids(self, query: &Query) -> Result<Vec<Txid>> {
        query.block_txids_by_height(
            self.anchor_height()?,
            &self.read_pin(query),
        )
    }

    pub fn anchor_txid(self, query: &Query, index: BlockTxIndex) -> Result<Txid> {
        query.block_txid_at_index_by_height(
            self.anchor_height()?,
            index.into(),
            &self.read_pin(query),
        )
    }

    /// The anchor block's transactions in mempool.space's summary shape.
    pub fn anchor_summary(self, query: &Query) -> Result<Vec<BlockTxSummary>> {
        query.block_summary_at(self.anchor_height()?, &self.read_pin(query))
    }

    /// One of the anchor block's transactions in the summary shape.
    pub fn anchor_tx_summary(self, query: &Query, txid: &Txid) -> Result<BlockTxSummary> {
        query.block_tx_summary_at(self.anchor_height()?, txid, &self.read_pin(query))
    }

    /// What each of the anchor block's transactions sent.
    pub fn anchor_sent(self, query: &Query) -> Result<BlockSent> {
        query.block_sent_at(self.anchor_height()?, &self.read_pin(query))
    }

    /// The anchor block's notes, counted by kind.
    pub fn anchor_notes(self, query: &Query) -> Result<BlockNotes> {
        let (height, hash) = self.anchor_pair()?;
        query.block_notes_at(height, &hash, &self.read_pin(query))
    }

    /// Stream the anchor block's transaction page directly to JSON bytes.
    pub fn anchor_txs_json(
        self,
        query: &Query,
        start: BlockTxIndex,
        count: u32,
    ) -> Result<Vec<u8>> {
        query.block_txs_json_at_height(
            self.anchor_height()?,
            start,
            count,
            &self.read_pin(query),
        )
    }

    /// Read the anchor's verified header while retaining the pin.
    /// Exact-hash callers resolve a single-row snapshot before using this.
    pub fn anchor_header_hex(self, query: &Query) -> Result<String> {
        let (height, hash) = self.anchor_pair()?;
        query.block_header_hex_at_height(height, &hash, &self.read_pin(query))
    }

    /// Read the anchor's raw block while retaining the pin.
    pub fn anchor_raw(self, query: &Query) -> Result<Vec<u8>> {
        let (height, hash) = self.anchor_pair()?;
        query.block_raw_at_height(height, &hash, &self.read_pin(query))
    }

    /// Return the block's indexed size in bytes after verifying the anchor header.
    /// This does not read or validate transaction payload bytes.
    pub fn anchor_raw_size(self, query: &Query) -> Result<u64> {
        let (height, hash) = self.anchor_pair()?;
        query.block_raw_size_at_height(height, &hash, &self.read_pin(query))
    }

    pub(crate) fn range(&self) -> (usize, usize) {
        (self.begin, self.end)
    }

    /// Bounds this thread's reads by the blocks' pin while the returned pin lives.
    pub(crate) fn read_pin(&self, query: &Query) -> ReadPin {
        query.read_pin(self.guard.clone())
    }
}

impl Query {
    /// Resolve an exact canonical hash and retain the pin until
    /// the selected row is consumed. The prefix-store lookup may perform I/O.
    pub fn resolve_block_snapshot(&self, hash: &BlockHash) -> Result<ResolvedBlocks> {
        let guard = self.pin_safe_lengths()?;
        let height = self.height_by_hash_at(hash, &guard)?;
        let h = height.to_usize();
        Ok(ResolvedBlocks {
            guard: guard.into_inner(),
            begin: h,
            end: h + 1,
            anchor: Some(*hash),
        })
    }

    /// Esplora's block list: `count` blocks down from `start_height` (default the tip), which
    /// must be published.
    pub fn resolve_blocks(
        &self,
        start_height: Option<Height>,
        count: u32,
    ) -> Result<ResolvedBlocks> {
        let blocks = self.blocks_window(start_height, count)?;
        if start_height.is_some_and(|height| blocks.last_height() != Some(height)) {
            return Err(self.absent(Error::NotFound("Block not found".into())));
        }
        Ok(blocks)
    }

    /// The published blocks among the `count` heights ending at `start_height` (default the
    /// tip): fewer past the tip, as mempool.space's block lists.
    pub(crate) fn blocks_window(
        &self,
        start_height: Option<Height>,
        count: u32,
    ) -> Result<ResolvedBlocks> {
        self.blocks_snapshot(start_height, count, self.pin_safe_lengths()?)
    }

    fn blocks_snapshot(
        &self,
        start_height: Option<Height>,
        count: u32,
        guard: ReadPin,
    ) -> Result<ResolvedBlocks> {
        if let Some(start) = start_height {
            self.check_clamped(&guard, start, guard.lengths().height)?;
        }
        let (begin, end) = Self::resolve_block_range(start_height, count, guard.lengths().height);
        let anchor = end
            .checked_sub(1)
            .map(|height| {
                self.indexer()
                    .vecs()
                    .blocks
                    .blockhash
                    .collect_one_at(height)
                    .data()
            })
            .transpose()?;
        Ok(ResolvedBlocks {
            guard: guard.into_inner(),
            begin,
            end,
            anchor,
        })
    }
}
