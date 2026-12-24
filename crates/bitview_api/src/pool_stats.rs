use std::borrow::Cow;

use bitview_primitives::{PoolSlug, Sats};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Mining pool with block statistics for a time period
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct PoolStats {
    /// One-based pool ID, matching mempool.space's `id`
    #[serde(rename = "poolId")]
    #[schemars(example = 111)]
    pub pool_id: u8,

    #[schemars(example = &"Foundry USA")]
    pub name: Cow<'static, str>,

    /// Pool website URL
    #[schemars(example = &"https://foundrydigital.com")]
    pub link: Cow<'static, str>,

    #[serde(rename = "blockCount")]
    #[schemars(example = 42)]
    pub block_count: u64,

    /// Pool ranking by block count (1 = most blocks)
    #[schemars(example = 1)]
    pub rank: u32,

    /// Number of empty (coinbase-only) blocks mined in the time period
    #[serde(rename = "emptyBlocks")]
    #[schemars(example = 0)]
    pub empty_blocks: u64,

    /// URL-friendly pool identifier
    pub slug: PoolSlug,

    /// Mean match rate (percent) of the pool's blocks in the period that this server holds an audit
    /// of; null when it holds none. Blocks without one are left out: audits start when the server
    /// first ran with them, so a period reaching further back averages only the audited part.
    #[serde(rename = "avgMatchRate")]
    pub avg_match_rate: Option<f64>,

    /// Mean of `(fees - expectedFees) / expectedFees` over the same audited blocks (those expecting
    /// fees), a decimal string as mempool.space writes it; null when there are none.
    #[serde(rename = "avgFeeDelta")]
    pub avg_fee_delta: Option<String>,

    /// How many of the pool's blocks in the period this server holds an audit of. Not in
    /// mempool.space's answer, nor are the count and the two sums over them.
    #[serde(rename = "auditedBlocks")]
    #[schemars(example = 601)]
    pub audited_blocks: u32,

    /// How many of the audited blocks left out at least one payment expected in them: `missingTxs` in
    /// a block's audit. It is what one server saw, as the pool may never have received that payment.
    #[serde(rename = "auditedBlocksMissingTxs")]
    #[schemars(example = 42)]
    pub audited_blocks_missing_txs: u32,

    /// What the audited blocks held in fees, in sats. Set against `auditedExpectedFees` it says what
    /// share of the money was missed; `avgFeeDelta` counts a block with few fees as much as one with
    /// many.
    #[serde(rename = "auditedFees")]
    pub audited_fees: Sats,

    /// What this server's node expected the audited blocks to hold in fees when each was found, in sats
    #[serde(rename = "auditedExpectedFees")]
    pub audited_expected_fees: Sats,

    /// Zero-based pool ID, matching mempool.space's `unique_id`
    #[serde(rename = "poolUniqueId")]
    #[schemars(example = 44)]
    pub pool_unique_id: u8,

    /// Pool's share of total blocks (0.0 - 1.0)
    #[schemars(example = 0.30)]
    pub share: f64,
}
