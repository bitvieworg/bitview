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
    /// The part of `value` (sats) that goes back to an address the transaction was spent from:
    /// most likely change, or somebody paying themselves. Change sent to a fresh address can't be
    /// told apart and counts as sent. Scripts are compared, so an output without an address counts
    /// too. In projected mempool blocks only, and left out while an output the transaction spends
    /// isn't known yet
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_returned: Option<Sats>,
}

impl MempoolTxSummary {
    /// The `/api/mempool/recent` row, whose `value` is the inputs' sum.
    pub fn recent(tx: &Transaction) -> Self {
        let row = Self::from(tx);
        Self { value: row.value + row.fee, value_returned: None, ..row }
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
            value_returned: value_returned(tx),
        }
    }
}

/// `None` while a prevout is missing. The scripts spent are sorted, so a payment with thousands of
/// inputs and outputs costs a search for each output, not a pass over the inputs.
fn value_returned(tx: &Transaction) -> Option<Sats> {
    let mut spent: Vec<_> = tx
        .input
        .iter()
        .map(|txin| txin.prevout.as_ref().map(|prevout| &prevout.script_pubkey))
        .collect::<Option<_>>()?;
    spent.sort_unstable();
    let returned = tx.output.iter().filter(|txout| spent.binary_search(&&txout.script_pubkey).is_ok());
    Some(returned.map(|txout| txout.value).sum())
}
