use bitview_primitives::{Date, Height, Sats, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The blocks `is_patoshi` marks, likely mined by Satoshi, and which of their coins have moved
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct PatoshiBlocks {
    /// What the list claims and what it doesn't, in a sentence
    pub about: String,
    /// Sats these blocks mined that have never moved: `patoshi_supply` at the latest block
    #[schemars(example = 106_750_249_000_000u64)]
    pub unmoved: Sats,
    /// Sats each block mined, except those in `other_values`
    #[schemars(example = 5_000_000_000u64)]
    pub value: Sats,
    /// The blocks that mined another amount: those with fees, and block 0 at 0, whose 50 BTC can
    /// never be spent
    pub other_values: Vec<PatoshiValue>,
    /// The blocks by UTC day, oldest first; a day without any is left out
    pub days: Vec<PatoshiDay>,
    /// The blocks whose coins have moved, by height
    pub moved: Vec<PatoshiMove>,
    /// The other blocks up to the last marked one, nearly all other miners'
    #[schemars(example = 32_944)]
    pub unmarked_blocks: usize,
    /// How many of those mined coins that have never moved. About 1,100 of them are likely the
    /// pattern's own, which `is_patoshi` leaves out: other miners' are nearer 3,800
    #[schemars(example = 4_929)]
    pub unmarked_unmoved_blocks: usize,
}

/// What one block mined
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct PatoshiValue {
    #[schemars(example = 2_817)]
    pub height: Height,
    /// Sats
    #[schemars(example = 5_201_000_000u64)]
    pub value: Sats,
}

/// One day's blocks
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct PatoshiDay {
    /// UTC day, on the running maximum of block times, as the series by day have it
    pub date: Date,
    /// The day's blocks
    pub heights: Vec<Height>,
}

/// A block whose coins have moved
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct PatoshiMove {
    #[schemars(example = 9)]
    pub height: Height,
    /// Sats
    #[schemars(example = 5_000_000_000u64)]
    pub value: Sats,
    /// The block that spent them
    #[schemars(example = 170)]
    pub moved_height: Height,
    /// That block's header time, in Unix seconds
    pub moved_time: Timestamp,
}
