use bitview_cohort::SpendableType;
use bitview_primitives::{Count, PartsPerMillion32};
use bitview_traversable::Traversable;
use bitview_vecs::{CumulativeSource, LazyPerBlockCumulativeRolling, LazyPercentCumulativeRolling};
use vecdb::{Rw, StorageMode};

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(flatten, also("p2tr_input_tx_share", "Also called Taproot adoption."))]
    pub(crate) types: SpendableType<InputTypeVecs>,
    #[traversable(hidden)]
    pub(crate) count_stored: SpendableType<CumulativeSource<Count, M>>,
    #[traversable(hidden)]
    pub(crate) tx_count_stored: SpendableType<CumulativeSource<Count, M>>,
}

/// Named in the clients for the shape it shares with an OP_RETURN output's: series of a type.
#[derive(Clone, Traversable)]
#[traversable(client = "TypeSeries")]
pub struct InputTypeVecs {
    /// Number of inputs spending outputs of the type.
    #[traversable(lead = "Coins of a type spent: how many separate coins of one type were spent.")]
    pub(crate) count: LazyPerBlockCumulativeRolling<Count>,
    /// Inputs spending outputs of the type divided by all non-coinbase inputs
    /// over the same cumulative or trailing window; undefined (null) when there are none.
    #[traversable(lead = "Coins of a type spent, share: the share of the separate coins spent that are of one type.")]
    pub(crate) share: LazyPercentCumulativeRolling<PartsPerMillion32>,
    /// Number of transactions with at least one input spending an output of
    /// the type.
    #[traversable(lead = "Transactions spending a type: how many transactions spent at least one coin of one type.")]
    pub(crate) tx_count: LazyPerBlockCumulativeRolling<Count>,
    /// Transactions with at least one input spending an output of the type
    /// divided by all non-coinbase transactions over the same cumulative or
    /// trailing window; undefined (null) when there are none.
    #[traversable(lead = "Transactions spending a type, share: the share of transactions that spent at least one coin of one type, coinbase transactions left out.")]
    pub(crate) tx_share: LazyPercentCumulativeRolling<PartsPerMillion32>,
}
