use bitview_cohort::SpendableType;
use bitview_primitives::{Bitcoin, BlockHash, Date, Height};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where the coins spent in blocks `first` through `last` went: which types of output they were spent from and which they were paid to, the same type included, in BTC.
///
/// A payment of several types of input doesn't say which of them paid which output: what each type gives is shared among
/// all that the payment pays, in proportion.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UtxoSetFlows {
    pub first: Height,
    /// Last block, described by `hash` and `date`.
    pub last: Height,
    pub hash: BlockHash,
    /// UTC date of block `last`'s monotonic timestamp.
    pub date: Date,
    /// By the type spent.
    pub from: SpendableType<TypeFlows>,
    /// What miners were paid, new coins and fees, by the type they took it in.
    pub coinbase: PaidByType,
}

/// Where the coins of one type went: `spent` is `returned`, `fees` and all of `to` together.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TypeFlows {
    /// All that was spent of the type: its `*_transfer_volume`.
    pub spent: Bitcoin,
    /// What went back to an address it was spent from, in the same payment. Change to a new address can't be told from a
    /// payment, so it is in `to`.
    pub returned: Bitcoin,
    /// What was paid to miners as fees.
    pub fees: Bitcoin,
    /// The rest, by the type it was paid to, the same one included.
    pub to: PaidByType,
}

/// Bitcoin paid into outputs of each type.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct PaidByType {
    #[serde(flatten)]
    pub spendable: SpendableType<Bitcoin>,
    /// Paid into `OP_RETURN` outputs, which nobody can spend.
    pub op_return: Bitcoin,
}
