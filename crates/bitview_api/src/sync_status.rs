use bitview_primitives::{Height, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct SyncStatus {
    /// Height of the last indexed block
    pub indexed_height: Height,
    /// Height of the last computed block (series)
    pub computed_height: Height,
    /// Height of the Bitcoin node's chain tip, as the server last saw it
    pub tip_height: Height,
    /// Number of blocks behind the tip
    pub blocks_behind: Height,
    /// Since when the Bitcoin node answers none of the server's calls (ISO 8601): the time of the
    /// first, once it has waited 5 seconds. Null while it answers. Until it does again, `tip_height`
    /// and `blocks_behind` are as it last gave them
    #[schemars(extend("format" = "date-time"))]
    pub node_silent_since: Option<String>,
    /// Since when the Bitcoin node has had no connection to any other node (ISO 8601), so that no
    /// block reaches it from the network: when the server first found it so. Until it has one again,
    /// blocks may exist that `tip_height` doesn't count. Null while it has one, and if it refuses
    /// `getconnectioncount`. A test chain run on a single node is always without one
    #[schemars(extend("format" = "date-time"))]
    pub node_alone_since: Option<String>,
    /// Human-readable timestamp of the last indexed block (ISO 8601)
    #[schemars(extend("format" = "date-time"))]
    pub last_indexed_at: String,
    /// Unix timestamp of the last indexed block
    pub last_indexed_at_unix: Timestamp,
}
