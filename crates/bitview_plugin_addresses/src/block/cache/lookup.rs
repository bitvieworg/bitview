use bitview_primitives::TypeIndex;
use bitview_primitives::{OutputType, TxIndex};
use rustc_hash::FxHashMap;

use crate::addr::{AddrReceiveStatus, FundedAddressData, SourcedAddrData};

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

    pub fn add_tx_count(&mut self, type_index: TypeIndex, tx_count: u32) {
        self.addrs.entry(type_index).or_default().tx_count += tx_count;
    }

    /// A payment found the address's key hidden.
    #[inline]
    pub fn still_hidden(&mut self, type_index: TypeIndex) {
        self.exposed_by.insert(type_index, NONE_YET);
    }

    /// The address first spent, in `tx_index`.
    #[inline]
    pub fn exposed_by(&mut self, type_index: TypeIndex, tx_index: TxIndex) {
        self.exposed_by.insert(type_index, tx_index);
    }

    pub fn contains(&self, type_index: TypeIndex) -> bool {
        self.addrs.contains_key(&type_index)
    }

    /// [`Self::add_tx_count`] has added every address the block pays.
    pub fn with_receive<R>(
        &mut self,
        type_index: TypeIndex,
        f: impl FnOnce(&mut FundedAddressData, AddrReceiveStatus) -> R,
    ) -> R {
        let addr_data = self
            .addrs
            .get_mut(&type_index)
            .expect("Addr must exist for receive");
        let status = AddrReceiveStatus::of(&addr_data.data);
        f(&mut addr_data.data, status)
    }

    #[inline]
    pub fn with_send<R>(
        &mut self,
        type_index: TypeIndex,
        f: impl FnOnce(&mut FundedAddressData) -> R,
    ) -> R {
        let addr_data = self
            .addrs
            .get_mut(&type_index)
            .expect("Addr must exist for send");
        f(&mut addr_data.data)
    }
}
