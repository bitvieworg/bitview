use bitview_primitives::choices;
use bitview_primitives::leads;
use bitview_primitives::{Multiple, PriceRatio};
use bitview_compute::NumericValue;
use bitview_traversable::{State, Traversable};
use bitview_vecs::{IndexSources, LazyPerBlock, LazyRatioPerBlock, Price, ops::Quotient};
use bitview_error::Result;
use bitview_primitives::{Cents, Height, Version};
use vecdb::{Database, ReadableCloneableVec, Rw, StorageMode};

use crate::Component;

/// The component of a price with no stored spot ratio (a median creation price, a cointime price
/// computed on read), with the price and spot's ratio to it. The ratio is a lazy quotient: one
/// division per value read, no disk.
#[derive(Traversable)]
#[traversable(choice = choices::SHOWN, opens = price)]
pub struct LazyComponent<M: StorageMode = Rw> {
    #[traversable(flatten, rename = "value")]
    #[traversable(choice = "the price")]
    price: Price<LazyPerBlock<Cents, State>>,
    /// Spot price divided by the price described above, taken before that price is rounded to the
    /// cent.
    #[traversable(flatten, rename = "ratio")]
    #[traversable(lead = leads::PRICE_RATIO)]
    #[traversable(choice = "price divided by it")]
    ratio: LazyRatioPerBlock<PriceRatio, State, Multiple>,
    // (The bands stand with the other bands, wherever the price does.)
    #[traversable(flatten)]
    #[traversable(sheet = Price, group = Rarity)]
    pub component: Component<M>,
}

impl LazyComponent {
    /// `price` names the price, its spot ratio and the component's series (its source's id).
    /// `unrounded` is the price the ratio divides by: `source`, not rounded to the cent.
    pub fn import<D: NumericValue>(
        db: &Database,
        price: &str,
        version: Version,
        indexes: &IndexSources,
        source: &impl ReadableCloneableVec<Height, Cents>,
        unrounded: &impl ReadableCloneableVec<Height, D>,
        spot: &impl ReadableCloneableVec<Height, Cents>,
    ) -> Result<Self> {
        let ratio = LazyRatioPerBlock::from_ratio::<Cents, D, Quotient<PriceRatio>>(
            &format!("{price}_ratio"),
            version,
            spot,
            unrounded,
            indexes,
        );
        Ok(Self {
            price: Price::from_height_source(price, version, source, indexes),
            component: Component::import(
                db,
                price,
                version,
                indexes,
                source,
                &ratio.fixed.height,
            )?,
            ratio,
        })
    }
}
