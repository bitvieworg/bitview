use bitview_primitives::TypeIndex;
use bitview_primitives::{AddressBytes, OutputType};
use vecdb::{BytesVecReader, ReadableVec, Ro, Rw};

use crate::{AddrsVecs, vecs::LazyAddrBytesVec};

macro_rules! addr_readers {
    (
        stored: [$(($sv:ident, $sf:ident, $si:path, $sb:path)),+ $(,)?],
        lazy: [$(($lv:ident, $lf:ident, $li:path, $lb:path)),+ $(,)?],
    ) => {
        pub struct AddrReaders {
            $(pub $sf: BytesVecReader<$si, $sb>,)+
            $(pub $lf: LazyAddrBytesVec<$li, $lb>,)+
        }

        impl AddrReaders {
            pub fn is_lazy(&self, output_type: OutputType) -> bool {
                matches!(output_type, $(OutputType::$lv)|+)
            }

            pub fn get(&self, output_type: OutputType, type_index: TypeIndex) -> Option<AddressBytes> {
                let index = usize::from(type_index);
                match output_type {
                    $(OutputType::$sv => self.$sf.try_get_at(index).map(Into::into),)+
                    $(OutputType::$lv => self.$lf.collect_one_at(index).map(Into::into),)+
                    _ => None,
                }
            }

            /// Reads `indexes` (must be sorted ascending) for `output_type`, batching `.blk` I/O
            /// for lazy types. Returns fewer items than `indexes.len()` on missing or unreadable
            /// data.
            pub fn read_sorted(
                &self,
                output_type: OutputType,
                indexes: &[TypeIndex],
            ) -> Vec<AddressBytes> {
                match output_type {
                    $(OutputType::$sv => indexes
                        .iter()
                        .filter_map(|&ti| self.$sf.try_get_at(usize::from(ti)).map(Into::into))
                        .collect(),)+
                    $(OutputType::$lv => {
                        let idxs: Vec<usize> = indexes.iter().map(|&ti| usize::from(ti)).collect();
                        self.$lf
                            .read_sorted_at(&idxs)
                            .into_iter()
                            .map(Into::into)
                            .collect()
                    })+
                    _ => Vec::new(),
                }
            }

            pub fn prefetch_all(
                &self,
                output_type: OutputType,
                indexes: impl IntoIterator<Item = TypeIndex>,
            ) {
                match output_type {
                    $(OutputType::$sv => {
                        self.$sf
                            .prefetch_all(indexes.into_iter().map(<$si>::from));
                    })+
                    $(OutputType::$lv => {
                        let idxs: Vec<usize> = indexes.into_iter().map(usize::from).collect();
                        self.$lf.prefetch_all_at(&idxs);
                    })+
                    _ => {}
                }
            }
        }

        impl AddrsVecs<Rw> {
            pub fn addr_readers(&self) -> AddrReaders {
                AddrReaders {
                    $($sf: self.$sf.bytes.reader(),)+
                    $($lf: self.$lf.bytes.clone(),)+
                }
            }
        }

        impl AddrsVecs<Ro> {
            pub fn addr_readers(&self) -> AddrReaders {
                AddrReaders {
                    $($sf: self.$sf.bytes.reader(),)+
                    $($lf: self.$lf.bytes.clone(),)+
                }
            }
        }
    };
}

with_indexer_addr_types!(addr_readers);
