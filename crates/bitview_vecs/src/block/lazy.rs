use std::marker::PhantomData;

use bitview_traversable::{AtLastBlock, PeriodWord, Total, Traversable};
use bitview_primitives::{Height, Version};
use derive_more::{Deref, DerefMut};
use schemars::JsonSchema;
use vecdb::{
    CheckedSub, Formattable, LazyVec, ReadOnlyClone, ReadableBoxedVec, ReadableCloneableVec,
    UnaryTransform, VecValue,
};

use crate::{DerivedResolutions, IndexSources, LazyFlow, Resolutions};
use bitview_compute::ComputedVecValue;

/// A value per block read from another and its period views, `W` saying how blocks make a period.
#[derive(Clone, Deref, DerefMut, Traversable)]
#[traversable(merge)]
pub struct LazyPerBlock<T, W, S1T = T>
where
    T: VecValue + PartialOrd + JsonSchema,
    W: PeriodWord,
    S1T: VecValue,
{
    #[traversable(period = W)]
    pub height: LazyVec<Height, T, S1T>,
    #[deref]
    #[deref_mut]
    #[traversable(flatten, period = W)]
    resolutions: Box<DerivedResolutions<T, S1T>>,
    #[traversable(skip)]
    word: PhantomData<W>,
}

impl<T, W, S1T> LazyPerBlock<T, W, S1T>
where
    T: VecValue + PartialOrd + JsonSchema + 'static,
    W: AtLastBlock,
    S1T: VecValue + PartialOrd + JsonSchema,
{
    /// Reuse the resolutions' source and cache for the height view as well.
    pub fn from_resolutions<F: UnaryTransform<S1T, T>>(
        name: &str,
        version: Version,
        resolutions: &Resolutions<S1T, W>,
    ) -> Self {
        Self {
            height: LazyVec::transformed::<F>(
                name,
                version,
                resolutions.height_source().read_only_boxed_clone(),
            ),
            resolutions: Box::new(DerivedResolutions::from_resolutions::<F>(
                name,
                version,
                resolutions,
            )),
            word: PhantomData,
        }
    }

    /// Build uncached views. Cache ownership belongs to the source, not its views.
    pub fn from_height_source<F: UnaryTransform<S1T, T>>(
        name: &str,
        version: Version,
        height_source: &(impl ReadableCloneableVec<Height, S1T> + ?Sized),
        indexes: &IndexSources,
    ) -> Self {
        let resolutions = Resolutions::from_source(name, height_source, version, indexes);
        Self::from_resolutions::<F>(name, version, &resolutions)
    }

}

impl<T, S1T> LazyPerBlock<T, Total, S1T>
where
    T: VecValue + PartialOrd + JsonSchema + 'static,
    S1T: VecValue + PartialOrd + JsonSchema,
{
    /// A flow in other units: each block's value and each period's total, transformed.
    pub(crate) fn from_flow<F: UnaryTransform<S1T, T>>(
        name: &str,
        version: Version,
        flow: &LazyFlow<S1T>,
    ) -> Self
    where
        S1T: CheckedSub + Default + Formattable + 'static,
    {
        Self {
            height: LazyVec::transformed::<F>(name, version, flow.height.read_only_boxed_clone()),
            resolutions: Box::new(DerivedResolutions::from_period_sums::<F>(
                name,
                version,
                &flow.periods,
            )),
            word: PhantomData,
        }
    }
}

impl<T, W, S1T> LazyPerBlock<T, W, S1T>
where
    T: VecValue + PartialOrd + JsonSchema + 'static,
    W: PeriodWord,
    S1T: VecValue + PartialOrd + JsonSchema,
{
    pub fn from_lazy<F, S2T>(name: &str, version: Version, source: &LazyPerBlock<S1T, W, S2T>) -> Self
    where
        F: UnaryTransform<S1T, T>,
        S2T: ComputedVecValue + JsonSchema,
    {
        Self {
            height: LazyVec::transformed::<F>(
                name,
                version,
                ReadableBoxedVec::new(source.height.clone()),
            ),
            resolutions: Box::new(DerivedResolutions::from_lazy::<F, S2T>(
                name,
                version,
                &source.resolutions,
            )),
            word: PhantomData,
        }
    }
}

impl<T, W, S1T> ReadOnlyClone for LazyPerBlock<T, W, S1T>
where
    T: VecValue + PartialOrd + JsonSchema,
    W: PeriodWord,
    S1T: VecValue,
{
    type ReadOnly = Self;

    fn read_only_clone(&self) -> Self {
        self.clone()
    }
}
