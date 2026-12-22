use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use bitview_primitives::{Sats, Transaction, Txid, VSize};

/// An unconfirmed transaction in esplora's light shape, as `/api/mempool/recent` and the projected
/// mempool blocks list them: the whole body is at `GET /api/tx/{txid}`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MempoolTxSummary {
    pub txid: Txid,
    /// Transaction fee (sats)
    pub fee: Sats,
    /// Virtual size (vbytes)
    pub vsize: VSize,
    /// Total value (sats): of the inputs (outputs plus `fee`) in `/api/mempool/recent`, of the
    /// outputs in projected mempool blocks, as mempool.space lists each
    pub value: Sats,
}

impl MempoolTxSummary {
    /// The `/api/mempool/recent` row, whose `value` is the inputs' sum.
    pub fn recent(tx: &Transaction) -> Self {
        let row = Self::from(tx);
        Self { value: row.value + row.fee, ..row }
    }
}

/// A projected block's row: `value` is the outputs' sum.
impl From<&Transaction> for MempoolTxSummary {
    fn from(tx: &Transaction) -> Self {
        Self {
            txid: tx.txid,
            fee: tx.fee,
            vsize: tx.vsize(),
            value: tx.output.iter().map(|o| o.value).sum(),
        }
    }
}
