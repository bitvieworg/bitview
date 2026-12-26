use bitview_primitives::{Index, with_resolution_fields};
use bitview_primitives::Height;
use rangeindex::SharedRangeMap;
use vecdb::ReadableVec;

use crate::{Midnight, RangeMapVec, shapes::PerResolution};

macro_rules! define_index_sources {
    (
        periods { $($field:ident: $index:ident => $param:ident,)* }
        epochs { $($epoch:ident: $epoch_index:ident => $epoch_param:ident,)* }
    ) => {
        use bitview_primitives::{$($index,)* $($epoch_index,)*};

        #[derive(Clone)]
        pub struct IndexSources {
            pub first_height: PerResolution<
                $(RangeMapVec<$index, Height>,)*
                $(RangeMapVec<$epoch_index, Height>,)*
            >,
            /// [`crate::Midnights::starts`].
            pub midnights: SharedRangeMap<Height, Midnight>,
        }

        impl IndexSources {
            /// The first block of period `row` of a date-based, halving or epoch `index` (the
            /// next period's when it holds none); `None` past the last period.
            pub fn first_height_at(&self, index: Index, row: usize) -> Option<Height> {
                match index {
                    $(Index::$index => self.first_height.$field.collect_one_at(row),)*
                    $(Index::$epoch_index => self.first_height.$epoch.collect_one_at(row),)*
                    _ => unreachable!("{index:?} has no periods"),
                }
            }

            /// [`Self::first_height_at`] every period of `index`, from one version of the map.
            pub fn first_heights(&self, index: Index) -> Vec<Height> {
                match index {
                    $(Index::$index => self.first_height.$field.collect(),)*
                    $(Index::$epoch_index => self.first_height.$epoch.collect(),)*
                    _ => unreachable!("{index:?} has no periods"),
                }
            }
        }
    };
}

with_resolution_fields!(define_index_sources);
