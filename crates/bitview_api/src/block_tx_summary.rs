use bitview_primitives::{Sats, Txid};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One transaction of a block in mempool.space's block summary shape.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct BlockTxSummary {
    pub txid: Txid,
    /// Fee in sats, the coinbase 0
    pub fee: Sats,
    /// Weight / 4, unrounded
    #[schemars(example = 295.5)]
    pub vsize: f64,
    /// Sum of its outputs, in sats
    pub value: Sats,
    /// Effective feerate in sat/vB, unrounded: fee * 4 / weight, or that of its chunk when
    /// relatives in the block change it
    #[schemars(example = 31.052453468697124)]
    pub rate: f64,
    /// mempool.space's transaction flag bits (its `TransactionFlags`)
    #[schemars(example = 1116691501062_u64)]
    pub flags: u64,
}
