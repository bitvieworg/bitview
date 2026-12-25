use bitview_plugin_mappings::HeightOfVec;
use bitview_primitives::{Index40, Lengths, TxInIndex, TxOutIndex};
use bitview_traversable::Traversable;
use vecdb::{Rw, Stamp, StorageMode};

use super::SpendingIndex;

/// The spend a stored row records, as `safe` publishes it: spends are staged before the update
/// that indexes their inputs publishes, so a read bounded below them sees the output unspent
/// (null), as does the sentinel of an output no input spends.
#[inline]
pub fn published_spend(stored: Index40<TxInIndex>, safe: Lengths) -> Option<TxInIndex> {
    let spend = stored.get();
    (spend < safe.txin_index).then_some(spend)
}

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    pub(super) unpublished: M::WriteOnly<Option<Stamp>>,
    /// The transaction input that spends the output; null while the output is unspent.
    #[traversable(lead = "Input that spent an output: its number, counting every input of the chain from 0, or nothing while the output is unspent.")]
    #[traversable(group = OneByOne)]
    pub spending_txin_index: SpendingIndex<M>,
    /// Height of the spending block, the one holding the input that spends the output; null while the
    /// output is unspent.
    #[traversable(lead = "Block an output was spent in: its height, or nothing while the output is unspent.")]
    #[traversable(group = OneByOne)]
    pub(super) spending_txin_height: HeightOfVec<TxOutIndex, TxInIndex>,
}

impl<M: StorageMode> Vecs<M> {
    pub fn spending_txin_height(&self) -> &HeightOfVec<TxOutIndex, TxInIndex> {
        &self.spending_txin_height
    }
}
