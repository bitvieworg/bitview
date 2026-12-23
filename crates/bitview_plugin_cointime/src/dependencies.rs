use bitview_traversable::State;
use bitview_plugin_age::Vecs as AgeVecs;
use bitview_plugin_holders::Vecs as HoldersVecs;
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_plugin_price::Vecs as PriceVecs;
use bitview_primitives::{Cents, PartsPerMillionSigned64};
use bitview_urpd::UrpdHistory;
use bitview_vecs::{CachedSeries, LazyPercentPerBlock, LazyRollingSumAmountFromHeight};

#[derive(Clone, Copy)]
pub struct Dependencies<'a> {
    pub urpd: &'a UrpdHistory,
    pub indexer: &'a Indexer,
    pub mappings: &'a MappingsVecs,
    pub price: &'a PriceVecs,
    pub inflation_rate: &'a LazyPercentPerBlock<PartsPerMillionSigned64, State>,
    /// The year's transfer volume, the cointime-adjusted velocity's numerator.
    pub volume_1y: &'a LazyRollingSumAmountFromHeight,
    /// Mining's running total of the claimed subsidy: thermo capitalization.
    pub subsidy_cents: &'a CachedSeries<Cents>,
    pub holders: &'a HoldersVecs,
    pub age: &'a AgeVecs,
}
