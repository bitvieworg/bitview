#![doc = env!("CARGO_PKG_DESCRIPTION")]

mod also;
mod by_type;
mod compute;
mod counts;
mod dependencies;
mod has;
mod import;
mod spends;

pub use by_type::{InputTypeVecs, Vecs as TypesVecs};
pub use compute::Tail;
pub use dependencies::Dependencies;
pub use has::HasInputs;
pub use statedb::Spends;

use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_plugin_mappings::HeightOfVec;
use bitview_primitives::{Count16, TxInIndex, TxOutIndex};
use bitview_traversable::Traversable;
use bitview_vecs::{LazyPerSecondWindows, PerBlockFullFromCumulative};
use bitview_primitives::{Height, Version};
use vecdb::{Database, ReadableVec, Ro, Rw, StorageMode};

use counts::Counts;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("inputs"), Version::new(9));
pub const ID: PluginId = STORAGE.id();

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Transactions, group = Inputs, also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,

    /// Each block's spends grouped by the height of the output they spend, for compute
    /// consumers.
    spends: M::WriteOnly<Spends>,

    /// Number of transaction inputs, excluding coinbase inputs.
    #[traversable(lead = "Inputs: how many coins were spent.", unit = "Transaction inputs, without the miners' reward transactions.")]
    pub count: PerBlockFullFromCumulative<Count16, M>,
    /// Transaction-input rate, excluding coinbase inputs.
    #[traversable(lead = "Inputs a second: how many coins are spent each second.")]
    per_second: LazyPerSecondWindows,
    /// Transaction inputs by the locking-script type of the output they spend,
    /// excluding coinbase inputs and coinbase transactions.
    #[traversable(lead = "Inputs by address type: the coins transactions spend, by the kind of lock that was on them.")]
    types: TypesVecs<M>,
    #[traversable(flatten)]
    counts: Counts<M>,
    /// Height of the block holding the output the input spends: where its coin was born; null for
    /// a coinbase input.
    #[traversable(lead = "Block of the coin spent: the height of the block that made the coin each input spends.")]
    #[traversable(group = OneByOne)]
    spent_txout_height: HeightOfVec<TxInIndex, TxOutIndex>,
}

impl Vecs<Ro> {
    /// The oldest output each block spends, `TxOutIndex::COINBASE` (past every output) for one
    /// that spends none.
    pub fn oldest_spent(&self) -> &impl ReadableVec<Height, TxOutIndex> {
        &*self.counts.ages.oldest_output
    }
}
