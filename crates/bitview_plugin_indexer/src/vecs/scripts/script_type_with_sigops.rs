use bitview_traversable::{Compact, Traversable};
use bitview_primitives::{leads, Height, SigOps, SigOps32, TxIndex};
use schemars::JsonSchema;
use vecdb::{BytesVec, Formattable, PcoVec, PcoVecValue, Rw, StorageMode, VecIndex};

#[derive(Traversable)]
pub struct ScriptTypeWithSigOpsVecs<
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
    /// BIP-141 signature-operation cost attributable to the indexed locking
    /// script using accurate multisig counting. Each `CHECKSIG` costs four;
    /// `CHECKMULTISIG` costs four times a preceding `OP_1` through `OP_16`, or
    /// 80 when no such key-count opcode precedes it.
    #[traversable(accumulation = Flow)]
    #[traversable(lead = "Signature checks of a script: what they count toward the limit each block has.")]
    pub legacy_sigop_cost: Compact<BytesVec<I, SigOps32>, SigOps, M>,
}
