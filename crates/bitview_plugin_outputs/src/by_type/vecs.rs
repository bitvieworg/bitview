use bitview_cohort::{ByType, SpendableType};
use bitview_primitives::{Count, PartsPerMillion32};
use bitview_traversable::Traversable;
use bitview_vecs::{
    CumulativeSource, IndexSources, LazyPerBlockCumulativeRolling, LazyPercentCumulativeRolling,
    ValuePerBlockCumulativeRolling, shapes::Windows,
};
use bitview_error::Result;
use bitview_primitives::{Height, Version};
use vecdb::{Database, ReadableCloneableVec, Rw, StorageMode};

/// A spendable type's counts merge into its value, which names the branch (`OutputType`): an
/// unspendable type has its counts alone, a `TypeSeries` as inputs' are.
#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(flatten)]
    pub(crate) values: SpendableType<OutputValue<M>>,
    #[traversable(flatten)]
    pub(crate) types: ByType<OutputTypeVecs>,
    #[traversable(hidden)]
    pub(crate) count_stored: ByType<CumulativeSource<Count, M>>,
    #[traversable(hidden)]
    pub(crate) tx_count_stored: ByType<CumulativeSource<Count, M>>,
}

/// What a spendable type's outputs were sent.
#[derive(Traversable)]
#[traversable(client = "OutputType")]
pub(crate) struct OutputValue<M: StorageMode = Rw> {
    /// All outputs of the type ever created, in bitcoin.
    #[traversable(lead = "Value of outputs of a type: how much bitcoin was paid into outputs of one type, change included.")]
    pub(crate) value: ValuePerBlockCumulativeRolling<M>,
}

impl OutputValue {
    pub(crate) fn import_all(
        db: &Database,
        version: Version,
        indexes: &IndexSources,
        window_starts: &Windows<&impl ReadableCloneableVec<Height, Height>>,
    ) -> Result<SpendableType<Self>> {
        SpendableType::try_from_fn(|kind| {
            let name = format!("{}_output_value", kind.key());
            Ok(Self {
                value: ValuePerBlockCumulativeRolling::import(
                    db,
                    &name,
                    version,
                    indexes,
                    window_starts,
                )?,
            })
        })
    }
}

#[derive(Clone, Traversable)]
#[traversable(client = "TypeSeries")]
pub struct OutputTypeVecs {
    /// Number of outputs of the type.
    #[traversable(lead = "Outputs of a type: how many outputs of one type were made. An output is what a transaction pays out, a separate coin of any size.")]
    pub(crate) count: LazyPerBlockCumulativeRolling<Count>,
    /// Outputs of the type divided by all outputs over the same cumulative or
    /// trailing window.
    #[traversable(lead = "Outputs of a type, share: the share of all outputs made that are of one type.")]
    pub(crate) share: LazyPercentCumulativeRolling<PartsPerMillion32>,
    /// Number of transactions with at least one output of the type.
    #[traversable(lead = "Transactions making a type: how many transactions made at least one output of one type.")]
    pub(crate) tx_count: LazyPerBlockCumulativeRolling<Count>,
    /// Transactions with at least one output of the type divided by all
    /// transactions over the same cumulative or trailing window.
    #[traversable(lead = "Transactions making a type, share: the share of all transactions that made at least one output of one type.")]
    pub(crate) tx_share: LazyPercentCumulativeRolling<PartsPerMillion32>,
}
