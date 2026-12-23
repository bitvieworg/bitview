use bitview_traversable::{RunningTotal, Total};
use bitview_primitives::{Dollars, Version};
use vecdb::Convert;

use crate::{Fiat, FiatType, LazyFlow, LazyPerBlock, Resolutions};

/// Per-block fiat values and period totals derived from cumulative cents.
pub type LazyFiatBlock<C> = Fiat<LazyFlow<C>, LazyPerBlock<Dollars, Total, C>>;

impl<C: FiatType> LazyFiatBlock<C> {
    /// Over the running total's period views, shared with its other readers.
    pub(crate) fn from_cumulative(
        name: &str,
        version: Version,
        cumulative: &Resolutions<C, RunningTotal>,
    ) -> Self {
        let cents = LazyFlow::new(&format!("{name}_cents"), version, cumulative);
        let usd = LazyPerBlock::from_flow::<Convert>(name, version, &cents);
        Self { usd, cents }
    }
}
