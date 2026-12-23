use bitview_primitives::{Dollars, Height, Sats, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The coins that moved in some blocks after staying still for at least an age
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct OldCoins {
    /// The first block read
    pub first: Height,
    /// The last block read: for a day not over, the latest
    pub last: Height,
    /// Sats moved, all payments together
    #[schemars(example = 568_500_000_000u64)]
    pub value: Sats,
    /// How many coins (transaction outputs) that was
    #[schemars(example = 2_319)]
    pub coins: usize,
    /// In how many payments (transactions)
    #[schemars(example = 214)]
    pub payments: usize,
    /// The payments with the oldest coins, oldest first, 100 at most
    pub longest: Vec<OldCoinsPayment>,
    /// The payment that moved the most, for each month a payment's oldest coin last moved in,
    /// oldest month first; a month without one is left out. The largest of all is among them
    pub largest_by_month: Vec<OldCoinsPayment>,
}

/// One payment's coins of at least the age asked: what else it spent isn't counted
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct OldCoinsPayment {
    /// The block it is in
    pub height: Height,
    /// That block's header time, in Unix seconds
    pub time: Timestamp,
    /// Sats in its old coins
    #[schemars(example = 5_000_000_000u64)]
    pub value: Sats,
    /// How many old coins (transaction outputs) it spent
    #[schemars(example = 1)]
    pub coins: usize,
    /// Sats of `value` that had never moved since they were mined: coins straight from a block's
    /// coinbase transaction
    #[schemars(example = 5_000_000_000u64)]
    pub mined: Sats,
    /// The block its oldest coin last moved in, or was mined in
    pub last_moved_height: Height,
    /// That block's header time, in Unix seconds
    pub last_moved_time: Timestamp,
    /// US dollars its old coins were worth when each last moved; null when one of them did before
    /// the first price
    #[schemars(required, example = 0.32)]
    pub worth_then: Option<Dollars>,
    /// US dollars they were worth when it moved them; null before the first price
    #[schemars(required, example = 95_000.0)]
    pub worth: Option<Dollars>,
}

/// The oldest coin that moved on each UTC day, in columns with an entry a day from 1 January 2009
/// on, as the series at `day1` have them; null on a day that moved none
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct OldestCoins {
    /// The block it moved in
    pub height: Vec<Option<Height>>,
    /// The block it had last moved in, or was mined in
    pub last_moved_height: Vec<Option<Height>>,
    /// That block's header time, in Unix seconds
    pub last_moved_time: Vec<Option<Timestamp>>,
    /// Sats it held
    pub value: Vec<Option<Sats>>,
    /// Sats of `value` that had never moved since they were mined: all of it or 0
    pub mined: Vec<Option<Sats>>,
}
