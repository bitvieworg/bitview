use std::path::Path;

use bitview_primitives::{TxOutIndex, TypeIndex};
use bitview_error::{Error, Result};
use bitview_store::Store;
use bitview_primitives::{OutputType, Sats, StoreValue, TxIndex, TxidPrefix};
use vecdb::{Bytes, OverflowVecValue};

use super::cuckoo_utxo::CuckooUtxos;
use crate::{Lengths, Vecs};

/// Key of an unspent output: the creating transaction's txid prefix, then the output's vout (a vout
/// past 65,535 mixes into the prefix, see [`UtxoKey::new`]).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
pub struct UtxoKey([u8; 10]);

impl UtxoKey {
    /// A vout past 65,535 (only a non-standard transaction a miner builds on purpose) mixes its
    /// high bits into the prefix, so its key differs from the outputs sharing its low bits; every
    /// other key is the prefix and the vout.
    #[inline]
    pub(crate) fn new(txid_prefix: TxidPrefix, vout: u32) -> Self {
        let mut prefix = txid_prefix.to_store_bytes();
        if vout > u32::from(u16::MAX) {
            let high = u64::from(vout >> 16).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            prefix = (u64::from_be_bytes(prefix) ^ high).to_be_bytes();
        }
        let mut bytes = [0; 10];
        bytes[..8].copy_from_slice(&prefix);
        bytes[8..].copy_from_slice(&(vout as u16).to_be_bytes());
        Self(bytes)
    }

    /// Low 16 bits of the vout stored in the key (exact whenever `vout <= u16::MAX`).
    pub(crate) fn low_vout(&self) -> u32 {
        u32::from(u16::from_be_bytes([self.0[8], self.0[9]]))
    }

    pub(super) fn split(&self) -> (u64, u16) {
        let prefix = u64::from_be_bytes(self.0[..8].try_into().unwrap());
        let vout16 = u16::from_be_bytes([self.0[8], self.0[9]]);
        (prefix, vout16)
    }

    pub(super) fn from_parts(prefix: u64, vout16: u16) -> Self {
        let mut bytes = [0u8; 10];
        bytes[..8].copy_from_slice(&prefix.to_be_bytes());
        bytes[8..].copy_from_slice(&vout16.to_be_bytes());
        Self(bytes)
    }
}

bitview_primitives::impl_store_value!(UtxoKey, [u8; 10]);

/// A large value's marker in the entry: its value is in the overflow store.
pub(super) const LARGE: u32 = u32::MAX;

/// What resolving an input needs about the output it spends, packed (18 bytes, no padding: the pending map holds
/// millions of them between saves). The output index takes 5 bytes (below 2^40, as `Index40`); the value is
/// `Sats`' compact form, as in `outputs.value`, and a large one (2^31 sats or more) is kept in the overflow store.
#[derive(Debug, Clone, Copy)]
pub struct Utxo([u8; 18]);

impl Utxo {
    #[inline]
    fn new(
        tx_index: TxIndex,
        txout_index: TxOutIndex,
        output_type: OutputType,
        type_index: TypeIndex,
        value: Sats,
    ) -> Self {
        Self::from_parts_compact(
            tx_index,
            txout_index,
            output_type,
            type_index,
            value.to_compact().unwrap_or(LARGE),
        )
    }

    pub(super) fn from_parts_compact(
        tx_index: TxIndex,
        txout_index: TxOutIndex,
        output_type: OutputType,
        type_index: TypeIndex,
        compact_value: u32,
    ) -> Self {
        let txout_index = u64::from(txout_index);
        debug_assert!(txout_index < 1 << 40, "output index above 2^40");
        let mut bytes = [0; 18];
        bytes[..4].copy_from_slice(&u32::from(tx_index).to_be_bytes());
        bytes[4..9].copy_from_slice(&txout_index.to_be_bytes()[3..]);
        bytes[9] = output_type as u8;
        bytes[10..14].copy_from_slice(&u32::from(type_index).to_be_bytes());
        bytes[14..].copy_from_slice(&compact_value.to_be_bytes());
        Self(bytes)
    }

    /// Whether `value` is kept in the overflow store instead of the entry.
    #[inline]
    fn is_large(value: Sats) -> bool {
        value.to_compact().is_none()
    }

    #[inline]
    pub fn tx_index(&self) -> TxIndex {
        TxIndex::from(u32::from_be_bytes(self.0[..4].try_into().unwrap()))
    }

    #[inline]
    pub fn txout_index(&self) -> TxOutIndex {
        let mut bytes = [0; 8];
        bytes[3..].copy_from_slice(&self.0[4..9]);
        TxOutIndex::from(u64::from_be_bytes(bytes))
    }

    #[inline]
    pub fn output_type(&self) -> OutputType {
        OutputType::from_bytes(&self.0[9..10]).expect("stored output type")
    }

    #[inline]
    pub fn type_index(&self) -> TypeIndex {
        TypeIndex::from(u32::from_be_bytes(self.0[10..14].try_into().unwrap()))
    }

    pub(crate) fn set_type_index(&mut self, type_index: TypeIndex) {
        self.0[10..14].copy_from_slice(&u32::from(type_index).to_be_bytes());
    }

    /// The output's value, or `None` for a large one, which is in the overflow store.
    #[inline]
    pub fn value(&self) -> Option<Sats> {
        let compact = u32::from_be_bytes(self.0[14..].try_into().unwrap());
        (compact != LARGE).then(|| Sats::from_compact(compact))
    }
}

bitview_primitives::impl_store_value!(Utxo, [u8; 18]);

/// Every output not spent yet but OP_RETURN ones: an entry each with what resolving an input needs,
/// in one lookup, and for a large value its overflow record, which inserts and removals keep
/// beside the entry.
pub struct Utxos {
    pub(super) entries: Store<UtxoKey, Utxo>,
    /// The values of large unspent outputs, which their entry only marks.
    pub(super) large_values: Store<UtxoKey, Sats>,
    /// Optional full-RAM 16 B/slot quotiented Cuckoo UTXO table active only during from-zero
    /// `h2i_deferred` Pass 1.
    pub(super) cuckoo: Option<Box<CuckooUtxos>>,
}

impl Clone for Utxos {
    fn clone(&self) -> Self {
        Self {
            entries: self.entries.clone(),
            large_values: self.large_values.clone(),
            cuckoo: None,
        }
    }
}

impl Utxos {
    pub(super) fn enable_cuckoo(&mut self) {
        if self.cuckoo.is_none() {
            self.cuckoo = Some(Box::new(CuckooUtxos::new()));
        }
    }

    pub(super) fn has_cuckoo(&self) -> bool {
        self.cuckoo.is_some()
    }

    pub(super) fn discard_cuckoo(&mut self) {
        self.cuckoo = None;
    }

    pub(super) fn drain_cuckoo(
        &mut self,
        tmp_parent: &Path,
        vecs: &Vecs,
        lengths: &Lengths,
    ) -> Result<()> {
        if let Some(cuckoo) = self.cuckoo.take() {
            cuckoo.drain_into_stores(
                tmp_parent,
                vecs,
                lengths,
                &self.entries,
                &self.large_values,
            )?;
        }
        Ok(())
    }

    /// The unspent output under `key`, as last ingested: it can be above the published safe lengths, and the key
    /// holds only an 8-byte txid prefix, so readers outside the indexer check both. Spent outputs miss.
    /// While `CuckooUtxos` is active during deferred Pass 1, `tx_index` and an address output's
    /// `type_index` read 0, because deferred Pass 1 uses neither.
    #[inline]
    pub fn get(&self, key: &UtxoKey) -> Result<Option<Utxo>> {
        if let Some(cuckoo) = self.cuckoo.as_deref() {
            return Ok(cuckoo.get(key));
        }
        self.entries.get(key)
    }

    /// The value of `utxo`, the unspent output under `key`: in the entry, or for a large one in the overflow store.
    #[inline]
    pub fn value(&self, key: &UtxoKey, utxo: &Utxo) -> Result<Sats> {
        match utxo.value() {
            Some(value) => Ok(value),
            None => {
                if let Some(cuckoo) = self.cuckoo.as_deref() {
                    return cuckoo
                        .get_large_value(key)
                        .ok_or(Error::Internal("large unspent output without its value"));
                }
                self.large_values
                    .get(key)?
                    .ok_or(Error::Internal("large unspent output without its value"))
            }
        }
    }

    #[inline]
    pub(crate) fn insert(
        &mut self,
        key: UtxoKey,
        tx_index: TxIndex,
        txout_index: TxOutIndex,
        output_type: OutputType,
        type_index: TypeIndex,
        value: Sats,
    ) {
        if let Some(cuckoo) = self.cuckoo.as_deref_mut() {
            cuckoo.insert(key, txout_index, output_type, type_index, value);
            return;
        }
        self.entries.insert(
            key,
            Utxo::new(tx_index, txout_index, output_type, type_index, value),
        );
        if Utxo::is_large(value) {
            self.large_values.insert(key, value);
        }
    }

    #[inline]
    pub(crate) fn remove(&mut self, key: UtxoKey, value: Sats) {
        if let Some(cuckoo) = self.cuckoo.as_deref_mut() {
            let removed = cuckoo.remove(&key);
            debug_assert!(removed, "spent key missing from full-RAM CuckooUtxos");
            return;
        }
        self.entries.remove(key);
        if Utxo::is_large(value) {
            self.large_values.remove(key);
        }
    }
}
