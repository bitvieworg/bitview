use bitview_primitives::{ByAddrType, TypeIndex};
use bitview_primitives::{Cents, Sats, TxIndex};

use crate::{addr::SHARDS, block::ReceivedSummary};

/// One active address's grouped events in a block, for one shard and address type.
pub struct AddrBlockEntry {
    pub type_index: TypeIndex,
    pub tx_count: u32,
    pub received: Option<ReceivedSummary>,
    pub spend_count: u32,
}

/// One address type's activity in one block, for one shard of its addresses.
#[derive(Default)]
pub struct TypeBlock {
    pub entries: Vec<AddrBlockEntry>,
    /// Spends for each entry in `entries`, concatenated in entry and input order.
    pub spends: Vec<(TxIndex, Sats, Cents)>,
}

/// One block's activity by shard and address type.
pub type ShardBlocks = [ByAddrType<TypeBlock>; SHARDS];
