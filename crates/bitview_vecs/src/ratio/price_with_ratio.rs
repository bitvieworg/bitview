use bitview_primitives::choices;
use bitview_primitives::leads;
use bitview_primitives::{Multiple, PriceRatio};
use bitview_traversable::{State, Traversable};
use bitview_error::Result;
use bitview_primitives::{Cents, Height, Version};
use derive_more::{Deref, DerefMut};
use vecdb::{Database, ReadableCloneableVec, Rw, StorageMode};

use crate::{IndexSources, LazyPerBlock, Price, RatioPerBlock};

/// A lazy price view with a stored spot/price ratio, which the price's owner computes from what the
/// price is made of: the price itself is in whole cents, coarse where it is a few of them.
#[derive(Deref, DerefMut, Traversable)]
#[traversable(choice = choices::SHOWN, opens = price)]
pub struct PriceWithRatio<M: StorageMode = Rw> {
    #[deref]
    #[deref_mut]
    #[traversable(flatten, rename = "value")]
    #[traversable(choice = "the price")]
    price: Price<LazyPerBlock<Cents, State>>,
    /// Spot price divided by the price described above, taken before that price is rounded to the
    /// cent.
    // (The block's own price over it, whatever that price is averaged over.)
    #[traversable(priced, window = None, statistic = None)]
    #[traversable(flatten, rename = "ratio")]
    #[traversable(lead = leads::PRICE_RATIO)]
    #[traversable(choice = "price divided by it")]
    pub relative: RatioPerBlock<PriceRatio, State, M, Multiple>,
}

impl PriceWithRatio {
    pub fn import<V>(
        db: &Database,
        name: &str,
        version: Version,
        source: &V,
        indexes: &IndexSources,
    ) -> Result<Self>
    where
        V: ReadableCloneableVec<Height, Cents> + ?Sized,
    {
        Ok(Self {
            price: Price::from_height_source(name, version, source, indexes),
            relative: RatioPerBlock::import(db, &format!("{name}_ratio"), version, indexes)?,
        })
    }
}
