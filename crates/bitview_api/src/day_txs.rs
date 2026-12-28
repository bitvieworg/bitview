use bitview_primitives::{Height, Sats, Timestamp, TxIndex};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A UTC day's transactions: totals, a sample and the largest. The coinbases, the miners' own, are
/// in none of it
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct DayTxs {
    /// The day's first block
    pub first: Height,
    /// Its last block: for a day not over, the latest
    pub last: Height,
    /// How many transactions
    #[schemars(example = 495_719)]
    pub count: usize,
    /// Sats they sent at most: all outputs but those to an address the transaction spent from and
    /// `OP_RETURN` ones. Change to a new address counts too, as the chain doesn't tell it from a
    /// payment
    #[schemars(example = 62_269_149_546_192u64)]
    pub sent: Sats,
    /// The same by kind: all four, `token` first, adding up to the day
    pub kinds: Vec<DayTxKindTotal>,
    /// The sample holds one transaction in this many
    #[schemars(example = 124)]
    pub every: usize,
    /// The `every`-th transaction of the day in the chain's order, the one `every` further on, and
    /// so on. `every` grows with a day that isn't over, so only a closed day keeps its rows
    pub sample: DayTxSample,
    /// The 150 whose `sent_least` is largest, largest first, of equals the earlier. Those that sent
    /// all to one address are among them: `all_to_one_address` tells them
    pub largest: Vec<DayTx>,
}

/// What a transaction is, the first of these that fits. `token`: one of its `OP_RETURN` outputs is
/// Runes, Omni, Open Assets, Colu or CoinSpark. `inscription`: it carries an Ordinals inscription.
/// `op_return`: it has an `OP_RETURN` output of another protocol. `plain`: none of these, as
/// `plain_tx_count` counts them.
/// Planned for January 2027: `inscription` splits into `inscription_token` (an inscription that is
/// text with the keys `p` and `tick`, as BRC-20's are) and `inscription_other`, and `inscription`
/// goes away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DayTxKind {
    Token,
    Inscription,
    OpReturn,
    Plain,
}

impl DayTxKind {
    /// In the order that decides.
    pub const ALL: [Self; 4] = [Self::Token, Self::Inscription, Self::OpReturn, Self::Plain];

    /// The first that fits a transaction: whether one of its `OP_RETURN` outputs is a token's, whether it carries an
    /// inscription, and whether it has an `OP_RETURN` output at all.
    pub fn first(token: bool, inscription: bool, op_return: bool) -> Self {
        if token {
            Self::Token
        } else if inscription {
            Self::Inscription
        } else if op_return {
            Self::OpReturn
        } else {
            Self::Plain
        }
    }
}

/// A day's transactions of one kind
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct DayTxKindTotal {
    pub kind: DayTxKind,
    /// How many
    #[schemars(example = 239_057)]
    pub count: usize,
    /// Sats they sent at most: change to a new address counts too
    #[schemars(example = 62_115_773_745_616u64)]
    pub sent: Sats,
}

/// Transactions in columns: each list has an entry for each, in the chain's order
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct DayTxSample {
    /// Its number in the whole chain: `GET /api/tx-index/{index}` gives its ID
    pub tx_index: Vec<TxIndex>,
    pub kind: Vec<DayTxKind>,
    /// Its block's header time, in Unix seconds: it can fall in the day before, or be earlier than
    /// the entry before it
    pub time: Vec<Timestamp>,
    /// Sats it sent at most: change to a new address counts too
    pub sent: Vec<Sats>,
    /// How many different addresses it sent them to, a new one for its change among them. An output
    /// without an address (bare multisig, an unknown script) counts in `sent` and not here, so this
    /// can be 0 beside it
    pub addresses: Vec<usize>,
}

/// One of a day's largest transactions
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct DayTx {
    /// Its number in the whole chain: `GET /api/tx-index/{index}` gives its ID
    pub tx_index: TxIndex,
    pub kind: DayTxKind,
    /// Its block's header time, in Unix seconds: it can fall in the day before
    pub time: Timestamp,
    /// Sats it sent at most: change to a new address counts too
    #[schemars(example = 3_999_999_993_826u64)]
    pub sent: Sats,
    /// A careful low figure for the bitcoin this payment sent to other addresses. What went back to an
    /// address it came from is left out, and so is anything locked in a message (`OP_RETURN`), which
    /// nobody receives. If at most a hundredth of what addresses received came back and two or more
    /// others got something, the largest share is left out too, as it may be the sender's change. It
    /// isn't a guarantee: the chain doesn't say who owns an address, so some of the rest may be the
    /// sender's own. In sats
    #[schemars(example = 3_333_334_747_515u64)]
    pub sent_least: Sats,
    /// Whether one address got everything that didn't come back to one it spent from, and at most a
    /// hundredth of what addresses received did. `sent_least` is then all of `sent`, and the sender may
    /// be moving their own. An output without an address (bare multisig, an unknown script) counts as
    /// one here
    pub all_to_one_address: bool,
    /// How many different addresses it sent them to, a new one for its change among them. An output
    /// without an address (bare multisig, an unknown script) counts in `sent` and not here, so this
    /// can be 0 beside it
    #[schemars(example = 9)]
    pub addresses: usize,
    /// Sats in all it spent: the sum of its inputs
    #[schemars(example = 4_000_000_000_000u64)]
    pub input_value: Sats,
    /// The others of `largest` it spends outputs of, directly. That can be change the other sent back
    /// to itself. Empty for most
    pub spends: Vec<DayTxSpend>,
}

/// What a transaction spends of another
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct DayTxSpend {
    /// The other's number
    pub tx_index: TxIndex,
    /// Sats spent of its outputs
    #[schemars(example = 4_000_000_000_000u64)]
    pub value: Sats,
}
