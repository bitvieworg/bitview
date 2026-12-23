use bitview_traversable::RunningTotal;
use bitview_primitives::{Cents, Dollars, ExactBitcoin, Height, Sats, Version};
use vecdb::{Convert, Ident, ReadableCloneableVec};

use crate::{IndexSources, LazyPerBlock, Resolutions, Value};

pub type LazyCumulativeValuePerBlock = Value<
    LazyPerBlock<Sats, RunningTotal>,
    LazyPerBlock<Cents, RunningTotal>,
    LazyPerBlock<ExactBitcoin, RunningTotal, Sats>,
    LazyPerBlock<Dollars, RunningTotal, Cents>,
>;

impl LazyCumulativeValuePerBlock {
    pub fn from_sources(
        name: &str,
        version: Version,
        cumulative_sats: &(impl ReadableCloneableVec<Height, Sats> + ?Sized),
        cumulative_cents: &(impl ReadableCloneableVec<Height, Cents> + ?Sized),
        indexes: &IndexSources,
    ) -> Self {
        Self::from_resolutions(
            name,
            version,
            &Resolutions::from_source(&format!("{name}_sats"), cumulative_sats, version, indexes),
            &Resolutions::from_source(&format!("{name}_cents"), cumulative_cents, version, indexes),
        )
    }

    /// Over the running totals' period views, shared with their other readers.
    pub(crate) fn from_resolutions(
        name: &str,
        version: Version,
        cumulative_sats: &Resolutions<Sats, RunningTotal>,
        cumulative_cents: &Resolutions<Cents, RunningTotal>,
    ) -> Self {
        let sats = LazyPerBlock::from_resolutions::<Ident>(
            &format!("{name}_sats"),
            version,
            cumulative_sats,
        );
        let btc = LazyPerBlock::from_lazy::<Convert, Sats>(name, version, &sats);
        let cents = LazyPerBlock::from_resolutions::<Ident>(
            &format!("{name}_cents"),
            version,
            cumulative_cents,
        );
        let usd =
            LazyPerBlock::from_lazy::<Convert, Cents>(&format!("{name}_usd"), version, &cents);
        Self {
            btc,
            sats,
            usd,
            cents,
        }
    }
}
