use bitview_plugin_indexer::Indexer;
use bitview_plugin_mining::Vecs as MiningVecs;
use bitview_plugin_price::Vecs as PriceVecs;
use bitview_vecs::CachedSeries;
use bitview_primitives::Sats;

pub struct Dependencies<'a> {
    pub indexer: &'a Indexer,
    pub unspendable_value: &'a CachedSeries<Sats>,
    pub mining: &'a MiningVecs,
    pub price: &'a PriceVecs,
}
