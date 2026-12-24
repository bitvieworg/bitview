use bitview_primitives::choices;
use bitview_primitives::{Multiple, PriceRatio};
use bitview_traversable::{State, Traversable};
use bitview_error::Result;
use bitview_primitives::{Cents, Height, Version};
use derive_more::{Deref, DerefMut};
use vecdb::{Database, Ident, ReadableCloneableVec, Rw, StorageMode};

use crate::{IndexSources, LazyPerBlock, PriceWithRatio};

/// A price with its spot ratio, and that ratio again under its MVRV name.
#[derive(Deref, DerefMut, Traversable)]
#[traversable(choice = choices::SHOWN)]
pub struct PriceWithMvrv<M: StorageMode = Rw> {
    #[deref]
    #[deref_mut]
    #[traversable(flatten)]
    price: PriceWithRatio<M>,
    /// MVRV (market value to realized value): spot price divided by the price described above,
    /// the same values as that price's `_ratio` series.
    #[traversable(priced)]
    #[traversable(lead = "MVRV: the price divided by a reference price (market value to realized value), above 1 while the price is higher.")]
    #[traversable(choice = "price divided by it")]
    #[traversable(twin)]
    mvrv: LazyPerBlock<Multiple, State>,
}

impl PriceWithMvrv {
    pub fn import<V>(
        db: &Database,
        name: &str,
        mvrv_name: &str,
        version: Version,
        source: &V,
        indexes: &IndexSources,
    ) -> Result<Self>
    where
        V: ReadableCloneableVec<Height, Cents> + ?Sized,
    {
        let price = PriceWithRatio::import(db, name, version, source, indexes)?;
        Ok(Self {
            mvrv: LazyPerBlock::from_lazy::<Ident, PriceRatio>(
                mvrv_name,
                version,
                &price.relative.ratio,
            ),
            price,
        })
    }
}
