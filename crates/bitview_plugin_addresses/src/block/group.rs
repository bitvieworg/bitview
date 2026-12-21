use bitview_distribution::readers::{Batch, BatchColumns};
use bitview_primitives::{AddrTypeId, Count, TypeIndex};
use bitview_primitives::{OutputType, Sats};

use super::TxCounts;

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

// Packed 55-bit event sort key: `[addr_type: 3 | type_index: 31 | is_input: 1 | ord: 20]`.
// Ascending sort groups identical `(addr_type, type_index)` together, places outputs (`0`) before
// inputs (`1`), and preserves ascending block position (`ord`) within each side.
const ORD_BITS: u32 = 20;
const ORD_LIMIT: usize = 1 << ORD_BITS;
const ORD_MASK: u64 = (1 << ORD_BITS) - 1;
const IS_INPUT_SHIFT: u32 = ORD_BITS;
const IS_INPUT_BIT: u64 = 1u64 << IS_INPUT_SHIFT;
const TYPE_INDEX_SHIFT: u32 = IS_INPUT_SHIFT + 1;
const TYPE_INDEX_BITS: u32 = 31;
const TYPE_INDEX_LIMIT: u32 = 1 << TYPE_INDEX_BITS;
const TYPE_INDEX_MASK: u64 = (1u64 << TYPE_INDEX_BITS) - 1;
const ADDR_TYPE_SHIFT: u32 = TYPE_INDEX_SHIFT + TYPE_INDEX_BITS;
const ADDR_KEY_SHIFT: u32 = TYPE_INDEX_SHIFT;

const _: () = {
    assert!(AddrTypeId::ALL.len() <= (1 << 3));
    assert!(ADDR_TYPE_SHIFT + 3 <= u64::BITS);
};

fn pack_key(addr_type: AddrTypeId, type_index: u32, is_input: bool, ord: usize) -> u64 {
    ((addr_type as u64) << ADDR_TYPE_SHIFT)
        | (u64::from(type_index) << TYPE_INDEX_SHIFT)
        | (u64::from(is_input) << IS_INPUT_SHIFT)
        | (ord as u64)
}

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
    pub tx_index: u32,
    pub value: u64,
    pub creation_height: u32,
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

/// Per-worker reusable buffers for [`for_each_addr_in_block`].
#[derive(Default)]
pub(crate) struct GroupScratch {
    keys: Vec<u64>,
    input_tx: Vec<u32>,
    output_tx: Vec<u32>,
    spends: Vec<BlockInput>,
}

/// Groups one block's address inputs and outputs in ascending `(AddrTypeId, TypeIndex)` order,
/// calling `on_addr` once per active address with its receive summary (`after_spend` included),
/// spends in input order, and combined unique transaction count. Returns the block's
/// `direct_reuse` count (outputs paying an address an input of the same transaction spends from).
pub(crate) fn for_each_addr_in_block(
    height: usize,
    batch: &Batch<'_>,
    cols: &BatchColumns,
    txs: &TxCounts<'_>,
    scratch: &mut GroupScratch,
    mut on_addr: impl FnMut(AddrBlockEvents<'_>),
) -> Count {
    let input_range = batch.block_spends(height);
    let output_range = batch.block_outputs(height);

    let input_values = &cols.input_values[input_range.clone()];
    let input_types = &cols.input_types[input_range.clone()];
    let input_indexes = &cols.input_indexes[input_range.clone()];
    let input_heights = &cols.input_heights[input_range];

    let output_values = &cols.output_values[output_range.clone()];
    let output_types = &cols.output_types[output_range.clone()];
    let output_indexes = &cols.output_indexes[output_range];

    let input_count = input_values.len();
    let output_count = output_values.len();
    assert!(
        input_count <= ORD_LIMIT,
        "block {height} input count {input_count} exceeds {ORD_LIMIT} packed key limit"
    );
    assert!(
        output_count <= ORD_LIMIT,
        "block {height} output count {output_count} exceeds {ORD_LIMIT} packed key limit"
    );

    let GroupScratch {
        keys,
        input_tx,
        output_tx,
        spends,
    } = scratch;
    keys.clear();
    keys.reserve(input_count + output_count);
    input_tx.clear();
    input_tx.reserve(input_count);
    output_tx.clear();
    output_tx.reserve(output_count);

    let mut ti_bits = 0u32;

    // Omit this block's coinbase, including coinbase-only blocks.
    let mut skip = 1usize;
    let mut ord = 0usize;
    for (tx_u32, &count) in (u32::from(txs.first)..).zip(txs.inputs) {
        let mut n = u64::from(count) as usize;
        if skip > 0 {
            let take = skip.min(n);
            skip -= take;
            n -= take;
        }
        if n > 0 {
            let end = ord + n;
            input_tx.resize(end, tx_u32);
            for (i, (&output_type, &type_index)) in input_types[ord..end]
                .iter()
                .zip(&input_indexes[ord..end])
                .enumerate()
            {
                if let Some(at) = addr_type_id(output_type) {
                    let ti = u32::from(type_index);
                    ti_bits |= ti;
                    keys.push(pack_key(at, ti, true, ord + i));
                }
            }
            ord = end;
        }
    }
    debug_assert_eq!(ord, input_count, "incomplete input transaction ranges");

    let mut ord = 0usize;
    for (tx_u32, &count) in (u32::from(txs.first)..).zip(txs.outputs) {
        let n = u64::from(count) as usize;
        if n > 0 {
            let end = ord + n;
            output_tx.resize(end, tx_u32);
            for (i, (&output_type, &type_index)) in output_types[ord..end]
                .iter()
                .zip(&output_indexes[ord..end])
                .enumerate()
            {
                if let Some(at) = addr_type_id(output_type) {
                    let ti = u32::from(type_index);
                    ti_bits |= ti;
                    keys.push(pack_key(at, ti, false, ord + i));
                }
            }
            ord = end;
        }
    }
    debug_assert_eq!(ord, output_count, "incomplete output transaction ranges");

    assert!(
        ti_bits < TYPE_INDEX_LIMIT,
        "block {height} address type index exceeds 31-bit packed key limit"
    );

    keys.sort_unstable();

    let mut direct_reuse = 0u64;
    let mut i = 0usize;
    let len = keys.len();
    while i < len {
        let first = keys[i];
        let addr_key = first >> ADDR_KEY_SHIFT;
        let addr_type = AddrTypeId::ALL[(first >> ADDR_TYPE_SHIFT) as usize];
        let type_index = TypeIndex::from(((first >> TYPE_INDEX_SHIFT) & TYPE_INDEX_MASK) as u32);

        if i + 1 == len || (keys[i + 1] >> ADDR_KEY_SHIFT) != addr_key {
            i += 1;
            let ord = (first & ORD_MASK) as usize;
            if first & IS_INPUT_BIT == 0 {
                let received = ReceivedSummary {
                    total_value: output_values[ord],
                    output_count: 1,
                    after_spend_count: 0,
                    after_spend_value: Sats::ZERO,
                };
                on_addr(AddrBlockEvents {
                    addr_type,
                    type_index,
                    tx_count: 1,
                    received: Some(received),
                    spends: &[],
                });
            } else {
                let single = [BlockInput {
                    tx_index: input_tx[ord],
                    value: u64::from(input_values[ord]),
                    creation_height: u32::from(input_heights[ord]),
                }];
                on_addr(AddrBlockEvents {
                    addr_type,
                    type_index,
                    tx_count: 1,
                    received: None,
                    spends: &single,
                });
            }
            continue;
        }

        let run_start = i;
        i += 2;
        while i < len && (keys[i] >> ADDR_KEY_SHIFT) == addr_key {
            i += 1;
        }
        let run = &keys[run_start..i];

        if run[run.len() - 1] & IS_INPUT_BIT == 0 {
            let first_ord = (first & ORD_MASK) as usize;
            let mut total_value = u64::from(output_values[first_ord]);
            let mut prev_tx = output_tx[first_ord];
            let mut tx_count = 1u32;
            for &k in &run[1..] {
                let ord = (k & ORD_MASK) as usize;
                total_value += u64::from(output_values[ord]);
                let tx = output_tx[ord];
                if tx != prev_tx {
                    tx_count += 1;
                    prev_tx = tx;
                }
            }
            let received = ReceivedSummary {
                total_value: Sats::from(total_value),
                output_count: run.len() as u32,
                after_spend_count: 0,
                after_spend_value: Sats::ZERO,
            };
            on_addr(AddrBlockEvents {
                addr_type,
                type_index,
                tx_count,
                received: Some(received),
                spends: &[],
            });
        } else if first & IS_INPUT_BIT != 0 {
            spends.clear();
            let first_ord = (first & ORD_MASK) as usize;
            let mut prev_tx = input_tx[first_ord];
            let mut tx_count = 1u32;
            spends.push(BlockInput {
                tx_index: prev_tx,
                value: u64::from(input_values[first_ord]),
                creation_height: u32::from(input_heights[first_ord]),
            });
            for &k in &run[1..] {
                let ord = (k & ORD_MASK) as usize;
                let tx = input_tx[ord];
                if tx != prev_tx {
                    tx_count += 1;
                    prev_tx = tx;
                }
                spends.push(BlockInput {
                    tx_index: tx,
                    value: u64::from(input_values[ord]),
                    creation_height: u32::from(input_heights[ord]),
                });
            }
            on_addr(AddrBlockEvents {
                addr_type,
                type_index,
                tx_count,
                received: None,
                spends: spends.as_slice(),
            });
        } else {
            let split = run.partition_point(|&k| k & IS_INPUT_BIT == 0);
            let out_keys = &run[..split];
            let in_keys = &run[split..];

            spends.clear();
            for &k in in_keys {
                let ord = (k & ORD_MASK) as usize;
                spends.push(BlockInput {
                    tx_index: input_tx[ord],
                    value: u64::from(input_values[ord]),
                    creation_height: u32::from(input_heights[ord]),
                });
            }

            let first_spend_tx = spends[0].tx_index;
            let mut total_value = 0u64;
            let mut after_spend_count = 0u32;
            let mut after_spend_value = 0u64;
            let mut in_pos = 0usize;
            let mut tx_count = 0u32;
            let mut last_tx = u64::MAX;
            for &k in out_keys {
                let ord = (k & ORD_MASK) as usize;
                let o_tx = output_tx[ord];
                let o_val = u64::from(output_values[ord]);
                total_value += o_val;
                if o_tx >= first_spend_tx {
                    after_spend_count += 1;
                    after_spend_value += o_val;
                }
                while in_pos < spends.len() && spends[in_pos].tx_index < o_tx {
                    let b = u64::from(spends[in_pos].tx_index);
                    if b != last_tx {
                        tx_count += 1;
                        last_tx = b;
                    }
                    in_pos += 1;
                }
                if in_pos < spends.len() && spends[in_pos].tx_index == o_tx {
                    direct_reuse += 1;
                }
                if u64::from(o_tx) != last_tx {
                    tx_count += 1;
                    last_tx = u64::from(o_tx);
                }
            }
            while in_pos < spends.len() {
                let b = u64::from(spends[in_pos].tx_index);
                if b != last_tx {
                    tx_count += 1;
                    last_tx = b;
                }
                in_pos += 1;
            }

            let received = ReceivedSummary {
                total_value: Sats::from(total_value),
                output_count: out_keys.len() as u32,
                after_spend_count,
                after_spend_value: Sats::from(after_spend_value),
            };
            on_addr(AddrBlockEvents {
                addr_type,
                type_index,
                tx_count,
                received: Some(received),
                spends: spends.as_slice(),
            });
        }
    }

    Count::from(direct_reuse)
}
