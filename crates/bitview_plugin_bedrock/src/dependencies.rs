use bitview_plugin_age::Vecs as AgeVecs;
use bitview_plugin_coinflow::Vecs as CoinflowVecs;
use bitview_plugin_cointime::Vecs as CointimeVecs;
use bitview_plugin_holders::Vecs as HoldersVecs;
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_plugin_price::Vecs as PriceVecs;
use bitview_primitives::Timestamp;
use bitview_urpd::UrpdHistory;
use statedb::Reader;

#[derive(Clone, Copy)]
pub struct Dependencies<'a> {
    pub urpd: &'a UrpdHistory,
    pub history: &'a Reader<'a>,
    /// Each block's monotonic time, as the walk of `history` holds it.
    pub timestamps: &'a [Timestamp],
    pub price: &'a PriceVecs,
    pub indexer: &'a Indexer,
    pub mappings: &'a MappingsVecs,
    pub holders: &'a HoldersVecs,
    pub age: &'a AgeVecs,
    pub cointime: &'a CointimeVecs,
    pub coinflow: &'a CoinflowVecs,
}

/// Inputs for Bedrock's shared URPD walk phase. `'a` lives through the walk; `'b` is borrowed
/// only while preparing the consumer so `cointime` and `coinflow` stay free for their own
/// consumers in the same walk.
#[derive(Clone, Copy)]
pub struct WalkDependencies<'a, 'b> {
    pub urpd: &'b UrpdHistory,
    pub price: &'a PriceVecs,
    pub indexer: &'b Indexer,
    pub mappings: &'b MappingsVecs,
    pub age: &'a AgeVecs,
    pub holders: &'b HoldersVecs,
    pub cointime: &'b CointimeVecs,
    pub coinflow: &'b CoinflowVecs,
}

impl<'a> Dependencies<'a> {
    pub(crate) fn walk(self) -> WalkDependencies<'a, 'a> {
        WalkDependencies {
            urpd: self.urpd,
            price: self.price,
            indexer: self.indexer,
            mappings: self.mappings,
            age: self.age,
            holders: self.holders,
            cointime: self.cointime,
            coinflow: self.coinflow,
        }
    }
}
