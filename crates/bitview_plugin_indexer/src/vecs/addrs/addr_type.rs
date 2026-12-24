use bitview_primitives::{AddrHash, TxOutIndex};
use bitview_traversable::Traversable;
use bitview_error::Result;
use bitview_primitives::{AddressBytes, Height, OutputType, Version};
use schemars::JsonSchema;
use vecdb::{
    AnyVec, BytesVec, BytesVecValue, Database, Formattable, ImportableVec, PcoVec,
    PcoVecValue, ReadableVec, Rw, StorageMode, VecIndex,
};

use super::lazy_bytes::{BlkSource, LazyAddrBytesVec, new_lazy_addr_bytes};
use crate::vecs::inputs::TxOutResolver;

#[derive(Traversable)]
pub struct AddrTypeVecs<
    I: VecIndex + PcoVecValue + Formattable + JsonSchema,
    B: BytesVecValue + Formattable + JsonSchema,
    M: StorageMode = Rw,
> {
    /// Zero-based type-specific address index at the start of the indexed block,
    /// equal to the number of distinct addresses of this type first seen in
    /// preceding blocks.
    #[traversable(lead = "First address of a kind: the number a block's first new address of this kind gets, counting that kind's addresses from 0.")]
    pub first_index: M::Stored<PcoVec<Height, I>>,
    /// Raw locking-script payload identifying the address, with script opcodes
    /// and push-length bytes removed.
    #[traversable(lead = "Address bytes: the key or hash an address stands for.")]
    pub bytes: M::Stored<BytesVec<I, B>>,
}

impl<I, B> AddrTypeVecs<I, B>
where
    I: VecIndex + PcoVecValue + Formattable + JsonSchema,
    B: BytesVecValue + Formattable + JsonSchema,
    AddressBytes: From<B>,
{
    pub fn import(db: &Database, name: &str, version: Version) -> Result<Self> {
        let (first_index, bytes) = parallel_import! {
            first_index = PcoVec::import(db, &format!("first_{name}_address_index"), version),
            bytes = BytesVec::import(db, &format!("{name}_bytes"), version),
        };
        Ok(Self { first_index, bytes })
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Calls `f` with the hash of every address first seen at or after `height` (for rollback).
    /// Returns `true` when every address hash was visited.
    pub fn for_each_hash_from(&self, height: Height, mut f: impl FnMut(AddrHash)) -> bool {
        if let Some(first) = self.first_index.collect_one(height) {
            self.bytes
                .for_each_range_at(first.to_usize(), self.bytes.len(), |bytes| {
                    f(AddrHash::from(&AddressBytes::from(bytes)))
                });
        }
        true
    }
}

/// Address type whose payload bytes (`P2PKH`, `P2SH`, `P2WPKH`, `P2WSH`) are derived lazily from
/// Bitcoin Core's `.blk` files via the compact PCO-compressed `first_txout` index instead of
/// storing ~30.2 GB of incompressible 20–32 B hashes on disk.
#[derive(Traversable)]
pub struct LazyAddrTypeVecs<
    I: VecIndex + PcoVecValue + Formattable + JsonSchema,
    B: BytesVecValue + Formattable + JsonSchema + for<'a> From<&'a [u8]>,
    M: StorageMode = Rw,
> {
    /// Zero-based type-specific address index at the start of the indexed block,
    /// equal to the number of distinct addresses of this type first seen in
    /// preceding blocks.
    #[traversable(lead = "First address of a kind: the number a block's first new address of this kind gets, counting that kind's addresses from 0.")]
    pub first_index: M::Stored<PcoVec<Height, I>>,
    /// Global `TxOutIndex` where each distinct address of this type first appeared.
    #[traversable(hidden)]
    pub first_txout: M::Stored<PcoVec<I, TxOutIndex>>,
    /// Raw locking-script payload identifying the address, with script opcodes
    /// and push-length bytes removed.
    #[traversable(lead = "Address bytes: the key or hash an address stands for.")]
    pub bytes: LazyAddrBytesVec<I, B>,
}

impl<I, B> LazyAddrTypeVecs<I, B>
where
    I: VecIndex + PcoVecValue + Formattable + JsonSchema,
    B: BytesVecValue + Formattable + JsonSchema + for<'a> From<&'a [u8]>,
    AddressBytes: From<B>,
{
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        output_type: OutputType,
        resolver: TxOutResolver,
        blk: BlkSource,
    ) -> Result<Self> {
        let (first_index, first_txout) = parallel_import! {
            first_index = PcoVec::import(db, &format!("first_{name}_address_index"), version),
            first_txout = PcoVec::import(db, &format!("{name}_first_txout"), version),
        };
        let bytes = new_lazy_addr_bytes(name, version, output_type, &first_txout, resolver, blk);
        Ok(Self {
            first_index,
            first_txout,
            bytes,
        })
    }

    pub fn len(&self) -> usize {
        self.first_txout.len()
    }

    pub fn is_empty(&self) -> bool {
        self.first_txout.is_empty()
    }

    /// Calls `f` with the hash of every address first seen at or after `height` (for rollback).
    /// Returns `false` if a `.blk` read failed or mismatched mid-range so the caller can fall
    /// back to scanning the live hash store.
    pub fn for_each_hash_from(&self, height: Height, mut f: impl FnMut(AddrHash)) -> bool {
        let Some(first) = self.first_index.collect_one(height) else {
            return true;
        };
        let start = first.to_usize();
        let end = self.first_txout.len();
        let expected = end.saturating_sub(start);
        let mut seen = 0usize;
        self.bytes.for_each_range_at(start, end, |bytes| {
            seen += 1;
            f(AddrHash::from(&AddressBytes::from(bytes)));
        });
        seen == expected
    }
}
