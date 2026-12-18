use std::iter;

use bitview_primitives::Count;
use brk_types::TxIndex;
use vecdb::VecIndex;

/// How many inputs and outputs each transaction of a block has.
pub struct TxCounts<'a> {
    pub first: TxIndex,
    pub inputs: &'a [Count],
    pub outputs: &'a [Count],
}

impl<'a> TxCounts<'a> {
    /// Each input's transaction.
    pub fn input_txs(&self) -> impl Iterator<Item = TxIndex> + 'a {
        self.txs(self.inputs)
    }

    /// Each output's transaction.
    pub fn output_txs(&self) -> impl Iterator<Item = TxIndex> + 'a {
        self.txs(self.outputs)
    }

    fn txs(&self, counts: &'a [Count]) -> impl Iterator<Item = TxIndex> + 'a {
        (self.first.to_usize()..)
            .map(TxIndex::from)
            .zip(counts)
            .flat_map(|(tx_index, &count)| iter::repeat_n(tx_index, u64::from(count) as usize))
    }
}
