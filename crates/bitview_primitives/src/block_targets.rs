/// The chain's target block interval, ten minutes.
pub const TARGET_BLOCK_SECONDS: u64 = 600;
pub const TARGET_BLOCKS_PER_DAY: u64 = 86_400 / TARGET_BLOCK_SECONDS;
pub const TARGET_BLOCKS_PER_DAY_F64: f64 = TARGET_BLOCKS_PER_DAY as f64;
pub const TARGET_BLOCKS_PER_DAY_F32: f32 = TARGET_BLOCKS_PER_DAY as f32;
