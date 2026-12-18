use bitview_primitives::{AddrTypeId, Count, TypeIndex};
use brk_types::{Height, OutputType, Sats, TxIndex};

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

/// Block-level summary of an address's received outputs, without transaction indexes.
#[derive(Clone, Copy, Default)]
pub struct ReceivedSummary {
    pub total_value: Sats,
    pub output_count: u32,
    /// Of those, the outputs paid by the address's first spending transaction of the block or a
    /// later one, which show its key before they arrive, and their value.
    pub after_spend_count: u32,
    pub after_spend_value: Sats,
}

/// One address input within a block, ordered by input position within each address.
#[derive(Clone, Copy)]
pub(crate) struct BlockInput {
    key: u64,
    ord: u32,
    pub tx_index: u32,
    pub value: u64,
    pub creation_height: u32,
}

struct BlockOutput {
    key: u64,
    tx_index: u32,
    value: u64,
}

/// Per-address summary of all receives and spends within one block, shared by Pass 1 bulk
/// spooling and incremental block replay.
pub(crate) struct AddrBlockEvents<'a> {
    pub addr_type: AddrTypeId,
    pub type_index: TypeIndex,
    pub tx_count: u32,
    pub received: Option<ReceivedSummary>,
    pub spends: &'a [BlockInput],
}

fn count_unique_txs<T>(slice: &[T], tx_of: impl Fn(&T) -> u32) -> u32 {
    let mut count = 1u32;
    let mut prev = tx_of(&slice[0]);
    for item in &slice[1..] {
        let tx = tx_of(item);
        if tx != prev {
            count += 1;
            prev = tx;
        }
    }
    count
}

fn count_union_txs(outs: &[BlockOutput], ins: &[BlockInput]) -> u32 {
    let (mut i, mut j) = (0usize, 0usize);
    let mut count = 0u32;
    let mut last = u64::MAX;
    while i < outs.len() && j < ins.len() {
        let a = outs[i].tx_index;
        let b = ins[j].tx_index;
        let next = if a < b {
            i += 1;
            a
        } else if b < a {
            j += 1;
            b
        } else {
            i += 1;
            j += 1;
            a
        };
        if u64::from(next) != last {
            count += 1;
            last = u64::from(next);
        }
    }
    while i < outs.len() {
        let a = outs[i].tx_index;
        i += 1;
        if u64::from(a) != last {
            count += 1;
            last = u64::from(a);
        }
    }
    while j < ins.len() {
        let b = ins[j].tx_index;
        j += 1;
        if u64::from(b) != last {
            count += 1;
            last = u64::from(b);
        }
    }
    count
}

/// Groups one block's address inputs and outputs in ascending `(AddrTypeId, TypeIndex)` order,
/// calling `on_addr` once per active address with its receive summary (`after_spend` included),
/// spends in input order, and combined unique transaction count. Returns the block's
/// `direct_reuse` count (outputs paying an address an input of the same transaction spends from).
#[allow(clippy::too_many_arguments)]
pub(crate) fn for_each_addr_in_block(
    input_txs: impl Iterator<Item = TxIndex>,
    input_values: &[Sats],
    input_types: &[OutputType],
    input_indexes: &[TypeIndex],
    input_heights: &[Height],
    output_txs: impl Iterator<Item = TxIndex>,
    output_values: &[Sats],
    output_types: &[OutputType],
    output_indexes: &[TypeIndex],
    mut on_addr: impl FnMut(AddrBlockEvents<'_>),
) -> Count {
    let input_count = input_values.len();
    debug_assert_eq!(input_types.len(), input_count);
    debug_assert_eq!(input_indexes.len(), input_count);
    debug_assert_eq!(input_heights.len(), input_count);
    let input_types = &input_types[..input_count];
    let input_indexes = &input_indexes[..input_count];
    let input_heights = &input_heights[..input_count];

    let mut block_inputs = Vec::with_capacity(input_count);
    let mut processed_inputs = 0usize;
    for (ord, tx_index) in input_txs.enumerate() {
        processed_inputs = ord + 1;
        let Some(at) = addr_type_id(input_types[ord]) else {
            continue;
        };
        let ti = u32::from(input_indexes[ord]);
        block_inputs.push(BlockInput {
            key: ((at as u64) << 32) | u64::from(ti),
            ord: ord as u32,
            tx_index: u32::from(tx_index),
            value: u64::from(input_values[ord]),
            creation_height: u32::from(input_heights[ord]),
        });
    }
    debug_assert_eq!(
        processed_inputs, input_count,
        "incomplete input transaction ranges"
    );

    let output_count = output_values.len();
    debug_assert_eq!(output_types.len(), output_count);
    debug_assert_eq!(output_indexes.len(), output_count);
    let output_types = &output_types[..output_count];
    let output_indexes = &output_indexes[..output_count];

    let mut block_outputs = Vec::with_capacity(output_count);
    let mut processed_outputs = 0usize;
    for (ord, tx_index) in output_txs.enumerate() {
        processed_outputs = ord + 1;
        let Some(at) = addr_type_id(output_types[ord]) else {
            continue;
        };
        let ti = u32::from(output_indexes[ord]);
        block_outputs.push(BlockOutput {
            key: ((at as u64) << 32) | u64::from(ti),
            tx_index: u32::from(tx_index),
            value: u64::from(output_values[ord]),
        });
    }
    debug_assert_eq!(
        processed_outputs, output_count,
        "incomplete output transaction ranges"
    );

    block_inputs.sort_unstable_by_key(|x| (x.key, x.ord));
    block_outputs.sort_unstable_by_key(|x| (x.key, x.tx_index));

    let mut direct_reuse = 0u64;
    let (mut oi, mut ii) = (0usize, 0usize);
    while oi < block_outputs.len() || ii < block_inputs.len() {
        let next_out_key = block_outputs.get(oi).map_or(u64::MAX, |x| x.key);
        let next_in_key = block_inputs.get(ii).map_or(u64::MAX, |x| x.key);
        let key = next_out_key.min(next_in_key);
        let addr_type = AddrTypeId::ALL[(key >> 32) as usize];
        let type_index = TypeIndex::from(key as u32);

        let (tx_count, received, spends) = if next_out_key == key && next_in_key == key {
            let o_start = oi;
            while oi < block_outputs.len() && block_outputs[oi].key == key {
                oi += 1;
            }
            let i_start = ii;
            while ii < block_inputs.len() && block_inputs[ii].key == key {
                ii += 1;
            }
            let outs = &block_outputs[o_start..oi];
            let ins = &block_inputs[i_start..ii];
            let tx_count = count_union_txs(outs, ins);
            let first_spend_tx = ins[0].tx_index;
            let mut total_value = 0u64;
            let mut after_spend_count = 0u32;
            let mut after_spend_value = 0u64;
            let mut in_pos = 0usize;
            for o in outs {
                total_value += o.value;
                if o.tx_index >= first_spend_tx {
                    after_spend_count += 1;
                    after_spend_value += o.value;
                }
                while in_pos < ins.len() && ins[in_pos].tx_index < o.tx_index {
                    in_pos += 1;
                }
                if in_pos < ins.len() && ins[in_pos].tx_index == o.tx_index {
                    direct_reuse += 1;
                }
            }
            let summary = ReceivedSummary {
                total_value: Sats::from(total_value),
                output_count: outs.len() as u32,
                after_spend_count,
                after_spend_value: Sats::from(after_spend_value),
            };
            (tx_count, Some(summary), ins)
        } else if next_out_key == key {
            let o_start = oi;
            while oi < block_outputs.len() && block_outputs[oi].key == key {
                oi += 1;
            }
            let outs = &block_outputs[o_start..oi];
            let total_value: u64 = outs.iter().map(|o| o.value).sum();
            let tx_count = count_unique_txs(outs, |o| o.tx_index);
            let summary = ReceivedSummary {
                total_value: Sats::from(total_value),
                output_count: outs.len() as u32,
                after_spend_count: 0,
                after_spend_value: Sats::ZERO,
            };
            (tx_count, Some(summary), &[][..])
        } else {
            let i_start = ii;
            while ii < block_inputs.len() && block_inputs[ii].key == key {
                ii += 1;
            }
            let ins = &block_inputs[i_start..ii];
            let tx_count = count_unique_txs(ins, |x| x.tx_index);
            (tx_count, None, ins)
        };

        on_addr(AddrBlockEvents {
            addr_type,
            type_index,
            tx_count,
            received,
            spends,
        });
    }

    Count::from(direct_reuse)
}
