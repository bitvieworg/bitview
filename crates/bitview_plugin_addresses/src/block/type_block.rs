use bitview_primitives::{ByAddrType, TxIndex, TypeIndex};

use crate::{addr::SHARDS, block::AddrEvent};

/// One active address's part in a block, for one shard and address type.
pub struct AddrBlockEntry {
    pub type_index: TypeIndex,
    pub tx_count: u32,
    pub first_spend: Option<TxIndex>,
    pub event_count: u32,
}

/// One address type's activity in one block, for one shard of its addresses.
#[derive(Default)]
pub struct TypeBlock {
    pub entries: Vec<AddrBlockEntry>,
    /// Each entry's events, one entry after the other.
    pub(crate) events: Vec<AddrEvent>,
}

/// One block's activity by shard and address type.
pub type ShardBlocks = [ByAddrType<TypeBlock>; SHARDS];
