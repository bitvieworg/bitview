use bitview_primitives::TypeIndex;
use bitview_primitives::{OutputType, TxIndex};
use rustc_hash::FxHashMap;

use crate::addr::{FundedAddressData, SourcedAddrData};

/// The exposing transaction of an address no spend has exposed: after every other.
pub(crate) const NONE_YET: TxIndex = TxIndex::new(u32::MAX);

/// Batch-scoped exposure lookup shared by the incremental cache and Pass 1 bulk outflow.
pub(crate) trait ExposedLookup {
    fn exposing_tx(&self, output_type: OutputType, type_index: TypeIndex) -> Option<TxIndex>;

    #[inline]
    fn was_exposed_before(
        &self,
        output_type: OutputType,
        type_index: TypeIndex,
        tx_index: TxIndex,
    ) -> bool {
        output_type.pubkey_exposed_at_funding()
            || output_type.pubkey_exposed_by_spending()
                && self
                    .exposing_tx(output_type, type_index)
                    .is_none_or(|exposing| exposing < tx_index)
    }

    #[inline]
    fn was_hidden_after(
        &self,
        output_type: OutputType,
        type_index: TypeIndex,
        tx_index: TxIndex,
    ) -> bool {
        output_type.pubkey_exposed_by_spending()
            && self
                .exposing_tx(output_type, type_index)
                .is_some_and(|exposing| exposing > tx_index)
    }
}

/// Cached address data of one output type.
pub struct AddrTypeLookup<'a> {
    addrs: &'a mut FxHashMap<TypeIndex, SourcedAddrData>,
    exposed_by: &'a mut FxHashMap<TypeIndex, TxIndex>,
}

impl<'a> AddrTypeLookup<'a> {
    pub fn new(
        addrs: &'a mut FxHashMap<TypeIndex, SourcedAddrData>,
        exposed_by: &'a mut FxHashMap<TypeIndex, TxIndex>,
    ) -> Self {
        Self { addrs, exposed_by }
    }

    /// The address's record, a new one the first time it is seen.
    #[inline]
    pub fn addr(&mut self, type_index: TypeIndex) -> &mut FundedAddressData {
        &mut self.addrs.entry(type_index).or_default().data
    }

    /// The address's key was hidden before the block, whose first spend of it is in `tx_index`
    /// ([`NONE_YET`]: none).
    #[inline]
    pub fn exposed_by(&mut self, type_index: TypeIndex, tx_index: TxIndex) {
        self.exposed_by.insert(type_index, tx_index);
    }
}
