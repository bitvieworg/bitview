use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use bitview_primitives::{Sats, Txid, Weight};

/// A transaction in a CPFP relationship.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CpfpEntry {
    pub txid: Txid,
    pub weight: Weight,
    pub fee: Sats,
}
