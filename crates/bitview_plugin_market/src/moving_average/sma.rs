use bitview_primitives::choices;
use bitview_primitives::{Multiple, PriceRatio};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{LazyIndexedVec, LazyPerBlock, Price};
use bitview_primitives::{Cents, Version};
use vecdb::{Ident, LazyVec, ReadableCloneableVec, Rw, StorageMode};

use bitview_plugin_mappings::Vecs as MappingsVecs;

use super::{periods::SmaPeriods, vecs::StoredAverage};

#[derive(Traversable)]
#[traversable(client = "Ema")]
pub(crate) struct SmaVecs<M: StorageMode = Rw> {
    #[traversable(flatten, statistic = Said("The average of the daily closes"))]
    pub periods: SmaPeriods<StoredAverage<M>>,
    /// Mayer Multiple: Bitcoin spot price divided by its 200-day simple moving
    /// average, taken before that is rounded to the cent; null until the average's 200 days
    /// all close at or after the first exchange price (block 74,641).
    #[traversable(wrap = "200d", rename = "mayer_multiple")]
    #[traversable(lead = "Mayer Multiple: the price divided by the average price of the past 200 days.")]
    pub mayer_multiple: LazyPerBlock<Multiple, State>,
}

/// Philip Swift's Pi cycle top (2019): the price's 111-day simple moving average against twice
/// its 350-day one, both from the simple averages. The averages read the prices up to the block
/// alone.
#[derive(Clone, Traversable)]
#[traversable(choice = choices::SHOWN)]
pub(crate) struct PiCycle {
    /// The 111-day simple moving average, as the other averages are computed.
    #[traversable(lead = "111-day average: the price, averaged over 111 days.")]
    #[traversable(window = Days(111), statistic = Said("The average of the daily closes"))]
    #[traversable(choice = "111-day average")]
    pub sma_111d: Price<LazyPerBlock<Cents, State>>,
    /// Spot price divided by the 111-day average, taken before that is rounded to the cent: null
    /// where the average is.
    #[traversable(lead = "111-day ratio: the price divided by the average price of the past 111 days.")]
    #[traversable(choice = "price divided by the 111-day average")]
    pub sma_111d_ratio: LazyPerBlock<Multiple, State, PriceRatio>,
    /// The 350-day simple moving average, as the other averages are computed.
    #[traversable(lead = "350-day average: the price, averaged over 350 days.")]
    #[traversable(window = Days(350), statistic = Said("The average of the daily closes"))]
    #[traversable(choice = "350-day average")]
    pub sma_350d: Price<LazyPerBlock<Cents, State>>,
    /// Spot price divided by the 350-day average, taken before that is rounded to the cent: null
    /// where the average is.
    #[traversable(lead = "350-day ratio: the price divided by the average price of the past 350 days.")]
    #[traversable(choice = "price divided by the 350-day average")]
    pub sma_350d_ratio: LazyPerBlock<Multiple, State, PriceRatio>,
    /// Twice the 350-day simple moving average: the line the 111-day one crosses at a top in
    /// Philip Swift's Pi cycle top (2019). Null until the 350-day window is wholly priced.
    #[traversable(lead = "Pi cycle top line: twice the price's 350-day average.")]
    #[traversable(choice = "its line")]
    pub line: Price<LazyPerBlock<Cents, State>>,
    /// Philip Swift's Pi cycle top (2019): the 111-day simple moving average divided by twice the
    /// 350-day one. At or above 1, the 111-day average is at or above the line: the top signal.
    /// Null until the 350-day window is wholly priced (from the first exchange price, block
    /// 74,641).
    #[traversable(lead = "Pi cycle top: the average price of the past 111 days, divided by twice that of the past 350. Philip Swift, the author, takes 1 or more as the mark of a high.")]
    #[traversable(choice = "the signal")]
    pub top: LazyPerBlock<Multiple, State>,
}

impl PiCycle {
    pub(crate) fn new(
        version: Version,
        periods: &SmaPeriods<StoredAverage>,
        mappings: &MappingsVecs,
    ) -> Self {
        let (short, long) = (&periods._111d.cents, &periods._350d.cents);
        let line = Price::from_height_source(
            "pi_cycle_top_line",
            version,
            &LazyVec::new(
                "pi_cycle_top_line_cents_source",
                version,
                long.read_only_boxed_clone(),
                |_, cents: Cents| cents * 2,
            ),
            mappings,
        );
        let top = LazyPerBlock::from_height_source::<Ident>(
            "pi_cycle_top",
            version,
            &LazyIndexedVec::new(
                "pi_cycle_top_source",
                version,
                short,
                long,
                |_, short: Cents, long: Cents| Multiple::from(f64::from(short) / (2.0 * f64::from(long))),
            ),
            mappings,
        );
        let (short, long) = (&periods._111d.price, &periods._350d.price);
        Self {
            sma_111d: Price::clone(short),
            sma_111d_ratio: short.relative.ratio.clone(),
            sma_350d: Price::clone(long),
            sma_350d_ratio: long.relative.ratio.clone(),
            line,
            top,
        }
    }
}
