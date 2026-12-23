use bitview_traversable::AtLastBlock;
use bitview_compute::NumericValue;
use bitview_primitives::{Dollars, Height, Version};
use vecdb::{Convert, Ident, ReadableCloneableVec};

use crate::{Fiat, FiatType, IndexSources, LazyPerBlock};

/// Cents and USD views over one cents source.
pub type LazyFiatPerBlock<C, W> = Fiat<LazyPerBlock<C, W>, LazyPerBlock<Dollars, W, C>>;

impl<C: FiatType, W: AtLastBlock> LazyFiatPerBlock<C, W> {
    pub(crate) fn from_lazy(name: &str, version: Version, source: &LazyPerBlock<C, W>) -> Self
    where
        C: NumericValue,
    {
        let cents = LazyPerBlock::from_lazy::<Ident, C>(&format!("{name}_cents"), version, source);
        let usd = LazyPerBlock::from_lazy::<Convert, C>(name, version, source);
        Self { usd, cents }
    }

    pub fn from_cents_source(
        name: &str,
        version: Version,
        source: &(impl ReadableCloneableVec<Height, C> + ?Sized),
        indexes: &IndexSources,
    ) -> Self
    where
        C: NumericValue,
    {
        let source = LazyPerBlock::from_height_source::<Ident>(
            &format!("{name}_cents"),
            version,
            source,
            indexes,
        );
        Self::from_lazy(name, version, &source)
    }
}
