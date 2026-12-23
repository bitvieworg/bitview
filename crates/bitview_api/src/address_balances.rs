use bitview_primitives::{Bitcoin, BlockHash, Date, Height, Percent};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Every funded address after a block, by balance: each band of balances, and all addresses from
/// its lowest balance up. An address isn't a person: an exchange keeps many people's coins at one,
/// and one person can use many.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct AddressBalances {
    pub height: Height,
    pub hash: BlockHash,
    /// UTC date of the represented block's monotonic timestamp (the running maximum of block
    /// times).
    pub date: Date,
    /// Number of funded addresses.
    pub count: u64,
    /// BTC they hold.
    pub supply: Bitcoin,
    /// The 15 bands, from the lowest balances.
    pub bands: Vec<AddressBalanceBand>,
}

/// The addresses whose balance falls in one band, and those holding its lowest balance or more.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct AddressBalanceBand {
    /// The band's lowest balance, in BTC: 0 for addresses holding only zero-value outputs, then 1
    /// satoshi and each power of ten.
    pub min: Bitcoin,
    /// The next band's lowest balance, which this band's balances stay under, in BTC. The last
    /// band's is the 21M BTC cap.
    pub max: Bitcoin,
    /// The addresses holding `min` up to, not including, `max`.
    pub within: AddressHoldings,
    /// The addresses holding `min` or more.
    pub at_least: AddressHoldings,
}

/// Some of the funded addresses, and what they hold together.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct AddressHoldings {
    /// Number of addresses.
    pub count: u64,
    /// Their part of all funded addresses, in percent. `null` while there is none.
    pub count_share: Option<Percent>,
    /// BTC they hold.
    pub supply: Bitcoin,
    /// Its part of what all addresses hold, in percent. `null` while they hold nothing.
    pub supply_share: Option<Percent>,
}
