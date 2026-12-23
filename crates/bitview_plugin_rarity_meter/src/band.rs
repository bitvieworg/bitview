use bitview_compute::NumericValue;
use bitview_primitives::{Cents, Multiple, PartsPerMillion32};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{LazyPerBlock, LazyRatioPerBlock, PerBlock, Price};
use schemars::JsonSchema;
use vecdb::{Rw, StorageMode};

// Each lead below ends the sentence its percentile opens ("The 95% rarity band:").

/// A reference price's band.
#[derive(Clone, Traversable)]
pub struct Band {
    #[traversable(flatten, lead = "the level the price-to-reference ratio was below in that share of its history. Above the 95% band, the ratio is rarely so high; below the 5% one, rarely so low.")]
    pub ratio: LazyRatioPerBlock<PartsPerMillion32, State, Multiple>,
    #[traversable(lead = "the price whose ratio to a reference price would top that share of the ratio's history. Above the 95% band, the price is rarely so high against that reference; below the 5% one, rarely so low.")]
    pub band: Price<LazyPerBlock<Cents, State>>,
}

/// A measure's band.
#[derive(Traversable)]
pub struct MeasureBand<T: NumericValue + JsonSchema, M: StorageMode = Rw> {
    #[traversable(flatten, lead = "the value a measure was below in that share of its history. Above the 95% band, the measure is rarely so high; below the 5% one, rarely so low.")]
    pub value: PerBlock<T, State, M>,
}

/// A combined meter's band.
#[derive(Traversable)]
pub struct MeterBand<M: StorageMode = Rw> {
    #[traversable(flatten, lead = "a price drawn from the bands of several reference prices. Below the low bands, at least one of them finds the price rarely so low; above the high ones, at least one finds it rarely so high; those between are spaced from the 5% to the 95%.")]
    pub price: Price<PerBlock<Cents, State, M>>,
}
