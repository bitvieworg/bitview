use bitview_plugin::PluginSet;
use bitview_plugin_indexer::{HasIndexer, Indexer};
use bitview_traversable::Traversable;
use vecdb::Ro;

/// The plugins `full-api`'s endpoints read beyond the indexer: their typed references on
/// [`QueryPlugins`] and their requirement on [`QueryPluginSet`]. Without the feature, a
/// composition needs none of them.
macro_rules! query_plugins {
    ($($field:ident: $plugin:ident::$has:ident,)+) => {
        #[cfg(feature = "full-api")]
        pub trait FullApiPlugins: $($plugin::$has<Ro> +)+ {}

        #[cfg(feature = "full-api")]
        impl<T> FullApiPlugins for T where T: $($plugin::$has<Ro> +)+ {}

        #[cfg(not(feature = "full-api"))]
        pub trait FullApiPlugins {}

        #[cfg(not(feature = "full-api"))]
        impl<T> FullApiPlugins for T {}

        /// Direct typed references, so hot paths perform no dynamic lookup.
        pub(crate) struct QueryPlugins<'a> {
            pub(crate) indexer: &'a Indexer<Ro>,
            /// The mappings plugin, if the composition has it (`full-api` requires it): the series
            /// API places calendar rows and dates by it, and does without it where it is absent
            /// (see `Query::height_for_timestamp`).
            pub(crate) series_mappings: Option<&'a bitview_plugin_mappings::Vecs<Ro>>,
            $(
                #[cfg(feature = "full-api")]
                pub(crate) $field: &'a $plugin::Vecs<Ro>,
            )+
        }

        impl<'a> QueryPlugins<'a> {
            pub(crate) fn new<P>(plugins: &'a P) -> Self
            where
                P: QueryPluginSet,
            {
                #[cfg(not(feature = "full-api"))]
                let series_mappings = plugins.plugin();
                let plugins = plugins.query_capabilities();
                #[cfg(feature = "full-api")]
                let series_mappings =
                    Some(bitview_plugin_mappings::HasMappings::<Ro>::mappings(plugins));
                Self {
                    indexer: plugins.indexer(),
                    series_mappings,
                    $(
                        #[cfg(feature = "full-api")]
                        $field: $plugin::$has::<Ro>::$field(plugins),
                    )+
                }
            }
        }

        /// Composition contract for the plugins the enabled API features read.
        ///
        /// A composition whose query capabilities live on a nested plugin set can
        /// return that set from [`query_capabilities`](Self::query_capabilities).
        pub trait QueryPluginSet: PluginSet + Traversable {
            type Capabilities: HasIndexer<Ro> + FullApiPlugins + ?Sized;

            fn query_capabilities(&self) -> &Self::Capabilities;
        }

        impl<T> QueryPluginSet for T
        where
            T: PluginSet + Traversable + HasIndexer<Ro> + FullApiPlugins,
        {
            type Capabilities = Self;

            fn query_capabilities(&self) -> &Self::Capabilities {
                self
            }
        }
    };
}

query_plugins! {
    mappings: bitview_plugin_mappings::HasMappings,
    addresses: bitview_plugin_addresses::HasAddresses,
    age: bitview_plugin_age::HasAge,
    blocks: bitview_plugin_blocks::HasBlocks,
    blocks_v1: bitview_plugin_blocks_v1::HasBlocksV1,
    coinflow: bitview_plugin_coinflow::HasCoinflow,
    cointime: bitview_plugin_cointime::HasCointime,
    holders: bitview_plugin_holders::HasHolders,
    inputs: bitview_plugin_inputs::HasInputs,
    mining: bitview_plugin_mining::HasMining,
    outputs: bitview_plugin_outputs::HasOutputs,
    patoshi: bitview_plugin_patoshi::HasPatoshi,
    pools: bitview_plugin_pools::HasPools,
    price: bitview_plugin_price::HasPrice,
    silent_payments: bitview_plugin_silent_payments::HasSilentPayments,
    transactions: bitview_plugin_transactions::HasTransactions,
    utxo_set: bitview_plugin_utxo_set::HasUtxoSet,
}
