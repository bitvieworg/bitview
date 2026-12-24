use bitview_primitives::{Bitcoin, Dollars};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The coins of a URPD on one side of `close`, in profit or in loss. Each coin counts at its exact
/// creation price, as in the series: the buckets' prices are rounded, so a split made from them
/// puts coins created near `close` on the wrong side.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, JsonSchema)]
pub struct UrpdSide {
    /// Their supply, in BTC, the weighted one under a `weight`.
    pub supply: Bitcoin,
    /// Their realized cap in USD: what they were worth when each last moved.
    pub realized_cap: Dollars,
    /// Their unrealized P&L in USD at `close`: zero or more in profit, zero or less in loss.
    pub unrealized_pnl: Dollars,
}
