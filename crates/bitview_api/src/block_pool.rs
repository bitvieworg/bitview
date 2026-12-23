use bitview_primitives::PoolSlug;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
#[serde(rename_all = "camelCase")]
pub struct BlockPool {
    /// Zero-based pool ID, matching mempool.space's `unique_id`: no change of name moves it
    #[schemars(example = 44)]
    pub id: u8,

    /// The name the pool went by on the block's day (mempool.space gives today's): match on `id`
    #[schemars(example = &"Foundry USA")]
    pub name: String,

    /// URL-friendly pool identifier
    pub slug: PoolSlug,

    /// This block's ordinal among blocks attributed to this pool
    #[schemars(example = 215_000)]
    pub block_number: u64,

    /// Miner name tags found in coinbase scriptsig
    pub miner_names: Option<Vec<String>>,
}
