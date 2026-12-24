use bitview_primitives::{Dollars, Height, Sats, Timestamp, TxIndex, VSize};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What each of a block's transactions sent, in columns: each list has an entry for each transaction, in block order. The
/// coinbase, the miner's own, has none
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct BlockSent {
    pub height: Height,
    /// The block's header time, in Unix seconds
    pub time: Timestamp,
    /// USD price at the block, null before the first price (block 74,641, August 2010)
    pub price: Option<Dollars>,
    /// Sats its miner got: new coins and fees
    #[schemars(example = 313_500_000)]
    pub reward: Sats,
    /// The coinbase's number in the whole chain, as in the series `first_tx_index`: the first entry's is the next one, and
    /// `GET /api/tx-index/{index}` gives a number's ID
    pub first_tx_index: TxIndex,
    /// Sats paid as fee
    pub fee: Vec<Sats>,
    /// Virtual size, rounded up
    pub vsize: Vec<VSize>,
    /// How many outputs it spends
    pub inputs: Vec<usize>,
    /// Whether it has an `OP_RETURN` output, one that only holds data
    pub op_return: Vec<bool>,
    /// Who got what it sent
    pub to: Vec<SentTo>,
    /// Sats it sent to others: all its outputs but those to an address it spent from and `OP_RETURN` ones. An upper limit,
    /// as change to a new address counts
    pub sent: Vec<Sats>,
    /// The address of its first input, as a number that means something only inside this answer: 0 for the first seen in the
    /// block, 1 for the next.
    /// Its other inputs aren't compared, so two entries with different numbers can still have spent from the same address.
    /// An output without an address has a number of its own
    pub sender: Vec<usize>,
}

/// Who got what a transaction sent, sats burned in an `OP_RETURN` output aside. `others`: some of it went to an address it
/// didn't spend from, which can be its sender's own new one. `itself`: all went back to addresses it spent from. `nobody`:
/// there was nothing but the fee
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SentTo {
    Others,
    Itself,
    Nobody,
}
