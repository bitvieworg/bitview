use bitcoin::Wtxid;
use bitview_primitives::{MempoolEntryInfo, Sats, Timestamp, Txid, VSize, Weight};

/// Per-tx facts needed for projection. Chunk rates live on the snapshot, computed when its
/// graph is rebuilt.
#[derive(Debug, Clone)]
pub struct TxEntry {
    pub txid: Txid,
    /// The body's witness id: a restored record Core holds under another is fetched afresh.
    pub wtxid: Wtxid,
    pub fee: Sats,
    pub vsize: VSize,
    pub weight: Weight,
    /// Serialized tx size in bytes (witness + non-witness).
    pub size: u64,
    pub first_seen: Timestamp,
}

impl TxEntry {
    pub fn new(info: &MempoolEntryInfo, size: u64) -> Self {
        Self {
            txid: info.txid,
            wtxid: info.wtxid,
            fee: info.fee,
            vsize: info.vsize,
            weight: info.weight,
            size,
            first_seen: info.first_seen,
        }
    }
}
