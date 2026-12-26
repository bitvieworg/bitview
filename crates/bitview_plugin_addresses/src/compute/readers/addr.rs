use bitview_primitives::{ExtendedEmptyAddressIndex, FundedAddressIndex, TypeIndex};
use crate::addr::{
    AddrOrigin, AddressState, DecodedAddrState, EmptyAddressData, FundedAddressData, SourcedAddrData,
};
use bitview_primitives::OutputType;
use vecdb::{BytesVecReader, OverflowVecReader};

use crate::addr::AddrStateVecs;

macro_rules! addr_readers {
    ($(($variant:ident, $field:ident, $length:ident, $index:path, $bytes:path)),+ $(,)?) => {
        pub struct AddrReaders {
            $($field: BytesVecReader<$index, AddressState>,)+
            funded: OverflowVecReader<FundedAddressIndex, FundedAddressData>,
            extended_empty: OverflowVecReader<ExtendedEmptyAddressIndex, EmptyAddressData>,
        }

        impl AddrReaders {
            pub fn new(state: &AddrStateVecs) -> Self {
                Self {
                    $($field: state.$field.reader(),)+
                    funded: state.funded.reader(),
                    extended_empty: state.extended_empty.reader(),
                }
            }

            fn state(
                &self,
                vecs: &AddrStateVecs,
                addr_type: OutputType,
                type_index: TypeIndex,
            ) -> AddressState {
                let state = match addr_type {
                    $(OutputType::$variant => {
                        vecs.$field.get_with_reader(type_index.into(), &self.$field)
                    })+
                    _ => unreachable!("invalid address type: {addr_type:?}"),
                };
                state.unwrap()
            }

            /// Whether the state of this address is written.
            pub fn holds(&self, addr_type: OutputType, type_index: TypeIndex) -> bool {
                let written = match addr_type {
                    $(OutputType::$variant => self.$field.stored_len(),)+
                    _ => unreachable!("invalid address type: {addr_type:?}"),
                };
                usize::from(type_index) < written
            }

            /// Starts reading the states of addresses of one type.
            fn prefetch_states(
                &self,
                addr_type: OutputType,
                indexes: impl Iterator<Item = TypeIndex>,
            ) {
                match addr_type {
                    $(OutputType::$variant => self.$field.prefetch_all(indexes.map(Into::into)),)+
                    _ => unreachable!("invalid address type: {addr_type:?}"),
                }
            }
        }
    };
}

bitview_primitives::with_address_storage_types!(addr_readers);

impl AddrReaders {
    /// How many addresses one call of [`Self::load`] is best given, on as many threads as there are cores. A cold page
    /// read through the mapping is a fault, one at a time per thread, and on macOS more threads only make the faults of
    /// one mapping wait for each other: 8,000 pages took an M6 81 ms on 12 threads, 469 on 36, and 50 on 12 that first
    /// told the disk about 256 at a time.
    pub const LOADED_AT_ONCE: usize = 256;

    /// Loads `addresses`, those of one type side by side: the disk is told about all their states before the first is
    /// read, then about all the data those point to.
    pub fn load(
        &self,
        vecs: &AddrStateVecs,
        addresses: &[(OutputType, TypeIndex)],
    ) -> Vec<SourcedAddrData> {
        for of_type in addresses.chunk_by(|(a, _), (b, _)| a == b) {
            self.prefetch_states(of_type[0].0, of_type.iter().map(|&(_, index)| index));
        }
        let states: Vec<_> = addresses
            .iter()
            .map(|&(addr_type, index)| self.state(vecs, addr_type, index).decode())
            .collect();

        self.funded.prefetch_all(states.iter().filter_map(|state| match state {
            DecodedAddrState::Funded(index) => Some(*index),
            _ => None,
        }));
        self.extended_empty.prefetch_all(states.iter().filter_map(|state| match state {
            DecodedAddrState::ExtendedEmpty(index) => Some(*index),
            _ => None,
        }));
        states
            .into_iter()
            .map(|state| match state {
                DecodedAddrState::Funded(index) => SourcedAddrData {
                    origin: AddrOrigin::Funded(index),
                    data: self.funded_data(vecs, index),
                },
                DecodedAddrState::ExtendedEmpty(index) => SourcedAddrData {
                    origin: AddrOrigin::ExtendedEmpty(index),
                    data: self.extended_empty_data(vecs, index).into(),
                },
                DecodedAddrState::Empty(data) => SourcedAddrData {
                    origin: AddrOrigin::InlineEmpty,
                    data: data.into(),
                },
            })
            .collect()
    }

    #[inline]
    fn funded_data(
        &self,
        vecs: &AddrStateVecs,
        index: FundedAddressIndex,
    ) -> FundedAddressData {
        vecs.funded.get_with_reader(index, &self.funded).unwrap()
    }

    #[inline]
    fn extended_empty_data(
        &self,
        vecs: &AddrStateVecs,
        index: ExtendedEmptyAddressIndex,
    ) -> EmptyAddressData {
        vecs.extended_empty
            .get_with_reader(index, &self.extended_empty)
            .unwrap()
    }
}
