#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::CpfpClusterTxIndex;

/// One linearized chunk inside a `CpfpCluster`. `txs` follows `CpfpCluster.txs` order (topological);
/// `feerate` is the chunk's in sat/vB, unrounded: what its transactions pay over their weight / 4.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct CpfpClusterChunk {
    pub txs: Vec<CpfpClusterTxIndex>,
    #[cfg_attr(feature = "schemars", schemars(example = 2.4097646033129902))]
    pub feerate: f64,
}
