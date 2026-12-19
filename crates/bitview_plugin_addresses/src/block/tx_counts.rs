use bitview_primitives::Count;
use brk_types::TxIndex;

/// How many inputs and outputs each transaction of a block has.
pub struct TxCounts<'a> {
    pub first: TxIndex,
    pub inputs: &'a [Count],
    pub outputs: &'a [Count],
}
