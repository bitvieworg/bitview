use bitview_primitives::Date;
use bitview_primitives::{Bitcoin, BlockHash, Height};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The UTXO set after a block, grouped by the height of the block that created each output, or by
/// that block's period when read at an `index`.
///
/// The set excludes `OP_RETURN` outputs and the genesis coinbase, which are unspendable, and the
/// coinbases of blocks 91812 and 91722 once duplicates at 91842 and 91880 overwrite them; it
/// includes zero-value outputs. The set after block `first - 1` plus a diff's `created` minus its
/// `spent` gives the set after block `last`; rounding each supply to 8 decimals keeps it exact.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UtxoSet {
    pub height: Height,
    pub hash: BlockHash,
    /// UTC date of the represented block's monotonic timestamp (the running maximum of block
    /// times).
    pub date: Date,
    /// Number of unspent outputs.
    pub count: u64,
    /// BTC held by the unspent outputs.
    pub supply: Bitcoin,
    /// Unspent outputs by creation height: entry `i` is what remains of block `i`'s outputs. Read
    /// at an `index`, by creation period: entry `i` is what remains of period `i`'s.
    pub origins: UtxoOrigins,
}

/// Columnar unspent amounts by creation height, or by creation period.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct UtxoOrigins {
    /// First day of each creation period, UTC, as the series at that index are dated. Read at an `index` of a day or
    /// longer alone: an epoch is its place in the lists, from 0, and so is a block; a shorter period starts its place
    /// times its length after 2009-01-01T00:00:00Z.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<Vec<Date>>,
    /// Number of unspent outputs per creation height or period.
    pub count: Vec<u64>,
    /// BTC held by the unspent outputs per creation height or period.
    pub supply: Vec<Bitcoin>,
}

/// What blocks `first` through `last` changed in the UTXO set.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UtxoSetDiff {
    /// First block of the diff; it applies to the set after block `first - 1` (the empty set for
    /// block 0).
    pub first: Height,
    /// Last block of the diff, described by `hash` and `date`.
    pub last: Height,
    /// Hash of block `last`.
    pub hash: BlockHash,
    /// UTC date of block `last`'s monotonic timestamp.
    pub date: Date,
    /// Outputs created, one row per block, including those spent again within the range (which
    /// `spent` lists too).
    pub created: UtxoChanges,
    /// Outputs removed, one row per creation height in ascending order: spent outputs, plus the
    /// coinbase outputs of blocks 91812 and 91722, which duplicates at 91842 and 91880 overwrote.
    pub spent: UtxoChanges,
}

/// Columnar counts and supplies by creation height.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct UtxoChanges {
    /// Creation height of each row.
    pub height: Vec<Height>,
    /// Number of outputs in each row.
    pub count: Vec<u64>,
    /// BTC held by the outputs in each row.
    pub supply: Vec<Bitcoin>,
}
