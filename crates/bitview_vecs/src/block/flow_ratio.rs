use bitview_primitives::{Height, Version, with_resolution_fields};
use bitview_traversable::{Traversable, Whole};
use schemars::JsonSchema;
use vecdb::{BinaryTransform, CheckedSub, Formattable, VecValue};

use crate::{LazyFlow, LazyIndexedVec, shapes::PerResolution};

type Of<I, N, D, T> = LazyIndexedVec<I, N, D, T, fn(I, N, D) -> T>;

macro_rules! define_flow_ratio {
    (
        periods { $($field:ident: $index:ident => $param:ident,)* }
        epochs { $($epoch:ident: $epoch_index:ident => $epoch_param:ident,)* }
    ) => {
        use bitview_primitives::{$($index,)* $($epoch_index,)*};

        type Periods<N, D, T> = PerResolution<
            $(Of<$index, Option<N>, Option<D>, Option<T>>,)*
            $(Of<$epoch_index, N, D, T>,)*
        >;

        /// One flow over another, `F` of their totals: a block's, and those of a whole period, so
        /// a period's is never a mean of its blocks'.
        #[derive(Clone, Traversable)]
        #[traversable(merge)]
        pub struct LazyFlowRatio<N, D, T>
        where
            N: VecValue,
            D: VecValue,
            T: VecValue + Formattable + PartialOrd + JsonSchema,
        {
            #[traversable(period = Whole)]
            pub height: Of<Height, N, D, T>,
            #[traversable(flatten, period = Whole)]
            periods: Box<Periods<N, D, T>>,
        }

        impl<N, D, T> LazyFlowRatio<N, D, T>
        where
            N: VecValue + CheckedSub + Default + Formattable + PartialOrd + JsonSchema,
            D: VecValue + CheckedSub + Default + Formattable + PartialOrd + JsonSchema,
            T: VecValue + Formattable + PartialOrd + JsonSchema,
        {
            pub fn new<F: BinaryTransform<N, D, T>>(
                name: &str,
                version: Version,
                numerator: &LazyFlow<N>,
                denominator: &LazyFlow<D>,
            ) -> Self {
                let (over, under) = (&numerator.periods, &denominator.periods);
                Self {
                    height: LazyIndexedVec::new(
                        name, version, &numerator.height, &denominator.height, |_, n, d| F::apply(n, d),
                    ),
                    periods: Box::new(PerResolution {
                        $($field: LazyIndexedVec::new(
                            name, version, &over.$field, &under.$field,
                            |_, n, d| Some(F::apply(n?, d?)),
                        ),)*
                        $($epoch: LazyIndexedVec::new(
                            name, version, &over.$epoch, &under.$epoch, |_, n, d| F::apply(n, d),
                        ),)*
                    }),
                }
            }
        }
    };
}

with_resolution_fields!(define_flow_ratio);
