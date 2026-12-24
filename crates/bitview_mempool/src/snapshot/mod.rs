pub mod block_stats;
pub mod builder;
pub mod cluster;
pub mod cpfp;
pub mod fees;
mod line;
pub mod partition;
pub mod rebuilder;
pub mod snap_tx;
pub mod tx_index;

use std::{
    hash::Hasher,
    sync::{Arc, OnceLock},
};

pub use block_stats::BlockStats;
use bitview_error::{Error as QueryError, Result};
use bitview_primitives::{FeeRate, TagHasher, Timestamp, Transaction, Txid, VSize, Weight, Weight32};
use bitview_api::{MempoolBlock, MempoolBlockHash};
use builder::TxidIndex;
pub use rebuilder::Rebuilder;
use serde_json::to_vec;
pub use snap_tx::SnapTx;
pub use tx_index::TxIndex;

use crate::{JsonBody, json, stores::tx_store::TxRecord};

#[derive(Default)]
pub struct Snapshot {
    /// Dense per-tx data indexed by `TxIndex`. Each entry carries the
    /// linearized chunk rate plus parent/child adjacency.
    txs: Vec<SnapTx>,
    /// What a request that walks the whole pool reads of each: 24 bytes side by side, where `txs`
    /// has it fetch some 150.
    waiting: Vec<Waiting>,
    /// Block 0's records, in block order: what the next block's template is built from.
    pub(crate) block0: Box<[TxRecord]>,
    /// Every projected block's statistics: block 0's, then the package-aware projection's
    /// ([`partition`]). Empty only for a default snapshot.
    pub(crate) block_stats: Vec<BlockStats>,
    /// Every transaction in the order the projected blocks take it, block by block.
    line: Vec<Box<[TxIndex]>>,
    pub(crate) fees: fees::FeeView,
    /// The rate at which half of the next block's room is taken, from the dearest down, and never
    /// under `min_fee`: that alone when less waits, as any rate the node takes then has a place.
    pub(crate) next_middle: FeeRate,
    /// The node's lowest accepted rate.
    pub(crate) min_fee: FeeRate,
    /// bitcoind's live `incrementalrelayfee`: what a replacement pays on top.
    incremental_fee: FeeRate,
    txid_to_idx: TxidIndex,
    /// Every component's chunks as linearized for this snapshot, and each transaction's chunk:
    /// CPFP answers read them instead of linearizing again.
    chunks: partition::Chunks,
    chunk_of: Vec<u32>,
    /// The blocks served with their transactions: block 0 and the projection's, but a last one
    /// holding more than a block (what's left, mempool.space's catch-all).
    served: Vec<ServedBlock>,
    content_revision: u64,
    /// The node's signed modified fees it ranked by: a rebuild under the same ones reuses it.
    pub(crate) modified_fees: Box<[(Txid, i64)]>,
    /// The served bodies of the fee tiers and every block's stats, serialized by the
    /// first request after publication.
    fees_json: OnceLock<JsonBody>,
    precise_fees_json: OnceLock<JsonBody>,
    blocks_json: OnceLock<JsonBody>,
}

struct Waiting {
    /// Its chunk's.
    rate: FeeRate,
    weight: Weight32,
    vsize: VSize,
    /// When the node first saw it.
    came: Timestamp,
}

impl From<&SnapTx> for Waiting {
    fn from(tx: &SnapTx) -> Self {
        Self {
            rate: tx.chunk_rate,
            weight: tx.weight.into(),
            vsize: tx.vsize,
            came: tx.first_seen,
        }
    }
}

/// In every block's hash, and raised when the rows' shape changes: a client's copy from a server
/// before the change is then replaced whole, never kept or patched.
const ROW_VERSION: u8 = 1;

/// A projected block's bodies and complete identity: also all that diff history retains.
#[derive(Clone)]
pub(crate) struct BlockContent {
    pub hash: MempoolBlockHash,
    pub bodies: Arc<[Arc<Transaction>]>,
}

pub(crate) struct ServedBlock {
    pub content: BlockContent,
    /// The block served whole as JSON, built by the first request.
    pub json: OnceLock<Arc<[u8]>>,
    /// The diff from no copy, shared by all clients whose base is absent from history.
    pub full_diff_json: OnceLock<Arc<[u8]>>,
}

impl Snapshot {
    pub(crate) fn audit_chunk(&self, txid: &Txid) -> u32 {
        self.chunk_of[self.idx_of_txid(txid).expect("block 0 is in the snapshot").as_usize()]
    }

    pub(crate) fn audit_chunk_members(&self, chunk: u32) -> impl Iterator<Item = &SnapTx> + Clone {
        self.chunks.members(chunk as usize).iter().map(move |index| &self.txs[index.as_usize()])
    }
    /// `min_fee` is bitcoind's live `mempoolminfee`, the floor for
    /// every recommended-fee tier.
    /// `blocks`: every projected block, block 0 first, each member at the feerate it was packed
    /// at. Only complete observations become snapshots.
    pub(crate) fn build(
        txs: Vec<SnapTx>,
        blocks: &[Vec<(TxIndex, FeeRate)>],
        txid_to_idx: TxidIndex,
        chunks: partition::Chunks,
        min_fee: FeeRate,
    ) -> Self {
        let chunk_of = chunks.chunk_of(txs.len());
        let block_stats = BlockStats::for_blocks(blocks, &txs);
        let line = blocks
            .iter()
            .map(|block| block.iter().map(|&(index, _)| index).collect())
            .collect();
        let fees = fees::FeeView::new(&block_stats, min_fee);
        let mut taken = Weight::ZERO;
        let next_middle = blocks[0].iter().find_map(|&(index, rate)| {
            taken += txs[index.as_usize()].weight;
            (2 * u64::from(taken) >= u64::from(partition::MAX_WEIGHT)).then_some(rate)
        });
        Self {
            waiting: txs.iter().map(Waiting::from).collect(),
            txs,
            block0: Box::default(),
            block_stats,
            line,
            fees,
            next_middle: next_middle.unwrap_or(FeeRate::ZERO).max(min_fee),
            min_fee,
            incremental_fee: FeeRate::ZERO,
            txid_to_idx,
            chunks,
            chunk_of,
            served: Vec::new(),
            content_revision: 0,
            modified_fees: Box::default(),
            fees_json: OnceLock::new(),
            precise_fees_json: OnceLock::new(),
            blocks_json: OnceLock::new(),
        }
    }

    /// mempool.space's `/api/v1/fees/recommended` body.
    pub(crate) fn fees_json(&self) -> Result<JsonBody> {
        self.ensure_projection()?;
        Ok(self
            .fees_json
            .get_or_init(|| json::body(&self.fees.whole))
            .clone())
    }

    /// mempool.space's `/api/v1/fees/precise` body.
    pub(crate) fn precise_fees_json(&self) -> Result<JsonBody> {
        self.ensure_projection()?;
        Ok(self
            .precise_fees_json
            .get_or_init(|| json::body(&self.fees.precise))
            .clone())
    }

    /// mempool.space's `/api/v1/fees/mempool-blocks` body.
    pub(crate) fn blocks_json(&self) -> Result<JsonBody> {
        self.ensure_projection()?;
        Ok(self
            .blocks_json
            .get_or_init(|| {
                let blocks: Vec<MempoolBlock> =
                    self.block_stats.iter().map(MempoolBlock::from).collect();
                json::body(&blocks)
            })
            .clone())
    }

    /// Freeze the served blocks' bodies (block 0 first), each with its digests, before
    /// publication. Each hash covers the complete public content, not only txids: prevout fills
    /// also change fee/sigop fields, which each body's digest follows.
    pub(crate) fn set_served(
        &mut self,
        blocks: Vec<(Vec<Arc<Transaction>>, Vec<u64>)>,
        revision: u64,
        previous: &[ServedBlock],
    ) {
        debug_assert!(!blocks.is_empty() && blocks.len() <= self.block_stats.len());
        self.served = blocks
            .into_iter()
            .enumerate()
            .map(|(index, (bodies, digests))| {
                let mut hasher = TagHasher::default();
                hasher.write_u8(ROW_VERSION);
                hasher.write_usize(index);
                hasher.write(&to_vec(&self.stats(index)).expect("block stats serialize"));
                for digest in digests {
                    hasher.write_u64(digest);
                }
                let hash = MempoolBlockHash::new(hasher.finish());
                let previous = previous
                    .get(index)
                    .filter(|block| block.content.hash == hash);
                ServedBlock {
                    content: BlockContent {
                        hash,
                        bodies: bodies.into(),
                    },
                    json: previous.map(|block| block.json.clone()).unwrap_or_default(),
                    full_diff_json: previous.map(|block| block.full_diff_json.clone()).unwrap_or_default(),
                }
            })
            .collect();
        self.content_revision = revision;
    }

    pub(crate) fn idx_of_txid(&self, txid: &Txid) -> Option<TxIndex> {
        self.txid_to_idx.get(txid).map(|&index| TxIndex::from(index as usize))
    }

    /// Linearized chunk rate for a live tx. Recomputed each
    /// snapshot, package-aware (CPFP lifts apply), equals `fee/vsize`
    /// for singletons.
    pub(crate) fn chunk_rate_for(&self, txid: &Txid) -> Option<FeeRate> {
        let idx = self.idx_of_txid(txid)?;
        Some(self.txs[idx.as_usize()].chunk_rate)
    }

    /// Block `index`'s statistics, as published with its bodies.
    pub(crate) fn stats(&self, index: usize) -> MempoolBlock {
        MempoolBlock::from(&self.block_stats[index])
    }

    /// Block `index` with its transactions, once a projection is published: `None` past the
    /// projection, and for a last block holding more than a block.
    pub(crate) fn served(&self, index: usize) -> Result<Option<&ServedBlock>> {
        self.ensure_projection()?;
        Ok(self.served.get(index))
    }

    /// Every served block, block 0 first.
    pub(crate) fn served_blocks(&self) -> &[ServedBlock] {
        &self.served
    }

    pub(crate) fn content_revision(&self) -> u64 {
        self.content_revision
    }

    /// A default snapshot is not an observed empty mempool. A real publication
    /// always contains block zero, even when Core selected no transactions.
    pub(crate) fn ensure_projection(&self) -> Result<()> {
        if self.block_stats.is_empty() {
            return Err(QueryError::updating());
        }
        Ok(())
    }
}
