//! Pre-materialized extended block rows stored in one `LZ4Vec<Height, BlockV1Row>`,
//! so `/api/v1/blocks*` and `/api/v1/mining/pool/*/blocks` read one file instead of 34
//! separate columns plus `.blk` headers and coinbases.

mod compute;
mod row;

pub use row::BlockV1Row;
pub(crate) use row::MAX_INLINE_COINBASE;

use bitview_plugin::{ImportContext, Plugin, PluginId, PluginStorage};
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mining::Vecs as MiningVecs;
use bitview_plugin_pools::Vecs as PoolsVecs;
use bitview_plugin_price::Vecs as PriceVecs;
use bitview_plugin_transactions::Vecs as TransactionsVecs;
use bitview_primitives::Count;
use bitview_traversable::{AnyExportableVec, IndexMap, ReadOnlyClone, Traversable, TreeNode};
use bitview_vecs::CachedSeries;
use brk_error::Result;
use brk_types::{Height, Version};
use vecdb::{Database, ImportableVec, LZ4Vec, Ro, Rw, StorageMode, StoredVec};

pub const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("blocks_v1"), Version::new(1));
pub const ID: PluginId = STORAGE.id();

pub trait HasBlocksV1<M: StorageMode = Rw> {
    fn blocks_v1(&self) -> &Vecs<M>;
}

/// Pre-materialized extended block rows, hidden from the public series catalog.
#[derive(Plugin)]
#[plugin(storage = STORAGE)]
pub struct Vecs<M: StorageMode = Rw> {
    db: Database,
    pub rows: M::Stored<LZ4Vec<Height, BlockV1Row>>,
}

pub struct Dependencies<'a> {
    pub indexer: &'a Indexer,
    pub mining: &'a MiningVecs,
    pub transactions: &'a TransactionsVecs,
    pub pools: &'a PoolsVecs,
    pub price: &'a PriceVecs,
    pub utxo_count: &'a CachedSeries<Count, Ro>,
}

/// Internal serving storage: exposes no public or exportable series.
impl<M: StorageMode> Traversable for Vecs<M> {
    fn to_tree_node(&self) -> TreeNode {
        TreeNode::branch(IndexMap::new())
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        std::iter::empty()
    }
}

impl ReadOnlyClone for Vecs<Rw> {
    type ReadOnly = Vecs<Ro>;

    fn read_only_clone(&self) -> Self::ReadOnly {
        Vecs {
            db: self.db.clone(),
            rows: StoredVec::read_only_clone(&self.rows),
        }
    }
}

impl Vecs {
    pub fn import(context: ImportContext<'_>) -> Result<Self> {
        let db = STORAGE.open_database(context, 1_000_000)?;
        let this = Self {
            rows: LZ4Vec::import(&db, "rows", STORAGE.schema_version())?,
            db,
        };
        STORAGE.finalize_database(&this.db)?;
        Ok(this)
    }
}
