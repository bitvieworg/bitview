use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{BlockExtras, BlockInfo};

/// Block information with extras, matching mempool.space /api/v1/blocks
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct BlockInfoV1 {
    #[serde(flatten)]
    pub info: BlockInfo,

    /// Whether this block has been replaced by a longer chain
    #[serde(default)]
    pub stale: bool,

    pub extras: BlockExtras,
}
