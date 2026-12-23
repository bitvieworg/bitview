use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use bitview_primitives::{FeeRate, Sats, SigOps, VSize, Weight, every_key_required};

use bitview_primitives::CpfpCluster;
use crate::CpfpEntry;

/// CPFP (Child Pays For Parent) information for a mempool transaction.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(transform = every_key_but_cluster_required)]
pub struct CpfpInfo {
    pub ancestors: Vec<CpfpEntry>,
    /// Best (highest fee rate) descendant, if any.
    pub best_descendant: Option<CpfpEntry>,
    pub descendants: Vec<CpfpEntry>,
    /// Effective fee rate considering CPFP relationships (sat/vB), unrounded.
    /// This is the seed's chunk feerate after lift-merging, i.e. the
    /// rate Core/mempool.space would surface for this tx.
    #[schemars(example = 2.4097646033129902)]
    pub effective_fee_per_vsize: f64,
    /// What to add for this transaction to pay `fastestFee` of `/api/v1/fees/precise` with its
    /// unconfirmed ancestors (sats), 0 when it does: enough for its sender's replacement, which
    /// also pays for the descendants it evicts, or on top of its own size's fee for a child
    /// spending it. Not in mempool.space's answer.
    #[serde(default)]
    pub fee_shortfall: Sats,
    /// BIP-141 sigop cost for the seed tx (witness sigops count as 1,
    /// legacy and P2SH-redeem sigops count as 4), counted from its body:
    /// at most a block's sigop budget.
    pub sigops: SigOps,
    /// Transaction fee (sats).
    pub fee: Sats,
    /// Virtual size of the seed tx (vbytes).
    pub vsize: VSize,
    /// Policy-adjusted virtual size: `max(vsize, sigops * 5)`.
    pub adjusted_vsize: VSize,
    /// Cluster the seed belongs to; omitted when the seed has no ancestors and no descendants
    /// (matches mempool.space).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster: Option<CpfpCluster>,
}

fn every_key_but_cluster_required(schema: &mut Schema) {
    every_key_required(schema);
    if let Some(Value::Array(required)) = schema.ensure_object().get_mut("required") {
        required.retain(|key| key != "cluster");
    }
}

impl CpfpInfo {
    pub fn new(
        ancestors: Vec<CpfpEntry>,
        descendants: Vec<CpfpEntry>,
        fee: Sats,
        weight: Weight,
        sigops: SigOps,
        (cluster, effective_fee_per_vsize): (Option<CpfpCluster>, f64),
        fee_shortfall: Sats,
    ) -> Self {
        let best_descendant = descendants
            .iter()
            .max_by_key(|entry| FeeRate::from((entry.fee, entry.weight)))
            .cloned();
        let vsize = VSize::from(weight);
        Self {
            ancestors,
            best_descendant,
            descendants,
            effective_fee_per_vsize,
            fee_shortfall,
            sigops,
            fee,
            vsize,
            adjusted_vsize: sigops.adjust_vsize(vsize),
            cluster,
        }
    }
}
