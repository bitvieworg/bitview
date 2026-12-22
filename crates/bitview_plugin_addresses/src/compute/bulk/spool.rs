use bitview_primitives::{Height, Sats};

use crate::block::AddrEvent;

/// Contiguous addresses per partition (`2,097,152` -> ~730 partitions on mainnet,
/// 8 MiB direct-indexed `primary` + dense funded slab).
pub(super) const PART_BITS: u32 = 21;
pub(super) const PART_LEN: usize = 1 << PART_BITS;
pub(super) const LOCAL_MASK: u32 = (1 << PART_BITS) - 1;

const TAG_SHIFT: u32 = 30;
const TAG_RECV_SMALL: u32 = 0;
const TAG_SPEND_TINY: u32 = 1;
const TAG_EXT: u32 = 2;
const TAG_BLOCK: u32 = 3;

const EXT_SUBTAG_SHIFT: u32 = 28;
const EXT_SPEND_MED: u32 = 0;
const EXT_SPEND_WIDE: u32 = 1;
const EXT_RECV_WIDE: u32 = 2;
const EXT_OVERWRITE: u32 = 3;

pub(super) enum SpoolRecord {
    Block(usize),
    /// An event of the block's. An address's lie together in the chain's order, its transactions
    /// counted on the first.
    Event {
        local_idx: u32,
        tx_count: u32,
        event: AddrEvent,
    },
}

pub(super) fn encode_block(height: usize, out: &mut Vec<u8>) {
    debug_assert!(height < (1 << TAG_SHIFT));
    let w0 = (TAG_BLOCK << TAG_SHIFT) | (height as u32);
    out.extend_from_slice(&w0.to_le_bytes());
}

#[inline(always)]
fn push_u32s<const N: usize>(out: &mut Vec<u8>, words: [u32; N]) {
    const { assert!(N <= 3) };
    let mut rec = [0u8; 12];
    for (i, word) in words.into_iter().enumerate() {
        rec[i * 4..(i + 1) * 4].copy_from_slice(&word.to_le_bytes());
    }
    out.extend_from_slice(&rec[..N * 4]);
}

#[inline(always)]
fn push_wide(out: &mut Vec<u8>, w0: u32, value: u64, arg: u32, tx_count: u32) {
    let mut rec = [0u8; 20];
    rec[0..4].copy_from_slice(&w0.to_le_bytes());
    rec[4..12].copy_from_slice(&value.to_le_bytes());
    rec[12..16].copy_from_slice(&arg.to_le_bytes());
    rec[16..20].copy_from_slice(&tx_count.to_le_bytes());
    out.extend_from_slice(&rec);
}

pub(super) fn encode_event(local_idx: u32, tx_count: u32, event: AddrEvent, out: &mut Vec<u8>) {
    debug_assert!(local_idx <= LOCAL_MASK);
    let ext = |subtag| (TAG_EXT << TAG_SHIFT) | (subtag << EXT_SUBTAG_SHIFT) | local_idx;
    match event {
        AddrEvent::Receive { value, count } => {
            let value = u64::from(value);
            if count == 1 && tx_count < (1 << 9) && value <= u64::from(u32::MAX) {
                let w0 = (TAG_RECV_SMALL << TAG_SHIFT) | (tx_count << PART_BITS) | local_idx;
                push_u32s(out, [w0, value as u32]);
            } else {
                push_wide(out, ext(EXT_RECV_WIDE), value, count, tx_count);
            }
        }
        AddrEvent::Spend {
            value,
            created,
            same_tx,
        } => {
            let value = u64::from(value);
            let created = (u32::from(created) << 1) | u32::from(same_tx); // one word in every spend record
            if tx_count <= 1 && value < (1 << 19) && created < (1 << 21) {
                let value = value as u32;
                let w0 = (TAG_SPEND_TINY << TAG_SHIFT)
                    | ((value & 0xFF) << 22)
                    | (tx_count << PART_BITS)
                    | local_idx;
                push_u32s(out, [w0, (value >> 8) | (created << 11)]);
            } else if tx_count < (1 << 7) && value <= u64::from(u32::MAX) {
                let w0 = ext(EXT_SPEND_MED) | (tx_count << PART_BITS);
                push_u32s(out, [w0, value as u32, created]);
            } else {
                push_wide(out, ext(EXT_SPEND_WIDE), value, created, tx_count);
            }
        }
        AddrEvent::Overwrite { value, created } => push_wide(
            out,
            ext(EXT_OVERWRITE),
            u64::from(value),
            u32::from(created),
            tx_count,
        ),
    }
}

/// Decodes the next record from `bytes`, returning `(record, bytes_consumed)` or `None` when
/// `bytes` ends mid-record at a chunk boundary.
#[inline]
pub(super) fn decode(bytes: &[u8]) -> Option<(SpoolRecord, usize)> {
    let word = |i: usize| {
        let bytes = bytes.get(i * 4..(i + 1) * 4)?;
        Some(u32::from_le_bytes(bytes.try_into().unwrap()))
    };
    let spend = |value: u64, created: u32| AddrEvent::Spend {
        value: Sats::from(value),
        created: Height::from(created >> 1),
        same_tx: created & 1 == 1,
    };
    let w0 = word(0)?;
    let (tx_count, event, len) = match w0 >> TAG_SHIFT {
        TAG_BLOCK => {
            let height = w0 & ((1 << TAG_SHIFT) - 1);
            return Some((SpoolRecord::Block(height as usize), 4));
        }
        TAG_RECV_SMALL => {
            let value = Sats::from(u64::from(word(1)?));
            let event = AddrEvent::Receive { value, count: 1 };
            ((w0 >> PART_BITS) & 0x1FF, event, 8)
        }
        TAG_SPEND_TINY => {
            let w1 = word(1)?;
            let value = ((w0 >> 22) & 0xFF) | ((w1 & 0x7FF) << 8);
            ((w0 >> PART_BITS) & 1, spend(u64::from(value), w1 >> 11), 8)
        }
        _ => match (w0 >> EXT_SUBTAG_SHIFT) & 3 {
            EXT_SPEND_MED => {
                let event = spend(u64::from(word(1)?), word(2)?);
                ((w0 >> PART_BITS) & 0x7F, event, 12)
            }
            wide => {
                let tx_count = word(4)?;
                let value = u64::from(word(1)?) | (u64::from(word(2)?) << u32::BITS);
                let arg = word(3)?;
                let event = match wide {
                    EXT_RECV_WIDE => AddrEvent::Receive {
                        value: Sats::from(value),
                        count: arg,
                    },
                    EXT_SPEND_WIDE => spend(value, arg),
                    _ => AddrEvent::Overwrite {
                        value: Sats::from(value),
                        created: Height::from(arg),
                    },
                };
                (tx_count, event, 20)
            }
        },
    };
    let local_idx = w0 & LOCAL_MASK;
    Some((SpoolRecord::Event { local_idx, tx_count, event }, len))
}
