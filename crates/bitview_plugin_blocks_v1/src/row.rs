use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

/// The bytes of its block a row keeps: 99.5% of recent coinbases end within them.
pub const START_BYTES: usize = 1136;

/// Everything an extended block row serves that the chain fixes. The largest fields come first, so
/// the layout has no padding (`IntoBytes` refuses it).
#[derive(Debug, Clone, Copy, FromBytes, IntoBytes, Immutable, KnownLayout)]
#[repr(C)]
pub struct BlockV1Row {
    pub difficulty: f64,
    /// Where the block file holds the block, for a coinbase longer than `start`.
    pub position: u64,
    pub total_fees: u64,
    pub reward: u64,
    pub total_inputs: u64,
    pub total_outputs: u64,
    pub utxo_set_size: u64,
    pub total_input_amt: u64,
    /// `*Cents::NAN` on a chain without a price, 0 before the first one.
    pub price_cents: u64,
    /// Milli-sat/vB at `[min, p10, p25, median, p75, p90, max]`; 0 where no transaction pays.
    pub fee_range: [u64; 7],
    /// Sats, at the same percentiles.
    pub fee_percentiles: [u64; 7],
    pub segwit_size: u32,
    pub segwit_weight: u32,
    pub tx_count: u32,
    pub size: u32,
    pub weight: u32,
    pub timestamp: u32,
    pub median_time: u32,
    pub pool_block_number: u32,
    pub coinbase_size: u32,
    pub segwit_txs: u16,
    /// 0 with `pool_block_number` on networks without pools.
    pub pool_slug: u16,
    /// The block's first bytes: its header, transaction count and coinbase; zeros past its end.
    pub start: [u8; START_BYTES],
}
