//! One fixed-size row per block of what `/api/v1/blocks*` and `/api/v1/mining/pool/*/blocks`
//! serve, so they read one file instead of 34 columns and the block
//! files.

mod compute;
mod row;

pub use row::{BlockV1Row, START_BYTES};

use bitview_plugin::{ImportContext, Plugin, PluginId, PluginStorage};
use bitview_plugin_indexer::Indexer;
use bitview_plugin_inputs::Vecs as InputsVecs;
use bitview_plugin_mining::Vecs as MiningVecs;
use bitview_plugin_outputs::Vecs as OutputsVecs;
use bitview_plugin_pools::Vecs as PoolsVecs;
use bitview_plugin_price::Vecs as PriceVecs;
use bitview_plugin_transactions::Vecs as TransactionsVecs;
use bitview_plugin_utxo_set::Vecs as UtxoSetVecs;
use bitview_traversable::{AnyExportableVec, IndexMap, ReadOnlyClone, Traversable, TreeNode};
use bitview_error::Result;
use bitview_primitives::{Height, Version};
use vecdb::{Database, ImportableVec, Ro, Rw, StorageMode, StoredVec, ZeroCopyVec};

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("blocks_v1"), Version::new(1));
pub const ID: PluginId = STORAGE.id();

pub trait HasBlocksV1<M: StorageMode = Rw> {
    fn blocks_v1(&self) -> &Vecs<M>;
}

#[derive(Plugin)]
#[plugin(storage = STORAGE)]
pub struct Vecs<M: StorageMode = Rw> {
    db: Database,
    pub rows: M::Stored<ZeroCopyVec<Height, BlockV1Row>>,
}

pub struct Dependencies<'a> {
    pub indexer: &'a Indexer,
    pub inputs: &'a InputsVecs,
    pub outputs: &'a OutputsVecs,
    pub mining: &'a MiningVecs,
    pub transactions: &'a TransactionsVecs,
    pub pools: &'a PoolsVecs,
    pub price: &'a PriceVecs,
    pub utxo_set: &'a UtxoSetVecs,
}

/// Rows a query serves, not series: nothing to list or export.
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
            rows: ZeroCopyVec::import(&db, "rows", STORAGE.schema_version())?,
            db,
        };
        STORAGE.finalize_database(&this.db)?;
        Ok(this)
    }
}
