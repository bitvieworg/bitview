use std::marker::PhantomData;

use bitview_primitives::{Height, Version, with_resolution_fields};
use bitview_traversable::{AtLastBlock, Traversable, Whole};
use schemars::JsonSchema;
use vecdb::{BinaryTransform, CheckedSub, Formattable, ReadableCloneableVec, VecValue};

use crate::{LazyFlow, LazyIndexedVec, Resolutions, shapes::PerResolution};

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
        /// a period's is never a mean of its blocks'. Or a flow over a level, as it is at the block
        /// or at the period's end.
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
            D: VecValue + PartialOrd + JsonSchema,
            T: VecValue + Formattable + PartialOrd + JsonSchema,
        {
            pub fn new<F: BinaryTransform<N, D, T>>(
                name: &str,
                version: Version,
                numerator: &LazyFlow<N>,
                denominator: &LazyFlow<D>,
            ) -> Self
            where
                D: CheckedSub + Default + Formattable,
            {
                Self::over(name, version, numerator, &denominator.height, &denominator.periods.0, PhantomData::<F>)
            }

            pub fn over_level<F: BinaryTransform<N, D, T>, W: AtLastBlock>(
                name: &str,
                version: Version,
                numerator: &LazyFlow<N>,
                level: &Resolutions<D, W>,
            ) -> Self {
                Self::over(name, version, numerator, level.height_source(), &level.0, PhantomData::<F>)
            }

            fn over<F: BinaryTransform<N, D, T>, $($param,)* $($epoch_param,)*>(
                name: &str,
                version: Version,
                numerator: &LazyFlow<N>,
                height: &impl ReadableCloneableVec<Height, D>,
                under: &PerResolution<$($param,)* $($epoch_param,)*>,
                _: PhantomData<F>,
            ) -> Self
            where
                $($param: ReadableCloneableVec<$index, Option<D>>,)*
                $($epoch_param: ReadableCloneableVec<$epoch_index, D>,)*
            {
                let over = &numerator.periods;
                Self {
                    height: LazyIndexedVec::new(name, version, &numerator.height, height, |_, n, d| F::apply(n, d)),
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
