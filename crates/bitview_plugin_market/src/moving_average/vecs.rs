use bitview_traversable::Traversable;
use bitview_vecs::{CachedSeries, PriceWithRatio};
use bitview_primitives::Cents;
use vecdb::{Rw, StorageMode};

use super::{
    periods::Periods,
    sma::{PiCycle, SmaVecs},
};

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Simple moving average of Bitcoin's daily closes (UTC days, each closing at its last
    /// block's price; a day without a block carries the previous close). At a block, the block's
    /// own price stands in for its day's close: the average of the previous days' closes and the
    /// block's price. Null until every day of the window closes at or after the first exchange
    /// price (block 74,641).
    #[traversable(
        lead = "Average price: the plain average of the price's daily closes over the period, also called a simple moving average (SMA)."
    )]
    #[traversable(
        also(
            "price_sma_200w",
            "The average here is the 200-week moving average; the 200-week moving average heatmap colors the price by how fast that average rises."
        ),
        also(
            "price_sma_2y",
            "The 2-year MA multiplier compares the price with its 2-year average and with five times that average."
        )
    )]
    pub(crate) sma: SmaVecs<M>,
    /// Philip Swift's Pi cycle top (2019), from two more simple moving averages computed as
    /// those above.
    #[traversable(lead = "Pi cycle top: Philip Swift's top signal from two of the price's averages.")]
    pub(crate) pi_cycle: PiCycle,
    /// Exponential moving average of Bitcoin's daily closes (UTC days, each closing at its last
    /// block's price; a day without a block carries the previous close), with
    /// `alpha = 2 / (days + 1)`: each day's average is `alpha` times its close plus `1 - alpha`
    /// times the previous day's. At a block, the block's own price stands in for its day's close.
    /// It starts at the first exchange price (block 74,641), at that price; null before.
    #[traversable(
        lead = "Average, recent days first: an average of past daily closes in which recent ones count the most, also called an exponential moving average (EMA)."
    )]
    #[traversable(client = "Ema", statistic = Said("The exponential average of the daily closes"))]
    pub(crate) ema: Periods<StoredAverage<M>>,
}

/// A moving average's price family and the whole cents it is computed into.
#[derive(Traversable)]
pub(crate) struct StoredAverage<M: StorageMode = Rw> {
    #[traversable(flatten)]
    pub price: PriceWithRatio<M>,
    #[traversable(hidden)]
    pub cents: CachedSeries<Cents, M>,
}
