use bitview_primitives::{Dollars, Height, Sats, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One time bucket of blocks.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
#[serde(rename_all = "camelCase")]
pub struct BlockFeesEntry {
    /// Average block height in this bucket
    #[schemars(example = 890621)]
    pub avg_height: Height,
    /// Average block timestamp in this bucket
    #[schemars(example = 1743631892)]
    pub timestamp: Timestamp,
    /// Mean fees per block in this bucket, rounded half up (sats)
    #[schemars(example = 3215861)]
    pub avg_fees: Sats,
    /// Mean BTC/USD spot price over the bucket's blocks (the price, not the fees in USD); null before the
    /// first price (block 74,641, August 2010)
    #[serde(rename = "USD")]
    #[schemars(example = 84342.12)]
    pub usd: Option<Dollars>,
}
