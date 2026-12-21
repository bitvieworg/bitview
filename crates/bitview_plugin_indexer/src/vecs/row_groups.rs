use bitview_primitives::{Bytes, Bytes32, TxInIndex};
use bitview_primitives::{BlkPosition, OutputType, Sats, SigOps, SigOps32};
use schemars::JsonSchema;
use serde::Serialize;
use vecdb::{Bytes as VecBytes, Error, Formattable, PackedPageValue, Result, UnaryTransform};

const _: () = assert!((OutputType::UnknownScript as u8) < 16);

const POW10: [u64; 9] = [
    1,
    10,
    100,
    1_000,
    10_000,
    100_000,
    1_000_000,
    10_000_000,
    100_000_000,
];

const TAG0_SATS: [u64; 256] = {
    let mut table = [0u64; 256];
    table[0] = 0;
    let mut i = 1usize;
    while i <= 248 {
        let v = i - 1;
        let m = ((v >> 3) + 1) as u64;
        let e = (v & 7) + 1;
        table[i] = m * POW10[e];
        i += 1;
    }
    table[249] = 546;
    table[250] = 330;
    table[251] = 5_000_000_000;
    table[252] = 10_000_000_000;
    table[253] = 50_000_000_000;
    table[254] = 100_000_000_000;
    table[255] = u64::MAX;
    table
};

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

/// Co-located hot input metadata (`value`, `output_type`) for `/api/address/*/txs`,
/// `/api/tx/*`, `/api/block/*/txs`, and compute passes reading spent input values and types.
///
/// Stored in a single ANS-free [`vecdb::PackedVec`] (`PER_PAGE = 512`), replacing two separate
/// `PcoVec` files (`input_value`, `output_type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[repr(C)]
pub struct InputRow {
    pub value: Sats,
    pub output_type: OutputType,
}

impl Default for InputRow {
    fn default() -> Self {
        Self::new(Sats::ZERO, OutputType::UnknownScript)
    }
}

const _: () = assert!(size_of::<InputRow>() == 16);

impl InputRow {
    #[inline]
    pub(crate) const fn new(value: Sats, output_type: OutputType) -> Self {
        Self { value, output_type }
    }
}

impl Formattable for InputRow {
    fn write_to(&self, buf: &mut Vec<u8>) {
        use std::io::Write;
        let _ = write!(buf, "{self:?}");
    }
}

// SAFETY: `Array` has length `size_of::<Self>() == 16`, with fixed-size fields serialized at
// deterministic offsets and trailing padding zeroed (`IS_NATIVE_LAYOUT = false`).
unsafe impl VecBytes for InputRow {
    type Array = [u8; size_of::<Self>()];

    #[inline]
    fn to_bytes(&self) -> Self::Array {
        let mut out = [0u8; 16];
        out[0..8].copy_from_slice(&self.value.to_bytes());
        out[8] = self.output_type as u8;
        out
    }

    #[inline]
    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Self::validate_length(bytes)?;
        Ok(Self::new(
            Sats::from_bytes(&bytes[0..8])?,
            OutputType::from_bytes(&bytes[8..9])?,
        ))
    }
}

impl PackedPageValue for InputRow {
    fn encode_page(values: &[Self], out: &mut Vec<u8>) -> Result<()> {
        let n = values.len();
        if n == 0 {
            return Ok(());
        }

        // Section 1: compact per-page OutputType encoding (0/1/2/4 bits per input).
        let mut palette = [0u8; 4];
        let mut palette_len = 0usize;
        for row in values {
            let t = row.output_type as u8;
            if !palette[..palette_len].contains(&t) {
                if palette_len == 4 {
                    palette_len = 5;
                    break;
                }
                palette[palette_len] = t;
                palette_len += 1;
            }
        }

        match palette_len {
            1 => {
                out.push(palette[0]);
            }
            2 => {
                out.push(0x40 | palette[0]);
                out.push(palette[1]);
                for chunk in values.chunks(8) {
                    let mut mask = 0u8;
                    for (bit, row) in chunk.iter().enumerate() {
                        if (row.output_type as u8) == palette[1] {
                            mask |= 1u8 << bit;
                        }
                    }
                    out.push(mask);
                }
            }
            3 | 4 => {
                out.push(0x80);
                out.extend_from_slice(&palette);
                for chunk in values.chunks(4) {
                    let mut byte = 0u8;
                    for (slot, row) in chunk.iter().enumerate() {
                        let t = row.output_type as u8;
                        let code = if t == palette[0] {
                            0u8
                        } else if t == palette[1] {
                            1u8
                        } else if t == palette[2] {
                            2u8
                        } else {
                            3u8
                        };
                        byte |= code << (slot * 2);
                    }
                    out.push(byte);
                }
            }
            _ => {
                out.push(0xC0);
                for pair in values.chunks(2) {
                    let lo = pair[0].output_type as u8;
                    let hi = pair.get(1).map_or(0, |r| r.output_type as u8);
                    out.push(lo | (hi << 4));
                }
            }
        }

        // Section 2: 2-bit-tagged base-256 StreamVByte values (zero division on decode).
        let tag_start = out.len();
        let tag_bytes = n.div_ceil(4);
        out.resize(tag_start + tag_bytes, 0);

        for (i, row) in values.iter().enumerate() {
            let tag = encode_sats(u64::from(row.value), out);
            out[tag_start + (i >> 2)] |= tag << ((i & 3) * 2);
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
        let (&header, _) = body.split_first().ok_or(Error::WrongLength {
            received: 0,
            expected: 1,
        })?;
        let mode = header >> 6;
        let (type_sec, val_sec) = match mode {
            0 => body.split_at(1),
            1 => {
                let len = 2 + expected_len.div_ceil(8);
                if body.len() < len {
                    return Err(Error::WrongLength {
                        received: body.len(),
                        expected: len,
                    });
                }
                body.split_at(len)
            }
            2 => {
                let len = 5 + expected_len.div_ceil(4);
                if body.len() < len {
                    return Err(Error::WrongLength {
                        received: body.len(),
                        expected: len,
                    });
                }
                body.split_at(len)
            }
            _ => {
                let len = 1 + expected_len.div_ceil(2);
                if body.len() < len {
                    return Err(Error::WrongLength {
                        received: body.len(),
                        expected: len,
                    });
                }
                body.split_at(len)
            }
        };

        let tag_bytes = expected_len.div_ceil(4);
        if val_sec.len() < tag_bytes {
            return Err(Error::WrongLength {
                received: val_sec.len(),
                expected: tag_bytes,
            });
        }
        let (tags, mut data) = val_sec.split_at(tag_bytes);

        dst.reserve(target);
        match mode {
            0 => {
                let ot = OutputType::from_bytes(&[header & 0x0f])?;
                for i in 0..target {
                    let tag = (tags[i >> 2] >> ((i & 3) * 2)) & 3;
                    let value = decode_sats(tag, &mut data)?;
                    dst.push(InputRow::new(Sats::from(value), ot));
                }
            }
            1 => {
                let pal = [
                    OutputType::from_bytes(&[header & 0x0f])?,
                    OutputType::from_bytes(&[type_sec[1]])?,
                ];
                let bits = &type_sec[2..];
                for i in 0..target {
                    let ot = pal[((bits[i >> 3] >> (i & 7)) & 1) as usize];
                    let tag = (tags[i >> 2] >> ((i & 3) * 2)) & 3;
                    let value = decode_sats(tag, &mut data)?;
                    dst.push(InputRow::new(Sats::from(value), ot));
                }
            }
            2 => {
                let pal = [
                    OutputType::from_bytes(&[type_sec[1]])?,
                    OutputType::from_bytes(&[type_sec[2]])?,
                    OutputType::from_bytes(&[type_sec[3]])?,
                    OutputType::from_bytes(&[type_sec[4]])?,
                ];
                let codes = &type_sec[5..];
                for i in 0..target {
                    let ot = pal[((codes[i >> 2] >> ((i & 3) * 2)) & 3) as usize];
                    let tag = (tags[i >> 2] >> ((i & 3) * 2)) & 3;
                    let value = decode_sats(tag, &mut data)?;
                    dst.push(InputRow::new(Sats::from(value), ot));
                }
            }
            _ => {
                let nibs = &type_sec[1..];
                for i in 0..target {
                    let byte = nibs[i >> 1];
                    let raw = if (i & 1) == 0 { byte & 0x0f } else { byte >> 4 };
                    let ot = OutputType::from_bytes(&[raw])?;
                    let tag = (tags[i >> 2] >> ((i & 3) * 2)) & 3;
                    let value = decode_sats(tag, &mut data)?;
                    dst.push(InputRow::new(Sats::from(value), ot));
                }
            }
        }
        Ok(())
    }
}

#[inline]
fn encode_sats(v: u64, out: &mut Vec<u8>) -> u8 {
    match v {
        0 => {
            out.push(0);
            return 0;
        }
        546 => {
            out.push(249);
            return 0;
        }
        330 => {
            out.push(250);
            return 0;
        }
        5_000_000_000 => {
            out.push(251);
            return 0;
        }
        10_000_000_000 => {
            out.push(252);
            return 0;
        }
        50_000_000_000 => {
            out.push(253);
            return 0;
        }
        100_000_000_000 => {
            out.push(254);
            return 0;
        }
        u64::MAX => {
            out.push(255);
            return 0;
        }
        _ => {}
    }

    if v.is_multiple_of(10) {
        let mut d = v / 10;
        let mut e = 1usize;
        while e < 8 && d.is_multiple_of(10) {
            d /= 10;
            e += 1;
        }
        if d <= 31 {
            out.push(((((d as u8) - 1) << 3) | ((e as u8) - 1)) + 1);
            return 0;
        }
        if d <= 4_095 {
            let w: u16 = 0x8000 | ((d as u16) << 3) | ((e as u16) - 1);
            out.extend_from_slice(&w.to_le_bytes());
            return 1;
        }
        if d <= 1_048_575 {
            let w: u32 = 0x0080_0000 | ((d as u32) << 3) | ((e as u32) - 1);
            let b = w.to_le_bytes();
            out.extend_from_slice(&b[..3]);
            return 2;
        }
    }

    if v < 32_768 {
        out.extend_from_slice(&(v as u16).to_le_bytes());
        1
    } else if v < 8_388_608 {
        let b = (v as u32).to_le_bytes();
        out.extend_from_slice(&b[..3]);
        2
    } else if v < u64::from(u32::MAX) {
        out.extend_from_slice(&(v as u32).to_le_bytes());
        3
    } else {
        out.extend_from_slice(&u32::MAX.to_le_bytes());
        out.extend_from_slice(&v.to_le_bytes());
        3
    }
}

#[inline]
fn decode_sats(tag: u8, data: &mut &[u8]) -> Result<u64> {
    match tag {
        0 => {
            let (&b, rest) = data.split_first().ok_or(Error::WrongLength {
                received: 0,
                expected: 1,
            })?;
            *data = rest;
            Ok(TAG0_SATS[b as usize])
        }
        1 => {
            if data.len() < 2 {
                return Err(Error::WrongLength {
                    received: data.len(),
                    expected: 2,
                });
            }
            let w = u16::from_le_bytes([data[0], data[1]]);
            *data = &data[2..];
            if (w & 0x8000) == 0 {
                Ok(u64::from(w))
            } else {
                let d = u64::from((w & 0x7fff) >> 3);
                let e = ((w & 7) + 1) as usize;
                Ok(d * POW10[e])
            }
        }
        2 => {
            if data.len() < 3 {
                return Err(Error::WrongLength {
                    received: data.len(),
                    expected: 3,
                });
            }
            let w = u32::from_le_bytes([data[0], data[1], data[2], 0]);
            *data = &data[3..];
            if (w & 0x0080_0000) == 0 {
                Ok(u64::from(w))
            } else {
                let d = u64::from((w & 0x007f_ffff) >> 3);
                let e = ((w & 7) + 1) as usize;
                Ok(d * POW10[e])
            }
        }
        _ => {
            if data.len() < 4 {
                return Err(Error::WrongLength {
                    received: data.len(),
                    expected: 4,
                });
            }
            let w = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
            *data = &data[4..];
            if w != u32::MAX {
                Ok(u64::from(w))
            } else {
                if data.len() < 8 {
                    return Err(Error::WrongLength {
                        received: data.len(),
                        expected: 8,
                    });
                }
                let v = u64::from_le_bytes([
                    data[0], data[1], data[2], data[3], data[4], data[5], data[6], data[7],
                ]);
                *data = &data[8..];
                Ok(v)
            }
        }
    }
}

pub(super) struct InputRowType;
impl UnaryTransform<InputRow, OutputType> for InputRowType {
    #[inline]
    fn apply(row: InputRow) -> OutputType {
        row.output_type
    }
}

/// Published series projection for `inputs.value`: coinbase inputs are stored as `Sats::MAX`
/// internally and published as `0`.
pub(super) struct InputRowPublishedValue;
impl UnaryTransform<InputRow, Sats> for InputRowPublishedValue {
    #[inline]
    fn apply(row: InputRow) -> Sats {
        if row.value.is_max() {
            Sats::ZERO
        } else {
            row.value
        }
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
