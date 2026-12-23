use bitview_primitives::{Bitcoin, BlockHash, Date, Dollars, Height};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{HeightOrDate, MAX_FORMULA_BYTES};

/// A rule over coins, and the block it is asked at.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CoinsSelection {
    /// The rule, true or false for each coin: comparisons over `age`, `paid`, `price` and `block`,
    /// joined by `and`, `or` and parentheses.
    #[serde(rename = "where")]
    #[schemars(
        example = &"age >= 210 and paid > 2 * price",
        example = &"paid > price",
        example = &"age >= 0",
        extend("maxLength" = MAX_FORMULA_BYTES)
    )]
    pub rule: String,

    /// A block height (`840000`) or a UTC day (`YYYY-MM-DD`, its last block). The latest block when
    /// absent.
    #[serde(default)]
    pub at: Option<HeightOrDate>,
}

/// The coins unspent after a block that match a rule, added up. Dollar values are null before the
/// first price (block 74,641, August 2010) and on a chain without prices.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct Coins {
    /// The rule, as asked.
    #[serde(rename = "where")]
    pub rule: String,
    /// The block the rule was asked at.
    pub height: Height,
    pub hash: BlockHash,
    /// UTC date of the block's monotonic timestamp (the running maximum of block times).
    pub date: Date,
    /// Dollar price of a bitcoin at the block.
    pub price: Option<Dollars>,
    /// BTC the matching coins hold.
    pub btc: Bitcoin,
    /// Their part of all unspent bitcoin, in percent.
    pub share_of_all_bitcoin_pct: Option<f64>,
    /// Dollar price when they last moved, averaged by the BTC they hold. Null when none match.
    pub average_paid: Option<Dollars>,
    /// Their value in dollars when each last moved.
    pub cost_usd: Option<Dollars>,
    /// Their value in dollars at the block.
    pub worth_usd: Option<Dollars>,
    /// `worth_usd - cost_usd`: negative for a loss.
    pub profit_usd: Option<Dollars>,
    /// Number of matching unspent outputs.
    pub outputs: u64,
    /// BTC the rule has no answer for, such as where it divides by a price of 0: in none of the sums.
    pub undecided_btc: Bitcoin,
}
