use bitview_primitives::{Bytes, Bytes32, TxInIndex};
use brk_types::{BlkPosition, SigOps, SigOps32};
use schemars::JsonSchema;
use serde::Serialize;
use vecdb::{Bytes as VecBytes, Error, Formattable, PackedPageValue, Result, UnaryTransform};

const SIGOP_FAST: [u32; 8] = [0, 1, 2, 4, 5, 8, 9, 12];

#[inline]
fn sigop_fast_code(sigop: u32) -> Option<u16> {
    match sigop {
        0 => Some(0),
        1 => Some(1),
        2 => Some(2),
        4 => Some(3),
        5 => Some(4),
        8 => Some(5),
        9 => Some(6),
        12 => Some(7),
        _ => None,
    }
}

/// Co-located hot transaction metadata for `/api/address/*/txs`, `/api/tx/*`, and `/api/block/*/txs`.
///
/// Stored in a single ANS-free [`vecdb::PackedVec`] (`PER_PAGE = 341`), replacing four separate
/// `PcoVec` files (`position`, `first_txin_index`, `tx_size`, `tx_sigop_cost`) using in-block
/// `position == prev_offset + prev_size` prediction and a 2-byte fast record for common txs.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
#[repr(C)]
pub struct TxRow {
    pub position: BlkPosition,
    pub first_txin_index: TxInIndex,
    pub total_size: Bytes32,
    pub total_sigop_cost: SigOps32,
}

impl Default for TxRow {
    fn default() -> Self {
        Self::new(
            BlkPosition::new(0, 0),
            TxInIndex::default(),
            Bytes32::default(),
            SigOps32::default(),
        )
    }
}

impl PartialEq for TxRow {
    fn eq(&self, other: &Self) -> bool {
        self.position.to_bytes() == other.position.to_bytes()
            && self.first_txin_index == other.first_txin_index
            && self.total_size == other.total_size
            && self.total_sigop_cost == other.total_sigop_cost
    }
}

impl Eq for TxRow {}

const _: () = assert!(size_of::<TxRow>() == 24);

impl TxRow {
    #[inline]
    pub(crate) const fn new(
        position: BlkPosition,
        first_txin_index: TxInIndex,
        total_size: Bytes32,
        total_sigop_cost: SigOps32,
    ) -> Self {
        Self {
            position,
            first_txin_index,
            total_size,
            total_sigop_cost,
        }
    }
}

impl Formattable for TxRow {
    fn write_to(&self, buf: &mut Vec<u8>) {
        use std::io::Write;
        let _ = write!(buf, "{self:?}");
    }
}

// SAFETY: `to_bytes` / `from_bytes` serialize all 4 fixed-size fields into exactly 24 bytes
// (`IS_NATIVE_LAYOUT = false`, so no memcpy assumptions on layout).
unsafe impl VecBytes for TxRow {
    type Array = [u8; size_of::<Self>()];

    fn to_bytes(&self) -> Self::Array {
        let mut out = [0u8; 24];
        out[0..8].copy_from_slice(&self.position.to_bytes());
        out[8..16].copy_from_slice(&self.first_txin_index.to_bytes());
        out[16..20].copy_from_slice(&self.total_size.to_bytes());
        out[20..24].copy_from_slice(&self.total_sigop_cost.to_bytes());
        out
    }

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Self::validate_length(bytes)?;
        Ok(Self::new(
            BlkPosition::from_bytes(&bytes[0..8])?,
            TxInIndex::from_bytes(&bytes[8..16])?,
            Bytes32::from_bytes(&bytes[16..20])?,
            SigOps32::from_bytes(&bytes[20..24])?,
        ))
    }
}

impl PackedPageValue for TxRow {
    fn encode_page(values: &[Self], out: &mut Vec<u8>) -> Result<()> {
        let Some(&first) = values.first() else {
            return Ok(());
        };
        out.extend_from_slice(&first.position.to_bytes());
        out.extend_from_slice(&first.first_txin_index.to_bytes());
        write_varint(u64::from(*first.total_size), out);
        write_varint(u64::from(u32::from(first.total_sigop_cost)), out);

        let mut prev = first;
        for &row in &values[1..] {
            let pred_pos = BlkPosition::new(
                prev.position.blk_index(),
                prev.position.offset().wrapping_add(*prev.total_size),
            );
            let pos_changed = row.position.to_bytes() != pred_pos.to_bytes();
            let d_in =
                u64::from(row.first_txin_index).wrapping_sub(u64::from(prev.first_txin_index));
            let size = *row.total_size;
            let sigop = u32::from(row.total_sigop_cost);

            // Fast 2-byte record (bit 0 = 0): same block, size < 2048, d_in in {1, 2},
            // sigop in SIGOP_FAST. Covers ~80% of all mainnet transactions.
            if !pos_changed
                && size < 2048
                && (d_in == 1 || d_in == 2)
                && let Some(sigop_code) = sigop_fast_code(sigop)
            {
                let w: u16 = (((d_in as u16) - 1) << 1) | (sigop_code << 2) | ((size as u16) << 5);
                out.extend_from_slice(&w.to_le_bytes());
            } else {
                // Escape record (bit 0 = 1):
                // bit 7 = pos_changed, bits 4..=6 = d_in_bits (0..6 or 7=varint),
                // bits 1..=3 = sigop_bits (0..6 or 7=varint).
                let d_in_bits: u8 = if d_in < 7 { d_in as u8 } else { 7 };
                let sigop_bits: u8 = if sigop < 7 { sigop as u8 } else { 7 };
                let tag = 1 | ((pos_changed as u8) << 7) | (d_in_bits << 4) | (sigop_bits << 1);
                out.push(tag);
                write_varint(u64::from(size), out);
                if d_in_bits == 7 {
                    write_varint(d_in, out);
                }
                if sigop_bits == 7 {
                    write_varint(u64::from(sigop), out);
                }
                if pos_changed {
                    out.extend_from_slice(&row.position.to_bytes());
                }
            }
            prev = row;
        }
        Ok(())
    }

    fn decode_page_prefix(
        body: &[u8],
        expected_len: usize,
        needed_len: usize,
        dst: &mut Vec<Self>,
    ) -> Result<()> {
        let target = needed_len.min(expected_len);
        if target == 0 {
            return Ok(());
        }
        if body.len() < 16 {
            return Err(Error::WrongLength {
                received: body.len(),
                expected: 16,
            });
        }
        let pos0 = BlkPosition::from_bytes(&body[0..8])?;
        let in0 = TxInIndex::from_bytes(&body[8..16])?;
        let mut cur = &body[16..];
        let size0 = read_varint(&mut cur)? as u32;
        let sigop0 = read_varint(&mut cur)? as u32;
        let mut prev = TxRow::new(pos0, in0, Bytes32::from(size0), SigOps32::from(sigop0));
        dst.reserve(target);
        dst.push(prev);

        for _ in 1..target {
            let (&b0, rest) = cur.split_first().ok_or(Error::WrongLength {
                received: 0,
                expected: 1,
            })?;
            if (b0 & 1) == 0 {
                let (&b1, rest) = rest.split_first().ok_or(Error::WrongLength {
                    received: 1,
                    expected: 2,
                })?;
                cur = rest;
                let w = u16::from_le_bytes([b0, b1]);
                let d_in = u64::from(((w >> 1) & 1) + 1);
                let sigop = SIGOP_FAST[((w >> 2) & 7) as usize];
                let size = u32::from(w >> 5);
                let position = BlkPosition::new(
                    prev.position.blk_index(),
                    prev.position.offset().wrapping_add(*prev.total_size),
                );
                let first_txin_index =
                    TxInIndex::from(u64::from(prev.first_txin_index).wrapping_add(d_in));
                prev = TxRow::new(
                    position,
                    first_txin_index,
                    Bytes32::from(size),
                    SigOps32::from(sigop),
                );
                dst.push(prev);
            } else {
                cur = rest;
                let size = read_varint(&mut cur)? as u32;
                let d_in_bits = (b0 >> 4) & 0x07;
                let d_in = if d_in_bits < 7 {
                    u64::from(d_in_bits)
                } else {
                    read_varint(&mut cur)?
                };
                let sigop_bits = (b0 >> 1) & 0x07;
                let sigop = if sigop_bits < 7 {
                    u32::from(sigop_bits)
                } else {
                    read_varint(&mut cur)? as u32
                };
                let position = if (b0 & 0x80) != 0 {
                    if cur.len() < 8 {
                        return Err(Error::WrongLength {
                            received: cur.len(),
                            expected: 8,
                        });
                    }
                    let p = BlkPosition::from_bytes(&cur[..8])?;
                    cur = &cur[8..];
                    p
                } else {
                    BlkPosition::new(
                        prev.position.blk_index(),
                        prev.position.offset().wrapping_add(*prev.total_size),
                    )
                };
                let first_txin_index =
                    TxInIndex::from(u64::from(prev.first_txin_index).wrapping_add(d_in));
                prev = TxRow::new(
                    position,
                    first_txin_index,
                    Bytes32::from(size),
                    SigOps32::from(sigop),
                );
                dst.push(prev);
            }
        }
        Ok(())
    }
}

// --- LazyVec field projections ---

pub(super) struct TxRowSize;
impl UnaryTransform<TxRow, Bytes> for TxRowSize {
    #[inline]
    fn apply(row: TxRow) -> Bytes {
        Bytes::from(row.total_size)
    }
}

pub(super) struct TxRowSigOps;
impl UnaryTransform<TxRow, SigOps> for TxRowSigOps {
    #[inline]
    fn apply(row: TxRow) -> SigOps {
        SigOps::from(row.total_sigop_cost)
    }
}

pub(super) struct TxRowFirstTxIn;
impl UnaryTransform<TxRow, TxInIndex> for TxRowFirstTxIn {
    #[inline]
    fn apply(row: TxRow) -> TxInIndex {
        row.first_txin_index
    }
}

#[inline]
fn write_varint(mut v: u64, out: &mut Vec<u8>) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

#[inline]
fn read_varint(cur: &mut &[u8]) -> Result<u64> {
    let mut v = 0u64;
    let mut shift = 0u32;
    loop {
        let (&b, rest) = cur.split_first().ok_or(Error::WrongLength {
            received: 0,
            expected: 1,
        })?;
        *cur = rest;
        v |= u64::from(b & 0x7f) << shift;
        if (b & 0x80) == 0 {
            return Ok(v);
        }
        shift += 7;
        if shift >= 64 {
            return Err(Error::Overflow);
        }
    }
}
