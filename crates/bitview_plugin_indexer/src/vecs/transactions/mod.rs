use bitview_primitives::{Bytes, TxInIndex, TxOutIndex, TxVersion};
use bitview_traversable::{Compact, Traversable};
use bitview_error::Result;
use bitview_primitives::{Height, RawLockTime, SigOps, TxIndex, Txid, Version, Weight, Weight32};
use vecdb::{
    AnyStoredVec, Budgeted, BytesVec, Database, ImportableVec, LazyVec, PackedVec, PcoVec,
    ReadableCloneableVec, Rw, StorageMode,
};

use super::row_groups::{TxRow, TxRowFirstTxIn, TxRowSigOps, TxRowSize};

pub mod counters;
pub mod features;
pub mod metadata;
pub mod versions;

pub use counters::{BlockCounterVecs, BlockCounters};
pub use features::TransactionFeaturesVecs;
pub use features::{BlockCount, FeatureVecs, FlagView, TransactionCounts, TxFeatureFlags};
pub use metadata::TxMetadataVecs;
pub use versions::VersionCountVecs;

#[derive(Traversable)]
pub struct TransactionsVecs<M: StorageMode = Rw> {
    /// Global zero-based transaction index at which the indexed block begins,
    /// equal to the number of transactions in all preceding blocks.
    pub first_tx_index: M::Stored<PcoVec<Height, TxIndex, Budgeted>>,
    /// Transaction ID: the double-SHA256 hash of the transaction's non-witness
    /// serialization, displayed in Bitcoin's conventional hexadecimal byte
    /// order.
    pub txid: M::Stored<BytesVec<TxIndex, Txid>>,
    /// Compact transaction-version category for the indexed transaction. Values
    /// 1, 2, and 3 preserve those exact signed 32-bit Bitcoin transaction
    /// versions; 255 represents every other version. The series includes
    /// coinbase transactions. Use individual raw transaction data to inspect
    /// the original version when this value is 255.
    #[traversable(rename = "version")]
    pub tx_version: M::Stored<PcoVec<TxIndex, TxVersion>>,
    /// Raw transaction `nLockTime`. Values below 500,000,000 represent block
    /// heights and values at or above it represent Unix timestamps; zero
    /// disables absolute locktime. This does not account for whether input
    /// sequence numbers make the locktime effective.
    #[traversable(rename = "locktime")]
    pub raw_locktime: M::Stored<PcoVec<TxIndex, RawLockTime>>,
    /// BIP-141 transaction weight in weight units: non-witness bytes count as
    /// four weight units and witness bytes count as one.
    #[traversable(accumulation = Flow)]
    pub weight: Compact<PcoVec<TxIndex, Weight32>, Weight, M>,
    /// Co-located hot transaction metadata (`position`, `first_txin_index`,
    /// `total_size`, `total_sigop_cost`) stored in a single ANS-free PackedVec.
    #[traversable(hidden)]
    pub row: M::Stored<PackedVec<TxIndex, TxRow>>,
    /// Serialized size in bytes, including witness data: the byte length of the
    /// transaction's consensus serialization.
    #[traversable(rename = "size", accumulation = Flow)]
    pub total_size: LazyVec<TxIndex, Bytes, TxRow>,
    /// BIP-141 signature-operation cost: legacy scriptPubKey, scriptSig, and
    /// P2SH redeem-script sigops cost four units; P2WPKH and P2WSH sigops cost
    /// one. This is a static count, not the number of signatures executed.
    /// Tapscript sigops are excluded because BIP-342 uses a separate per-input
    /// budget.
    #[traversable(rename = "sigop_cost", accumulation = Flow)]
    pub total_sigop_cost: LazyVec<TxIndex, SigOps, TxRow>,
    /// Global zero-based transaction-input index in canonical blockchain order.
    /// At `height`, this is where the block begins and equals the number of
    /// inputs in preceding blocks; at `tx_index`, it identifies the
    /// transaction's first input.
    pub first_txin_index: LazyVec<TxIndex, TxInIndex, TxRow>,
    /// Global zero-based transaction-output index in canonical blockchain
    /// order. At `height`, this is where the block begins and equals the number
    /// of outputs in preceding blocks; at `tx_index`, it identifies the
    /// transaction's first output.
    pub first_txout_index: M::Stored<PcoVec<TxIndex, TxOutIndex, Budgeted>>,
    pub features: TransactionFeaturesVecs<M>,
    /// Each block's counts of what it holds: sources of cumulative series other plugins own.
    #[traversable(hidden)]
    pub counters: BlockCounterVecs<M>,
    /// Counts every transaction, including coinbase, by its signed 32-bit
    /// Bitcoin transaction version.
    pub versions: VersionCountVecs<M>,
}

impl TransactionsVecs {
    pub fn split_for_finalize(
        &mut self,
    ) -> (
        &mut PcoVec<TxIndex, TxOutIndex, Budgeted>,
        TxMetadataVecs<'_>,
    ) {
        (
            &mut self.first_txout_index,
            TxMetadataVecs {
                tx_version: &mut self.tx_version,
                txid: &mut self.txid,
                raw_locktime: &mut self.raw_locktime,
                weight: &mut self.weight,
                row: &mut self.row,
                features: &mut self.features,
                versions: &mut self.versions,
            },
        )
    }

    pub fn import(db: &Database, version: Version) -> Result<Self> {
        let (
            first_tx_index,
            txid,
            tx_version,
            raw_locktime,
            weight,
            row,
            first_txout_index,
            features,
            counters,
            versions,
        ) = parallel_import! {
            first_tx_index = PcoVec::import(db, "first_tx_index", version),
            txid = BytesVec::import(db, "txid", version),
            tx_version = PcoVec::import(db, "tx_version", version),
            raw_locktime = PcoVec::import(db, "tx_locktime", version),
            weight = PcoVec::import(db, "tx_weight", version).map(Compact::new),
            row = PackedVec::import(db, "tx_row", version),
            first_txout_index = PcoVec::import(db, "first_txout_index", version),
            features = TransactionFeaturesVecs::import(db, version),
            counters = BlockCounterVecs::import(db, version),
            versions = VersionCountVecs::import(db, version),
        };
        let row_source = row.read_only_boxed_clone();
        let total_size =
            LazyVec::transformed::<TxRowSize>("tx_size", Version::ZERO, row_source.clone());
        let total_sigop_cost = LazyVec::transformed::<TxRowSigOps>(
            "tx_sigop_cost",
            Version::ZERO,
            row_source.clone(),
        );
        let first_txin_index =
            LazyVec::transformed::<TxRowFirstTxIn>("first_txin_index", Version::ZERO, row_source);
        Ok(Self {
            first_tx_index,
            txid,
            tx_version,
            raw_locktime,
            weight,
            row,
            total_size,
            total_sigop_cost,
            first_txin_index,
            first_txout_index,
            features,
            counters,
            versions,
        })
    }

    pub fn iter_any(&self) -> impl Iterator<Item = &dyn AnyStoredVec> {
        [
            &self.first_tx_index as &dyn AnyStoredVec,
            &self.txid,
            &self.tx_version,
            &self.raw_locktime,
            &*self.weight,
            &self.row,
            &self.first_txout_index,
        ]
        .into_iter()
        .chain(self.features.iter_any())
        .chain(self.counters.iter_any())
        .chain(self.versions.iter_any())
    }
}
