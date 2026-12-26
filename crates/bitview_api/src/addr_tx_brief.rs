use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use bitview_primitives::{Address, Height, Timestamp, Txid};

/// One of an address's latest transactions: what it did to the address's balance, and the addresses in it that look like others
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct AddressTxBrief {
    pub txid: Txid,
    /// Height of its block. Absent while it waits in the mempool
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<Height>,
    /// Time of its block. Absent while it waits in the mempool
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<Timestamp>,
    /// What the address received less what it spent (sats): negative when it spent more. Absent while what a
    /// waiting transaction spends is still being looked up
    #[schemars(example = -961_520)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    /// `true` when the address only paid itself: every coin the transaction spends and every amount it pays is the
    /// address's own, those of 0 sats aside. It has less by the fee alone, which is `-value`. Absent otherwise
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub paid_itself: bool,
    /// Addresses in it that start and end like the one asked for, or like an address in another of these
    /// transactions. Those like the one asked for come first
    pub look_alikes: Vec<AddressLookAlike>,
}

/// An address that starts and ends like another one: which of the two is genuine isn't known
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct AddressLookAlike {
    /// The address in this transaction
    pub address: Address,
    /// The address it looks like
    pub like: Address,
    /// Height of the block of the oldest of these transactions that names `like`. Absent while that one waits in
    /// the mempool, and when `like` is the address asked for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_height: Option<Height>,
}
