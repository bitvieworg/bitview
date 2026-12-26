#![doc = env!("CARGO_PKG_DESCRIPTION")]

mod also;
mod by_type;
mod compute;
mod counts;
mod dependencies;
mod has;
mod import;
mod spent;
mod value;

pub use by_type::{OutputTypeVecs, Vecs as TypesVecs};
pub use compute::Tail;
pub use dependencies::Dependencies;
pub use has::HasOutputs;
pub use spent::published_spend;
pub use statedb::Creations;

use bitview_plugin::{Plugin, PluginId, PluginStorage, SeriesAlias};
use bitview_primitives::{Count, Count32};
use bitview_traversable::Traversable;
use bitview_vecs::{
    CachedSeries, LazyPerBlockCumulativeRolling, LazyPerSecondWindows,
    PerBlockFullFromCumulative, ValuePerBlockCumulativeRolling,
};
use bitview_primitives::{Sats, Version};
use vecdb::{Database, Rw, StorageMode};

use counts::{Coinbase, Pubkeys};
use spent::Vecs as SpentVecs;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("outputs"), Version::new(9));
pub const ID: PluginId = STORAGE.id();

/// v0.13.0's name of the outputs other than `op_return` ones, some of which can't be spent: the same
/// series, renamed whole.
fn aliases(count: &impl Traversable) -> Vec<SeriesAlias> {
    SeriesAlias::branch(
        &count.to_tree_node(),
        (&["spendable_count"], "spendable_output_count"),
        (&[], by_type::NON_OP_RETURN_OUTPUT_COUNT),
    )
}

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Transactions, group = Outputs, aliases = aliases(&self.non_op_return_count), also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,

    creations: M::WriteOnly<Creations>,
    #[traversable(flatten)]
    pub spent: SpentVecs<M>,
    /// Number of transaction outputs, including coinbase outputs.
    #[traversable(lead = "Outputs: how many were created.", unit = "Transaction outputs, the miners' reward transactions included.")]
    pub count: PerBlockFullFromCumulative<Count32, M>,
    /// Transaction-output rate, including coinbase outputs.
    #[traversable(lead = "Outputs a second: how many coins are made each second.")]
    per_second: LazyPerSecondWindows,
    /// Number of transaction outputs excluding `op_return` outputs, which are
    /// provably unspendable. It still counts the other outputs that can never be
    /// spent: the genesis coinbase output, the two earlier coinbase outputs the
    /// BIP30 duplicate coinbases overwrote, a script opening with `OP_RETURN`
    /// that pushes don't fill (an unknown script), and any locking script over
    /// 10,000 bytes (none on chain).
    #[traversable(lead = "Outputs besides OP_RETURN: all but those that only write data and can never be spent.")]
    non_op_return_count: LazyPerBlockCumulativeRolling<Count>,
    /// The value sent to provably unspendable outputs (a script opening with
    /// `OP_RETURN`, or one over 10,000 bytes) in each block: the burned value's share of outputs.
    #[traversable(hidden)]
    unspendable_value: CachedSeries<Sats, M>,
    /// Transaction outputs by locking-script type, including coinbase outputs
    /// and coinbase transactions.
    #[traversable(lead = "Outputs by address type: the coins transactions make, by the kind of lock on them.")]
    types: TypesVecs<M>,
    /// Total bitcoin value assigned to `op_return` outputs, which are provably unspendable.
    #[traversable(lead = "Bitcoin burned by OP_RETURN: what was sent along with the data. No one can ever spend it.")]
    #[traversable(group = ChainData)]
    pub op_return_value: ValuePerBlockCumulativeRolling<M>,
    /// Outputs of coinbase transactions, in all and by type.
    coinbase: Coinbase<M>,
    #[traversable(lead = "Public keys in outputs: keys written straight on the chain when a coin is made, short or in full.")]
    pubkeys: Pubkeys<M>,
}

impl Vecs {
    /// Persists spent-output updates staged during `compute`, after the update has published.
    pub fn write_published_state(&mut self) -> bitview_error::Result<()> {
        self.spent.write_published_state()
    }
}
