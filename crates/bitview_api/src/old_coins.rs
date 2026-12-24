use bitview_primitives::{Dollars, Height, Sats, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The coins that moved in some blocks after staying still for at least an age, by the block each
/// had last moved in
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct OldCoins {
    /// The first block read
    pub first: Height,
    /// The last block read: for a day not over, the latest
    pub last: Height,
    /// Sats moved, those of every origin
    #[schemars(example = 568_500_000_000u64)]
    pub value: Sats,
    /// How many coins (transaction outputs) that was, those of every origin
    #[schemars(example = 2_319)]
    pub coins: u64,
    /// How many blocks the coins had come in with: above 100, `longest` leaves some out
    #[schemars(example = 1_228)]
    pub origins: usize,
    /// The blocks the coins had come in with, each with those of its coins that moved: oldest
    /// first, 100 at most
    pub longest: Vec<OldCoinsOrigin>,
    /// The one that the most bitcoin moved from, of each month there is any from (the older of
    /// two equals): oldest month first
    pub largest_by_month: Vec<OldCoinsOrigin>,
}

/// The coins that had come in with one block, and moved in the blocks read after staying still for
/// at least the age asked, in whichever payments
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct OldCoinsOrigin {
    /// The block they had last moved in, or were mined in
    pub last_moved_height: Height,
    /// That block's header time, in Unix seconds
    pub last_moved_time: Timestamp,
    /// Sats moved
    #[schemars(example = 5_000_000_000u64)]
    pub value: Sats,
    /// How many coins (transaction outputs) that was
    #[schemars(example = 1)]
    pub coins: u64,
    /// Sats of `value` that had never moved since they were mined: coins straight from that
    /// block's coinbase transaction
    #[schemars(example = 5_000_000_000u64)]
    pub mined: Sats,
    /// US dollars they were worth when they had last moved; null before the first price
    #[schemars(required, example = 0.32)]
    pub worth_then: Option<Dollars>,
    /// US dollars they were worth on moving, each at the price of the block it moved in; null when
    /// one moved before the first price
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
