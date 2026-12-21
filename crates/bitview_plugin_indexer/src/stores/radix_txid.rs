use std::{
    io,
    path::{Path, PathBuf},
};

use bitview_error::Result;
use bitview_primitives::{StoreValue, TxIndex, TxidPrefix};
use vecdb::ReadMode;

use super::radix_file::{HeaderErrors, RadixSpec, RadixTable, RadixWriter};

const SPEC: RadixSpec = RadixSpec {
    magic: b"BVTXID01",
    label: "txid_frozen.bin",
    header_errors: HeaderErrors {
        truncated: "txid_frozen.bin header truncated",
        magic: "txid_frozen.bin magic mismatch",
        version: "txid_frozen.bin version mismatch",
    },
    invalid_bucket_bits: "txid_frozen.bin invalid bucket_bits",
    length_mismatch: "txid_frozen.bin length mismatch",
    corrupt_bucket_offset: "txid_frozen.bin corrupt bucket offset",
};
/// Mainnet threshold for 24-bit radix buckets (64 MiB offset table, 9 B/entry = 5 B suffix + 4 B tx_index).
pub(crate) const RADIX24_THRESHOLD: usize = 2_000_000;

/// Static radix-bucketed `TxidPrefix -> TxIndex` table for frozen blocks below the reorg window.
///
/// Layout:
/// - `[0..32)`: header (`magic`, `version`, `frozen_tx_end`, `bucket_bits`, `entry_count`, `reserved`).
/// - `[32..data_offset)`: `((1 << bucket_bits) + 1)` little-endian `u32` cumulative entry offsets.
/// - `[data_offset..)`: sorted `(suffix, tx_index_le)` entries, where `suffix` is the remaining
///   `8 - bucket_bits/8` big-endian bytes of `TxidPrefix` (`5 B` for 24-bit buckets -> `9 B/entry`).
///
/// A cold lookup does one 8-byte offset read (from the 64 MiB page-cached offset table) and one
/// single `pread` of ~800 bytes for the entire bucket, followed by binary search on stack bytes.
pub(crate) struct RadixTxid(RadixTable);

impl RadixTxid {
    pub(crate) fn path_in(stores_dir: &Path) -> PathBuf {
        stores_dir.join("txid_frozen.bin")
    }

    pub(crate) fn open_if_exists(stores_dir: &Path) -> Result<Option<Self>> {
        RadixTable::open_if_exists(&Self::path_in(stores_dir), &SPEC).map(|opt| opt.map(Self))
    }

    pub(crate) fn frozen_tx_end(&self) -> u32 {
        self.0.frozen_count()
    }

    pub(crate) fn file_len(&self) -> u64 {
        self.0.file_len()
    }

    #[inline]
    pub(crate) fn get(&self, prefix: &TxidPrefix) -> Result<Option<TxIndex>> {
        Ok(self
            .0
            .get(prefix.to_store_bytes(), ReadMode::Blocking)?
            .map(TxIndex::from))
    }
}

/// Streaming writer that produces `txid_frozen.bin` in one sequential pass from sorted chunks.
pub(crate) struct RadixTxidWriter(RadixWriter);

impl RadixTxidWriter {
    pub(crate) fn create(
        stores_dir: &Path,
        frozen_tx_end: u32,
        bucket_bits: u32,
    ) -> io::Result<Self> {
        RadixWriter::create(
            RadixTxid::path_in(stores_dir),
            frozen_tx_end,
            bucket_bits,
            &SPEC,
        )
        .map(Self)
    }

    /// Appends a strictly ascending slice of `(key_be_u64, tx_index)` entries.
    #[inline]
    pub(crate) fn write_sorted_chunk(&mut self, entries: &[(u64, u32)]) -> io::Result<()> {
        self.0.write_sorted_chunk(entries.iter().copied())
    }

    pub(crate) fn finish(self) -> Result<RadixTxid> {
        self.0.finish().map(RadixTxid)
    }
}
