use bitview_cohort::AddressTypeId;
use bitview_distribution::readers::{Batch, BatchColumns};
use bitview_plugin_indexer::overwritten_output;
use bitview_primitives::{AddrTypeId, Count, Height, OutputType, TxIndex, TypeIndex};

use super::{AddrEvent, block_txs};

macro_rules! addr_type_from_output {
    ($(($variant:ident, $field:ident, $length:ident, $index:path, $bytes:path)),+ $(,)?) => {
        const fn addr_type_id(output_type: OutputType) -> Option<AddrTypeId> {
            match output_type {
                $(OutputType::$variant => Some(AddrTypeId::$variant),)+
                _ => None,
            }
        }
    };
}

bitview_primitives::with_address_storage_types!(addr_type_from_output);

// An event's sort key: `[addr_type: 3 | type_index: 32 | position: 29]`. Sorted, each address's
// events lie together in the chain's order. A block's inputs and outputs are far fewer than 2^29.
const POSITION_BITS: u32 = 29;
const POSITION_MASK: u64 = (1 << POSITION_BITS) - 1;
const ADDR_TYPE_SHIFT: u32 = POSITION_BITS + u32::BITS;
const _: () = assert!(AddrTypeId::ALL.len() <= 1 << (u64::BITS - ADDR_TYPE_SHIFT));

/// One address's part in a block.
pub(crate) struct AddrBlockEvents<'a> {
    pub addr_type: AddrTypeId,
    pub type_index: TypeIndex,
    /// The transactions it is in.
    pub tx_count: u32,
    /// The first of them that spends from it.
    pub first_spend: Option<TxIndex>,
    /// In the chain's order: transaction by transaction, each one's inputs before its outputs.
    pub events: &'a [AddrEvent],
}

/// Per-worker reusable buffers for [`for_each_addr_in_block`].
#[derive(Default)]
pub(crate) struct GroupScratch {
    keys: Vec<u64>,
    block: Vec<(TxIndex, AddrEvent)>,
    events: Vec<AddrEvent>,
}

/// Groups one block's address inputs and outputs in ascending `(AddrTypeId, TypeIndex)` order,
/// calling `on_addr` once per active address. Returns the block's `direct_reuse` count (outputs
/// paying an address an input of the same transaction spends from; pay-to-anchor, which has no
/// address type, is left out).
pub(crate) fn for_each_addr_in_block(
    height: usize,
    batch: &Batch<'_>,
    cols: &BatchColumns,
    scratch: &mut GroupScratch,
    mut on_addr: impl FnMut(AddrBlockEvents<'_>),
) -> Count {
    let GroupScratch {
        keys,
        block,
        events,
    } = scratch;
    keys.clear();
    block.clear();
    let mut push = |output_type, type_index: TypeIndex, tx, event| {
        if let Some(addr_type) = addr_type_id(output_type) {
            keys.push(
                ((addr_type as u64) << ADDR_TYPE_SHIFT)
                    | (u64::from(u32::from(type_index)) << POSITION_BITS)
                    | block.len() as u64,
            );
            block.push((tx, event));
        }
    };
    // A duplicate coinbase pays the output it overwrites, the same transaction's, again.
    let mut overwritten = overwritten_output(Height::from(height)).map(|(created, _)| created);
    for (tx, inputs, outputs) in block_txs(height, batch, cols) {
        let types = &cols.input_types[inputs.clone()];
        let indexes = &cols.input_indexes[inputs.clone()];
        let values = &cols.input_values[inputs.clone()];
        let created = &cols.input_heights[inputs];
        for (((&output_type, &type_index), &value), &created) in
            types.iter().zip(indexes).zip(values).zip(created)
        {
            let event = AddrEvent::Spend {
                value,
                created,
                same_tx: false,
            };
            push(output_type, type_index, tx, event);
        }
        let types = &cols.output_types[outputs.clone()];
        let indexes = &cols.output_indexes[outputs.clone()];
        let values = &cols.output_values[outputs];
        for ((&output_type, &type_index), &value) in types.iter().zip(indexes).zip(values) {
            let event = match overwritten.take() {
                Some(created) => AddrEvent::Overwrite { value, created },
                None => AddrEvent::Receive { value, count: 1 },
            };
            push(output_type, type_index, tx, event);
        }
    }
    keys.sort_unstable();

    let mut direct_reuse = 0u64;
    for addr in keys.chunk_by(|a, b| a >> POSITION_BITS == b >> POSITION_BITS) {
        let addr_type = AddrTypeId::ALL[(addr[0] >> ADDR_TYPE_SHIFT) as usize];
        let has_address_type = AddressTypeId::from_output_type(addr_type.output_type()).is_some();
        events.clear();
        let mut tx_count = 0;
        let (mut last_tx, mut first_spend, mut last_spend) = (None, None, None);
        for &key in addr {
            let (tx, mut event) = block[(key & POSITION_MASK) as usize];
            if last_tx != Some(tx) {
                last_tx = Some(tx);
                tx_count += 1;
            }
            if let AddrEvent::Spend { same_tx, .. } = &mut event {
                *same_tx = last_spend == Some(tx);
                first_spend.get_or_insert(tx);
                last_spend = Some(tx);
            } else if has_address_type && last_spend == Some(tx) {
                direct_reuse += 1;
            }
            match (event, events.last_mut()) {
                (
                    AddrEvent::Receive { value, count },
                    Some(AddrEvent::Receive {
                        value: total,
                        count: outputs,
                    }),
                ) => {
                    *total += value;
                    *outputs += count;
                }
                _ => events.push(event),
            }
        }
        on_addr(AddrBlockEvents {
            addr_type,
            type_index: TypeIndex::from((addr[0] >> POSITION_BITS) as u32),
            tx_count,
            first_spend,
            events,
        });
    }
    Count::from(direct_reuse)
}
