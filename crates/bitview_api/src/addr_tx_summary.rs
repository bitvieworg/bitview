use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use bitview_primitives::{Height, Timestamp, Txid};

use crate::BlockTxIndex;

/// A confirmed transaction of an address and what it did to the address's balance
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct AddressTxSummary {
    pub txid: Txid,
    /// Height of its block
    pub height: Height,
    /// What the address received less what it spent (sats): negative when it spent more
    #[schemars(example = -961_520)]
    pub value: i64,
    /// Time of its block
    pub time: Timestamp,
    /// Its place in its block, 0 for the coinbase
    pub tx_position: BlockTxIndex,
}
