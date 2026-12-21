use bitview_primitives::TxVersion;
use bitview_primitives::{RawLockTime, TxIndex, Txid, Weight32};
use vecdb::{BytesVec, PackedVec, PcoVec};

use super::{super::row_groups::TxRow, TransactionFeaturesVecs, VersionCountVecs};

pub struct TxMetadataVecs<'a> {
    pub tx_version: &'a mut PcoVec<TxIndex, TxVersion>,
    pub txid: &'a mut BytesVec<TxIndex, Txid>,
    pub raw_locktime: &'a mut PcoVec<TxIndex, RawLockTime>,
    pub weight: &'a mut PcoVec<TxIndex, Weight32>,
    pub row: &'a mut PackedVec<TxIndex, TxRow>,
    pub features: &'a mut TransactionFeaturesVecs,
    pub versions: &'a mut VersionCountVecs,
}
