use vecdb::{Bytes, Error as VecdbError, Result as VecdbResult};

/// Maximum serialized coinbase transaction size stored inline inside [`BlockV1Row`].
/// Covers >99% of mainnet blocks (including multi-output pool payouts); larger coinbases set
/// `coinbase_len = 0` and fall back to a batched `.blk` read at query time.
pub(crate) const MAX_INLINE_COINBASE: usize = 1023;

/// Fixed serialized byte width of one [`BlockV1Row`]: 1360 bytes, zero padding.
const BLOCK_V1_ROW_BYTES: usize = 1360;

/// Pre-materialized immutable per-block record holding every field needed to reconstruct
/// `BlockInfoV1` from one `LZ4Vec` read (with trailing zeros in `coinbase_bytes` compressed away).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BlockV1Row {
    pub difficulty_bits: u64,
    pub segwit_size: u64,
    pub segwit_weight: u64,
    pub total_fees: u64,
    pub reward: u64,
    pub total_inputs: u64,
    pub total_outputs: u64,
    pub utxo_set_size: u64,
    pub total_input_amt: u64,
    pub price_bits: u64,
    /// Raw milli-sat/vB `FeeRate` values for `[min, p10, p25, median, p75, p90, max]`
    /// (`u64::MAX` encodes `FeeRate::NAN`).
    pub fee_range: [u64; 7],
    /// Raw `Sats` values for `[min, p10, p25, median, p75, p90, max]`.
    pub fee_percentiles: [u64; 7],
    pub tx_count: u32,
    pub size: u32,
    pub weight: u32,
    pub timestamp: u32,
    pub median_time: u32,
    pub segwit_txs: u32,
    pub pool_block_number: u32,
    /// `0` means the coinbase exceeded [`MAX_INLINE_COINBASE`] and must be read from `.blk`;
    /// `1..=MAX_INLINE_COINBASE` gives the exact inline prefix length in `coinbase_bytes`.
    pub coinbase_len: u16,
    pub pool_slug: u8,
    pub has_pool: u8,
    pub varint_len: u8,
    pub header: [u8; 80],
    pub blockhash: [u8; 32],
    pub coinbase_bytes: [u8; MAX_INLINE_COINBASE],
}

const _: () = assert!(size_of::<BlockV1Row>() == BLOCK_V1_ROW_BYTES);

#[inline]
fn put_u64(out: &mut [u8], pos: &mut usize, val: u64) {
    out[*pos..*pos + 8].copy_from_slice(&val.to_le_bytes());
    *pos += 8;
}

#[inline]
fn put_u32(out: &mut [u8], pos: &mut usize, val: u32) {
    out[*pos..*pos + 4].copy_from_slice(&val.to_le_bytes());
    *pos += 4;
}

#[inline]
fn put_u16(out: &mut [u8], pos: &mut usize, val: u16) {
    out[*pos..*pos + 2].copy_from_slice(&val.to_le_bytes());
    *pos += 2;
}

#[inline]
fn put_u8(out: &mut [u8], pos: &mut usize, val: u8) {
    out[*pos] = val;
    *pos += 1;
}

#[inline]
fn put_slice(out: &mut [u8], pos: &mut usize, src: &[u8]) {
    out[*pos..*pos + src.len()].copy_from_slice(src);
    *pos += src.len();
}

#[inline]
fn take_u64(bytes: &[u8], pos: &mut usize) -> u64 {
    let val = u64::from_le_bytes(bytes[*pos..*pos + 8].try_into().unwrap());
    *pos += 8;
    val
}

#[inline]
fn take_u32(bytes: &[u8], pos: &mut usize) -> u32 {
    let val = u32::from_le_bytes(bytes[*pos..*pos + 4].try_into().unwrap());
    *pos += 4;
    val
}

#[inline]
fn take_u16(bytes: &[u8], pos: &mut usize) -> u16 {
    let val = u16::from_le_bytes(bytes[*pos..*pos + 2].try_into().unwrap());
    *pos += 2;
    val
}

#[inline]
fn take_u8(bytes: &[u8], pos: &mut usize) -> u8 {
    let val = bytes[*pos];
    *pos += 1;
    val
}

#[inline]
fn take_array<const N: usize>(bytes: &[u8], pos: &mut usize) -> [u8; N] {
    let arr: [u8; N] = bytes[*pos..*pos + N].try_into().unwrap();
    *pos += N;
    arr
}

// SAFETY: `Array` is `[u8; BLOCK_V1_ROW_BYTES]` with `BLOCK_V1_ROW_BYTES == size_of::<Self>()`
// asserted above, and `IS_NATIVE_LAYOUT = false`, so vectors always round-trip through
// `to_bytes` / `from_bytes` with explicit little-endian encoding.
unsafe impl Bytes for BlockV1Row {
    type Array = [u8; BLOCK_V1_ROW_BYTES];
    const IS_NATIVE_LAYOUT: bool = false;

    fn to_bytes(&self) -> Self::Array {
        let mut out = [0u8; BLOCK_V1_ROW_BYTES];
        let mut pos = 0;

        put_u64(&mut out, &mut pos, self.difficulty_bits);
        put_u64(&mut out, &mut pos, self.segwit_size);
        put_u64(&mut out, &mut pos, self.segwit_weight);
        put_u64(&mut out, &mut pos, self.total_fees);
        put_u64(&mut out, &mut pos, self.reward);
        put_u64(&mut out, &mut pos, self.total_inputs);
        put_u64(&mut out, &mut pos, self.total_outputs);
        put_u64(&mut out, &mut pos, self.utxo_set_size);
        put_u64(&mut out, &mut pos, self.total_input_amt);
        put_u64(&mut out, &mut pos, self.price_bits);
        for val in self.fee_range {
            put_u64(&mut out, &mut pos, val);
        }
        for val in self.fee_percentiles {
            put_u64(&mut out, &mut pos, val);
        }

        put_u32(&mut out, &mut pos, self.tx_count);
        put_u32(&mut out, &mut pos, self.size);
        put_u32(&mut out, &mut pos, self.weight);
        put_u32(&mut out, &mut pos, self.timestamp);
        put_u32(&mut out, &mut pos, self.median_time);
        put_u32(&mut out, &mut pos, self.segwit_txs);
        put_u32(&mut out, &mut pos, self.pool_block_number);

        put_u16(&mut out, &mut pos, self.coinbase_len);
        put_u8(&mut out, &mut pos, self.pool_slug);
        put_u8(&mut out, &mut pos, self.has_pool);
        put_u8(&mut out, &mut pos, self.varint_len);

        put_slice(&mut out, &mut pos, &self.header);
        put_slice(&mut out, &mut pos, &self.blockhash);
        put_slice(&mut out, &mut pos, &self.coinbase_bytes);

        debug_assert_eq!(pos, BLOCK_V1_ROW_BYTES);
        out
    }

    fn from_bytes(bytes: &[u8]) -> VecdbResult<Self> {
        Self::validate_length(bytes)?;
        let mut pos = 0;

        let difficulty_bits = take_u64(bytes, &mut pos);
        let segwit_size = take_u64(bytes, &mut pos);
        let segwit_weight = take_u64(bytes, &mut pos);
        let total_fees = take_u64(bytes, &mut pos);
        let reward = take_u64(bytes, &mut pos);
        let total_inputs = take_u64(bytes, &mut pos);
        let total_outputs = take_u64(bytes, &mut pos);
        let utxo_set_size = take_u64(bytes, &mut pos);
        let total_input_amt = take_u64(bytes, &mut pos);
        let price_bits = take_u64(bytes, &mut pos);
        let fee_range = std::array::from_fn(|_| take_u64(bytes, &mut pos));
        let fee_percentiles = std::array::from_fn(|_| take_u64(bytes, &mut pos));

        let tx_count = take_u32(bytes, &mut pos);
        let size = take_u32(bytes, &mut pos);
        let weight = take_u32(bytes, &mut pos);
        let timestamp = take_u32(bytes, &mut pos);
        let median_time = take_u32(bytes, &mut pos);
        let segwit_txs = take_u32(bytes, &mut pos);
        let pool_block_number = take_u32(bytes, &mut pos);

        let coinbase_len = take_u16(bytes, &mut pos);
        if usize::from(coinbase_len) > MAX_INLINE_COINBASE {
            return Err(VecdbError::InvalidArgument(
                "coinbase_len exceeds inline buffer",
            ));
        }
        let pool_slug = take_u8(bytes, &mut pos);
        let has_pool = take_u8(bytes, &mut pos);
        let varint_len = take_u8(bytes, &mut pos);

        let header = take_array::<80>(bytes, &mut pos);
        let blockhash = take_array::<32>(bytes, &mut pos);
        let coinbase_bytes = take_array::<MAX_INLINE_COINBASE>(bytes, &mut pos);

        debug_assert_eq!(pos, BLOCK_V1_ROW_BYTES);
        Ok(Self {
            difficulty_bits,
            segwit_size,
            segwit_weight,
            total_fees,
            reward,
            total_inputs,
            total_outputs,
            utxo_set_size,
            total_input_amt,
            price_bits,
            fee_range,
            fee_percentiles,
            tx_count,
            size,
            weight,
            timestamp,
            median_time,
            segwit_txs,
            pool_block_number,
            coinbase_len,
            pool_slug,
            has_pool,
            varint_len,
            header,
            blockhash,
            coinbase_bytes,
        })
    }
}
