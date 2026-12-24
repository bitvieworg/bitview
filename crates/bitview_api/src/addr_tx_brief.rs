use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use bitview_primitives::{Address, Height, Timestamp, Txid};

/// One of an address's latest transactions: what it did to the address's balance, and the look-alikes it names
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
    /// The addresses in it that start and end like the one asked for, or like one another of the transactions
    /// names; those like the one asked for first
    pub look_alikes: Vec<AddressLookAlike>,
}

/// An address that starts and ends like another one
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct AddressLookAlike {
    /// The look-alike
    pub address: Address,
    /// The address it looks like
    pub like: Address,
    /// Height of the block of the transaction that names `like`. Absent while that one waits in the mempool, and
    /// when `like` is the address asked for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_height: Option<Height>,
}
