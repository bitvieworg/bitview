use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as Mappings;

#[derive(Clone, Copy)]
pub struct Dependencies<'a> {
    pub mappings: &'a Mappings,
    pub indexer: &'a Indexer,
}
