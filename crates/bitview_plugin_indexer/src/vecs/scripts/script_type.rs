use bitview_traversable::Traversable;
use bitview_primitives::{leads, Height, TxIndex};
use schemars::JsonSchema;
use vecdb::{Formattable, PcoVec, PcoVecValue, Rw, StorageMode, VecIndex};

#[derive(Traversable)]
pub struct ScriptTypeVecs<
    I: VecIndex + PcoVecValue + Formattable + JsonSchema,
    M: StorageMode = Rw,
> {
    /// Zero-based type-specific output index at which the indexed block begins,
    /// equal to the number of outputs of this script type in preceding blocks.
    #[traversable(lead = leads::FIRST_OUTPUT_OF_A_KIND)]
    pub first_index: M::Stored<PcoVec<Height, I>>,
    /// The transaction containing the output.
    #[traversable(rename = "tx_index")]
    #[traversable(lead = leads::TRANSACTION_OF_AN_OUTPUT)]
    pub to_tx_index: M::Stored<PcoVec<I, TxIndex>>,
}
