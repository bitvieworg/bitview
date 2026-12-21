use bitview_primitives::Count;
use bitview_primitives::TxIndex;

/// How many inputs and outputs each transaction of a block has.
pub struct TxCounts<'a> {
    pub first: TxIndex,
    pub inputs: &'a [Count],
    pub outputs: &'a [Count],
}
