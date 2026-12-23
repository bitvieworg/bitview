use bitcoin::Wtxid;
use bitview_error::{Error, Result};
use bitview_primitives::{Bitcoin, MempoolEntryInfo, Sats, Timestamp, Txid, VSize, Weight};
use serde::Deserialize;

/// The subset of a `getmempoolentry` response that Bitview consumes. Core 32 adds `vsize_adjusted`
/// and deprecates `vsize`, which holds the same sigop-adjusted size.
#[derive(Deserialize)]
pub struct MempoolEntry {
    wtxid: Wtxid,
    vsize_adjusted: Option<VSize>,
    vsize: Option<VSize>,
    weight: Weight,
    time: Timestamp,
    fees: MempoolFees,
}

#[derive(Deserialize)]
struct MempoolFees {
    base: Bitcoin,
}

impl MempoolEntry {
    pub fn into_info(self, txid: Txid) -> Result<MempoolEntryInfo> {
        let vsize = self
            .vsize_adjusted
            .or(self.vsize)
            .ok_or(Error::Internal("A mempool entry without a virtual size"))?;
        if !vsize.bounds_entry(self.weight) {
            return Err(Error::Internal("A mempool entry empty or larger than a block"));
        }
        Ok(MempoolEntryInfo {
            txid,
            wtxid: self.wtxid,
            vsize,
            weight: self.weight,
            fee: Sats::from(self.fees.base),
            first_seen: self.time,
        })
    }
}
