use bitview_primitives::{ByAddrType, TypeIndex};
use bitview_error::Result;
use bitview_primitives::{OutputType, TxIndex};
use rayon::prelude::*;
use rustc_hash::FxHashMap;

use crate::{
    addr::{AddrStateVecs, Changed, SHARDS, SourcedAddrData, shard_of},
    compute::AddrReaders,
};

use super::lookup::ExposedLookup;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
struct AddressKey(u64);

impl AddressKey {
    const TYPE_SHIFT: u32 = u32::BITS;

    #[inline(always)]
    fn new(addr_type: OutputType, type_index: TypeIndex) -> Self {
        debug_assert!(addr_type.is_addr());

        Self((u64::from(addr_type as u8) << Self::TYPE_SHIFT) | u64::from(u32::from(type_index)))
    }

    #[inline(always)]
    fn addr_type(self) -> OutputType {
        match (self.0 >> Self::TYPE_SHIFT) as u8 {
            value if value == OutputType::P2PK65 as u8 => OutputType::P2PK65,
            value if value == OutputType::P2PK33 as u8 => OutputType::P2PK33,
            value if value == OutputType::P2PKH as u8 => OutputType::P2PKH,
            value if value == OutputType::P2SH as u8 => OutputType::P2SH,
            value if value == OutputType::P2WPKH as u8 => OutputType::P2WPKH,
            value if value == OutputType::P2WSH as u8 => OutputType::P2WSH,
            value if value == OutputType::P2TR as u8 => OutputType::P2TR,
            value if value == OutputType::P2A as u8 => OutputType::P2A,
            _ => unreachable!("AddressKey only stores address output types"),
        }
    }

    #[inline(always)]
    fn type_index(self) -> TypeIndex {
        TypeIndex::from(self.0 as u32)
    }
}

/// Cache for address data within a flush interval. Emptied addresses stay in
/// place: their UTXO count tells funded and empty apart at flush.
#[derive(Default)]
pub struct AddrCache {
    shards: [ByAddrType<FxHashMap<TypeIndex, SourcedAddrData>>; SHARDS],
    /// The addresses whose key was still hidden in the batch, and the transaction that exposed each
    /// (u32::MAX while no spend has exposed it). One the batch touches and this leaves out was
    /// exposed before it.
    exposed_by: [ByAddrType<FxHashMap<TypeIndex, TxIndex>>; SHARDS],
    /// Reusable scratch space for the unique addresses touched by one batch.
    addresses: Vec<AddressKey>,
}

impl AddrCache {
    /// Start a batch: load existing addresses it touches once. New addresses are
    /// initialized when their first block assigns transaction counts.
    pub fn load_addresses(
        &mut self,
        addresses: impl Iterator<Item = (OutputType, TypeIndex)>,
        first_addr_indexes: &ByAddrType<TypeIndex>,
        state_readers: &AddrReaders,
        state: &AddrStateVecs,
    ) {
        for exposed_by in self.exposed_by.iter_mut().flat_map(ByAddrType::values_mut) {
            exposed_by.clear();
        }
        self.addresses.clear();
        let first_addr_indexes = first_addr_indexes.output_type_refs();
        self.addresses.extend(
            addresses
                .filter(|&(ty, index)| {
                    first_addr_indexes[ty as usize].is_some_and(|&first| index < first)
                })
                .map(|(ty, index)| AddressKey::new(ty, index)),
        );
        self.addresses.par_sort_unstable();
        self.addresses.dedup();
        let shards = &self.shards;

        let loaded: Vec<_> = self
            .addresses
            .par_chunks(AddrReaders::LOADED_AT_ONCE)
            .map(|addresses| {
                let missing: Vec<_> = addresses
                    .iter()
                    .map(|address| (address.addr_type(), address.type_index()))
                    .filter(|&(addr_type, type_index)| {
                        !shards[shard_of(type_index)]
                            .get_unwrap(addr_type)
                            .contains_key(&type_index)
                    })
                    .collect();
                let sources = state_readers.load(state, &missing);
                (missing, sources)
            })
            .collect();

        for (missing, sources) in loaded {
            for ((addr_type, type_index), source) in missing.into_iter().zip(sources) {
                self.shards[shard_of(type_index)]
                    .get_mut_unwrap(addr_type)
                    .insert(type_index, source);
            }
        }
    }

    /// Cached addresses, across types.
    pub fn len(&self) -> usize {
        self.shards
            .iter()
            .flat_map(|shard| shard.iter())
            .map(|(_, addrs)| addrs.len())
            .sum()
    }

    /// Each shard's cached addresses and the batch's hidden ones per type, shard by shard, for
    /// processing them apart.
    pub fn shards_mut(
        &mut self,
    ) -> impl Iterator<
        Item = (
            OutputType,
            &mut FxHashMap<TypeIndex, SourcedAddrData>,
            &mut FxHashMap<TypeIndex, TxIndex>,
        ),
    > {
        self.shards
            .iter_mut()
            .flat_map(|shard| shard.iter_mut())
            .zip(self.exposed_by.iter_mut().flat_map(ByAddrType::values_mut))
            .map(|((output_type, addrs), exposed_by)| (output_type, addrs, exposed_by))
    }

    /// Persist pending address states. Each table keeps room for as many addresses as it just
    /// held, so a type the chain moved away from stops holding its peak.
    /// Records each address's final data in `changed` too, when given.
    pub fn flush_into(
        &mut self,
        state: &mut AddrStateVecs,
        changed: Option<&mut Changed>,
    ) -> Result<()> {
        let lengths = self
            .shards
            .each_ref()
            .map(|shard| ByAddrType::from_fn(|id| id.select(shard).len()));
        state.apply_updates(&mut self.shards, changed)?;
        for (shard, lengths) in self.shards.iter_mut().zip(lengths) {
            for (addrs, len) in shard.values_mut().zip(lengths.values()) {
                addrs.shrink_to(*len);
            }
        }
        Ok(())
    }
}

impl ExposedLookup for AddrCache {
    #[inline]
    fn exposing_tx(&self, output_type: OutputType, type_index: TypeIndex) -> Option<TxIndex> {
        self.exposed_by[shard_of(type_index)]
            .get_unwrap(output_type)
            .get(&type_index)
            .copied()
    }
}
