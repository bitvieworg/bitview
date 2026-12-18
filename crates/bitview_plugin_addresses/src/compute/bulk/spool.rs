use brk_types::Sats;

use crate::block::ReceivedSummary;

/// Contiguous addresses per partition (`2,097,152` -> ~730 partitions on mainnet,
/// average `FundedTable` ~3.6 MiB + 8 MiB `empty_primary`).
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
const EXT_RECV_AFTER_SPEND_BIT: u32 = 1 << 27;

pub(super) enum SpoolEvent {
    Block(usize),
    Receive {
        local_idx: u32,
        tx_count: u32,
        summary: ReceivedSummary,
    },
    Spend {
        local_idx: u32,
        tx_count: u32,
        value: Sats,
        creation_height: usize,
    },
}

pub(super) fn encode_block(height: usize, out: &mut Vec<u8>) {
    debug_assert!(height < (1 << TAG_SHIFT));
    let w0 = (TAG_BLOCK << TAG_SHIFT) | (height as u32);
    out.extend_from_slice(&w0.to_le_bytes());
}

pub(super) fn encode_recv(
    local_idx: u32,
    summary: &ReceivedSummary,
    tx_count: u32,
    out: &mut Vec<u8>,
) {
    debug_assert!(local_idx <= LOCAL_MASK);
    let total_value = u64::from(summary.total_value);
    if summary.output_count == 1
        && summary.after_spend_count == 0
        && tx_count < (1 << 9)
        && total_value <= u64::from(u32::MAX)
    {
        let w0 = (TAG_RECV_SMALL << TAG_SHIFT) | (tx_count << PART_BITS) | local_idx;
        let mut rec = [0u8; 8];
        rec[0..4].copy_from_slice(&w0.to_le_bytes());
        rec[4..8].copy_from_slice(&(total_value as u32).to_le_bytes());
        out.extend_from_slice(&rec);
    } else {
        let has_after = summary.after_spend_count != 0;
        let w0 = (TAG_EXT << TAG_SHIFT)
            | (EXT_RECV_WIDE << EXT_SUBTAG_SHIFT)
            | (if has_after { EXT_RECV_AFTER_SPEND_BIT } else { 0 })
            | local_idx;
        let mut rec = [0u8; 20];
        rec[0..4].copy_from_slice(&w0.to_le_bytes());
        rec[4..12].copy_from_slice(&total_value.to_le_bytes());
        rec[12..16].copy_from_slice(&summary.output_count.to_le_bytes());
        rec[16..20].copy_from_slice(&tx_count.to_le_bytes());
        out.extend_from_slice(&rec);
        if has_after {
            let mut extra = [0u8; 12];
            extra[0..4].copy_from_slice(&summary.after_spend_count.to_le_bytes());
            extra[4..12].copy_from_slice(&u64::from(summary.after_spend_value).to_le_bytes());
            out.extend_from_slice(&extra);
        }
    }
}

pub(super) fn encode_spend(
    local_idx: u32,
    value: u64,
    creation_height: u32,
    tx_count: u32,
    out: &mut Vec<u8>,
) {
    debug_assert!(local_idx <= LOCAL_MASK);
    if tx_count <= 1 && value < (1 << 20) && creation_height < (1 << 20) {
        let val = value as u32;
        let w0 = (TAG_SPEND_TINY << TAG_SHIFT)
            | ((val & 0xFF) << 22)
            | (tx_count << PART_BITS)
            | local_idx;
        let w1 = (val >> 8) | (creation_height << 12);
        let mut rec = [0u8; 8];
        rec[0..4].copy_from_slice(&w0.to_le_bytes());
        rec[4..8].copy_from_slice(&w1.to_le_bytes());
        out.extend_from_slice(&rec);
    } else if tx_count < (1 << 7) && value <= u64::from(u32::MAX) {
        let w0 = (TAG_EXT << TAG_SHIFT)
            | (EXT_SPEND_MED << EXT_SUBTAG_SHIFT)
            | (tx_count << PART_BITS)
            | local_idx;
        let mut rec = [0u8; 12];
        rec[0..4].copy_from_slice(&w0.to_le_bytes());
        rec[4..8].copy_from_slice(&(value as u32).to_le_bytes());
        rec[8..12].copy_from_slice(&creation_height.to_le_bytes());
        out.extend_from_slice(&rec);
    } else {
        let w0 = (TAG_EXT << TAG_SHIFT) | (EXT_SPEND_WIDE << EXT_SUBTAG_SHIFT) | local_idx;
        let mut rec = [0u8; 20];
        rec[0..4].copy_from_slice(&w0.to_le_bytes());
        rec[4..12].copy_from_slice(&value.to_le_bytes());
        rec[12..16].copy_from_slice(&creation_height.to_le_bytes());
        rec[16..20].copy_from_slice(&tx_count.to_le_bytes());
        out.extend_from_slice(&rec);
    }
}

/// Decodes the next event from `bytes`, returning `(event, bytes_consumed)` or `None` when
/// `bytes` ends mid-record at a chunk boundary.
pub(super) fn decode(bytes: &[u8]) -> Option<(SpoolEvent, usize)> {
    if bytes.len() < 4 {
        return None;
    }
    let w0 = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    let local_idx = w0 & LOCAL_MASK;
    match w0 >> TAG_SHIFT {
        TAG_BLOCK => Some((SpoolEvent::Block((w0 & ((1 << TAG_SHIFT) - 1)) as usize), 4)),
        TAG_RECV_SMALL => {
            if bytes.len() < 8 {
                return None;
            }
            let tx_count = (w0 >> PART_BITS) & 0x1FF;
            let value = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
            let summary = ReceivedSummary {
                total_value: Sats::from(u64::from(value)),
                output_count: 1,
                after_spend_count: 0,
                after_spend_value: Sats::ZERO,
            };
            Some((
                SpoolEvent::Receive {
                    local_idx,
                    tx_count,
                    summary,
                },
                8,
            ))
        }
        TAG_SPEND_TINY => {
            if bytes.len() < 8 {
                return None;
            }
            let tx_count = (w0 >> PART_BITS) & 1;
            let val_lo = (w0 >> 22) & 0xFF;
            let w1 = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
            let value = Sats::from(u64::from(val_lo | ((w1 & 0xFFF) << 8)));
            let creation_height = (w1 >> 12) as usize;
            Some((
                SpoolEvent::Spend {
                    local_idx,
                    tx_count,
                    value,
                    creation_height,
                },
                8,
            ))
        }
        TAG_EXT => match (w0 >> EXT_SUBTAG_SHIFT) & 3 {
            EXT_SPEND_MED => {
                if bytes.len() < 12 {
                    return None;
                }
                let tx_count = (w0 >> PART_BITS) & 0x7F;
                let value = Sats::from(u64::from(u32::from_le_bytes(
                    bytes[4..8].try_into().unwrap(),
                )));
                let creation_height =
                    u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
                Some((
                    SpoolEvent::Spend {
                        local_idx,
                        tx_count,
                        value,
                        creation_height,
                    },
                    12,
                ))
            }
            EXT_SPEND_WIDE => {
                if bytes.len() < 20 {
                    return None;
                }
                let value = Sats::from(u64::from_le_bytes(bytes[4..12].try_into().unwrap()));
                let creation_height =
                    u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
                let tx_count = u32::from_le_bytes(bytes[16..20].try_into().unwrap());
                Some((
                    SpoolEvent::Spend {
                        local_idx,
                        tx_count,
                        value,
                        creation_height,
                    },
                    20,
                ))
            }
            EXT_RECV_WIDE => {
                let has_after = w0 & EXT_RECV_AFTER_SPEND_BIT != 0;
                let rec_len = if has_after { 32 } else { 20 };
                if bytes.len() < rec_len {
                    return None;
                }
                let total_value =
                    Sats::from(u64::from_le_bytes(bytes[4..12].try_into().unwrap()));
                let output_count = u32::from_le_bytes(bytes[12..16].try_into().unwrap());
                let tx_count = u32::from_le_bytes(bytes[16..20].try_into().unwrap());
                let (after_spend_count, after_spend_value) = if has_after {
                    (
                        u32::from_le_bytes(bytes[20..24].try_into().unwrap()),
                        Sats::from(u64::from_le_bytes(bytes[24..32].try_into().unwrap())),
                    )
                } else {
                    (0, Sats::ZERO)
                };
                let summary = ReceivedSummary {
                    total_value,
                    output_count,
                    after_spend_count,
                    after_spend_value,
                };
                Some((
                    SpoolEvent::Receive {
                        local_idx,
                        tx_count,
                        summary,
                    },
                    rec_len,
                ))
            }
            other => unreachable!("invalid extended spool subtag {other}"),
        },
        _ => unreachable!(),
    }
}
