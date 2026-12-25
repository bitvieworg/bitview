use bitcoin::ScriptBuf;
use bitview_primitives::{
    leads, AddrHash, P2AAddressIndex, P2PK33AddressIndex, P2PK65AddressIndex, P2PKHAddressIndex,
    P2SHAddressIndex, P2TRAddressIndex, P2WPKHAddressIndex, P2WSHAddressIndex, TxOutIndex,
    TypeIndex,
};
use bitview_traversable::Traversable;
use bitview_error::Result;
use bitview_primitives::{AddressBytes, Height, OutputType, P2ABytes, P2PK33Bytes, P2PK65Bytes, P2PKHBytes, P2SHBytes, P2TRBytes, P2WPKHBytes, P2WSHBytes, Version};
#[cfg(debug_assertions)]
use rustc_hash::FxHashMap;
use vecdb::{Database, ReadableVec, Rw, StorageMode, WritableVec};

use crate::{readers::AddrReaders, vecs::inputs::TxOutResolver};

pub mod addr_type;
pub mod lazy_bytes;

pub use addr_type::{AddrTypeVecs, LazyAddrTypeVecs};
pub use lazy_bytes::{BlkSource, LazyAddrBytesVec};

/// Debug-only buffer of pushed-but-unflushed payload bytes for the 4 lazy address types so the
/// debug hash-identity check compares every reused address even before `export` writes
/// `first_txout` to disk. Zero-sized no-op in release builds.
#[cfg(debug_assertions)]
#[derive(Default)]
struct PendingLazyBytes(FxHashMap<(OutputType, TypeIndex), AddressBytes>);

#[cfg(debug_assertions)]
impl PendingLazyBytes {
    fn insert(&mut self, addr_type: OutputType, index: TypeIndex, bytes: AddressBytes) {
        self.0.insert((addr_type, index), bytes);
    }

    fn get(&self, addr_type: OutputType, index: TypeIndex) -> Option<&AddressBytes> {
        self.0.get(&(addr_type, index))
    }

    fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(not(debug_assertions))]
#[derive(Default)]
struct PendingLazyBytes;

#[cfg(not(debug_assertions))]
impl PendingLazyBytes {
    fn get(&self, _: OutputType, _: TypeIndex) -> Option<&AddressBytes> {
        None
    }

    fn clear(&mut self) {}
}

#[derive(Traversable)]
#[traversable(choice = "Kind of address", opens = p2wpkh)]
pub struct AddrsVecs<M: StorageMode = Rw> {
    /// P2PK outputs with a 65-byte key (first byte 0x04, 0x06 or 0x07), which need not be a
    /// point on the curve.
    #[traversable(lead = leads::P2PK65_ADDRESSES, choice = "P2PK, 65-byte key")]
    pub p2pk65: AddrTypeVecs<P2PK65AddressIndex, P2PK65Bytes, M>,
    /// P2PK outputs with a 33-byte key (first byte 0x02 or 0x03), which need not be a point on
    /// the curve.
    #[traversable(lead = leads::P2PK33_ADDRESSES, choice = "P2PK, 33-byte key")]
    pub p2pk33: AddrTypeVecs<P2PK33AddressIndex, P2PK33Bytes, M>,
    /// Pay-to-public-key-hash outputs.
    #[traversable(lead = leads::P2PKH_ADDRESSES, choice = "P2PKH")]
    pub p2pkh: LazyAddrTypeVecs<P2PKHAddressIndex, P2PKHBytes, M>,
    /// Pay-to-script-hash outputs.
    #[traversable(lead = leads::P2SH_ADDRESSES, choice = "P2SH")]
    pub p2sh: LazyAddrTypeVecs<P2SHAddressIndex, P2SHBytes, M>,
    /// Version-0 pay-to-witness-public-key-hash outputs.
    #[traversable(lead = leads::P2WPKH_ADDRESSES, choice = "P2WPKH")]
    pub p2wpkh: LazyAddrTypeVecs<P2WPKHAddressIndex, P2WPKHBytes, M>,
    /// Version-0 pay-to-witness-script-hash outputs.
    #[traversable(lead = leads::P2WSH_ADDRESSES, choice = "P2WSH")]
    pub p2wsh: LazyAddrTypeVecs<P2WSHAddressIndex, P2WSHBytes, M>,
    /// Pay-to-Taproot outputs.
    #[traversable(lead = leads::P2TR_ADDRESSES, choice = "P2TR")]
    pub p2tr: AddrTypeVecs<P2TRAddressIndex, P2TRBytes, M>,
    /// Pay-to-Anchor outputs matching `OP_1 PUSHBYTES_2 0x4e73`.
    #[traversable(lead = leads::P2A_ADDRESSES, choice = "P2A")]
    pub p2a: AddrTypeVecs<P2AAddressIndex, P2ABytes, M>,
    pending_lazy_bytes: M::WriteOnly<PendingLazyBytes>,
}

macro_rules! addrs_vecs {
    (
        stored: [$(($sv:ident, $sf:ident, $si:path, $sb:path)),+ $(,)?],
        lazy: [$(($lv:ident, $lf:ident, $li:path, $lb:path)),+ $(,)?],
    ) => {
        impl AddrsVecs {
            pub fn import(
                db: &Database,
                version: Version,
                resolver: TxOutResolver,
                blk: BlkSource,
            ) -> Result<Self> {
                let ($($sf,)+ $($lf,)+) = parallel_import! {
                    $($sf = AddrTypeVecs::import(db, stringify!($sf), version),)+
                    $($lf = LazyAddrTypeVecs::import(
                        db,
                        stringify!($lf),
                        version,
                        OutputType::$lv,
                        resolver.clone(),
                        blk.clone(),
                    ),)+
                };
                Ok(Self {
                    $($sf,)+
                    $($lf,)+
                    pending_lazy_bytes: PendingLazyBytes::default(),
                })
            }

            /// Address bytes by output type, through that type's reader; `None` past stored rows
            /// or on a `.blk` read/verification error.
            pub fn bytes(
                &self,
                addr_type: OutputType,
                type_index: TypeIndex,
                readers: &AddrReaders,
            ) -> Option<AddressBytes> {
                match addr_type {
                    $(OutputType::$sv => self
                        .$sf
                        .bytes
                        .get_append_only(type_index.into(), &readers.$sf)
                        .map(AddressBytes::from),)+
                    $(OutputType::$lv => {
                        if let Some(bytes) = self.pending_lazy_bytes.get(addr_type, type_index) {
                            return Some(bytes.clone());
                        }
                        readers
                            .$lf
                            .collect_one_at(usize::from(type_index))
                            .map(AddressBytes::from)
                    })+
                    _ => unreachable!("address bytes of a non-address output type"),
                }
            }

            pub fn push_bytes(
                &mut self,
                addr_type: OutputType,
                index: TypeIndex,
                txout_index: TxOutIndex,
                script: &ScriptBuf,
            ) {
                match addr_type {
                    $(OutputType::$sv => {
                        let payload = AddressBytes::script_payload(script, addr_type).unwrap();
                        self.$sf.bytes.debug_checked_push(index.into(), <$sb>::from(payload));
                    })+
                    $(OutputType::$lv => {
                        self.$lf
                            .first_txout
                            .debug_checked_push(index.into(), txout_index);
                        #[cfg(debug_assertions)]
                        {
                            let bytes = AddressBytes::try_from((script, addr_type)).unwrap();
                            self.pending_lazy_bytes.insert(addr_type, index, bytes);
                        }
                    })+
                    _ => unreachable!("push_bytes called for non-address output type"),
                }
            }

            pub(crate) fn clear_pending_lazy_bytes(&mut self) {
                self.pending_lazy_bytes.clear();
            }

            /// Calls `f` with the hash of every `addr_type` address first seen at or after
            /// `height` (for rollback). Returns `false` if a lazy `.blk` read stopped short.
            pub fn for_each_hash_from(
                &self,
                addr_type: OutputType,
                height: Height,
                f: impl FnMut(AddrHash),
            ) -> bool {
                match addr_type {
                    $(OutputType::$sv => self.$sf.for_each_hash_from(height, f),)+
                    $(OutputType::$lv => self.$lf.for_each_hash_from(height, f),)+
                    _ => true,
                }
            }
        }
    };
}

with_indexer_addr_types!(addrs_vecs);
