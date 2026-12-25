use std::ops::Range;

use bitview_distribution::readers::{Batch, BatchColumns};
use bitview_primitives::{Count, TxIndex};

/// A block's transactions in order: each one's index, and where its inputs and its outputs are in
/// the batch's columns. The coinbase spends nothing.
pub(crate) fn block_txs(
    height: usize,
    batch: &Batch<'_>,
    columns: &BatchColumns,
) -> impl Iterator<Item = (TxIndex, Range<usize>, Range<usize>)> {
    let len = |count: Count| u64::from(count) as usize;
    let (first, txs) = batch.block_txs(height);
    let mut input = batch.block_spends(height).start;
    let mut output = batch.block_outputs(height).start;
    let counts = columns.tx_in_counts[txs.clone()].iter().zip(&columns.tx_out_counts[txs]);
    (u32::from(first)..).zip(counts).map(move |(tx, (&inputs, &outputs))| {
        let inputs = if tx == u32::from(first) { 0 } else { len(inputs) };
        let inputs = input..input + inputs;
        let outputs = output..output + len(outputs);
        (input, output) = (inputs.end, outputs.end);
        (TxIndex::new(tx), inputs, outputs)
    })
}
