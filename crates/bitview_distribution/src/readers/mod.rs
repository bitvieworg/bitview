mod tx_in;
use std::{
    mem,
    ops::{ControlFlow, Range},
};

use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::{HeightMap, Vecs as MappingsVecs};
use bitview_primitives::{Count, TxInIndex, TxOutIndex, TypeIndex};
use brk_error::{Error, Result};
use brk_types::{Height, OutputType, Sats, TxIndex};
use rayon::join;
use vecdb::{AnyVec, ReadableVec, VecIndex};

use tx_in::TxInReaders;

/// Blocks read together, bounding source buffers while amortizing reads and unlocking
/// multi-core parallelism across blocks and columns.
const BATCH_BLOCKS: usize = 64;

fn index_range<I: VecIndex>(first: &[I], from: usize, to: usize, len: usize) -> Range<usize> {
    first[from].to_usize()..first.get(to).map_or(len, |i| i.to_usize())
}

/// One chunk's first transaction per block, read once for [`ColumnReaders::for_each_batch`].
struct TxBounds {
    start: usize,
    first_txs: Vec<TxIndex>,
    tx_len: usize,
}

impl TxBounds {
    fn new(indexer: &Indexer, blocks: Range<usize>) -> Self {
        let transactions = &indexer.vecs().transactions;
        let end = (blocks.end + 1).min(transactions.first_tx_index.len());
        Self {
            start: blocks.start,
            first_txs: transactions
                .first_tx_index
                .collect_range_at(blocks.start, end),
            tx_len: transactions.txid.len(),
        }
    }

    fn txs(&self, blocks: Range<usize>) -> Range<usize> {
        index_range(
            &self.first_txs,
            blocks.start - self.start,
            blocks.end - self.start,
            self.tx_len,
        )
    }
}

/// One chunk's first output and input per block, read once.
pub struct BlockBounds {
    blocks: Range<usize>,
    first_outputs: Vec<TxOutIndex>,
    first_inputs: Vec<TxInIndex>,
    output_len: usize,
    input_len: usize,
}

impl BlockBounds {
    pub fn new(indexer: &Indexer, blocks: Range<usize>) -> Self {
        let outputs = &indexer.vecs().outputs;
        let inputs = &indexer.vecs().inputs;
        let end = blocks.end + 1;
        Self {
            first_outputs: outputs
                .first_txout_index
                .collect_range_at(blocks.start, end.min(outputs.first_txout_index.len())),
            first_inputs: inputs
                .first_txin_index
                .collect_range_at(blocks.start, end.min(inputs.first_txin_index.len())),
            output_len: outputs.value.len(),
            input_len: inputs.txout_index.len(),
            blocks,
        }
    }

    fn batches<'a>(&'a self, tx_bounds: &'a TxBounds) -> impl Iterator<Item = Batch<'a>> {
        self.blocks.clone().step_by(BATCH_BLOCKS).map(move |from| {
            let blocks = from..(from + BATCH_BLOCKS).min(self.blocks.end);
            Batch {
                outputs: self.outputs(blocks.clone()),
                inputs: self.inputs(blocks.clone()),
                txs: tx_bounds.txs(blocks.clone()),
                bounds: self,
                tx_bounds,
                blocks,
            }
        })
    }

    pub fn outputs(&self, blocks: Range<usize>) -> Range<usize> {
        let start = self.blocks.start;
        index_range(
            &self.first_outputs,
            blocks.start - start,
            blocks.end - start,
            self.output_len,
        )
    }

    pub fn inputs(&self, blocks: Range<usize>) -> Range<usize> {
        let start = self.blocks.start;
        index_range(
            &self.first_inputs,
            blocks.start - start,
            blocks.end - start,
            self.input_len,
        )
    }
}

/// Up to [`BATCH_BLOCKS`] consecutive blocks and their output, input, and transaction ranges.
pub struct Batch<'a> {
    bounds: &'a BlockBounds,
    tx_bounds: &'a TxBounds,
    pub blocks: Range<usize>,
    outputs: Range<usize>,
    inputs: Range<usize>,
    txs: Range<usize>,
}

impl Batch<'_> {
    /// Block `height`'s outputs, as indexes into this batch's output columns.
    pub fn block_outputs(&self, height: usize) -> Range<usize> {
        let outputs = self.bounds.outputs(height..height + 1);
        outputs.start - self.outputs.start..outputs.end - self.outputs.start
    }

    /// An output's index in the chain, from its position in this batch's output columns.
    pub fn output_index(&self, position: usize) -> TxOutIndex {
        TxOutIndex::from(self.outputs.start + position)
    }

    /// Block `height`'s inputs after its coinbase, as indexes into this batch's
    /// input columns.
    pub fn block_spends(&self, height: usize) -> Range<usize> {
        let inputs = self.bounds.inputs(height..height + 1);
        inputs.start + 1 - self.inputs.start..inputs.end - self.inputs.start
    }

    /// Block `height`'s first transaction index and its slice range into this batch's
    /// transaction count columns.
    pub fn block_txs(&self, height: usize) -> (TxIndex, Range<usize>) {
        let txs = self.tx_bounds.txs(height..height + 1);
        (
            TxIndex::from(txs.start),
            txs.start - self.txs.start..txs.end - self.txs.start,
        )
    }
}

/// One batch's output, input, and transaction count columns for address tracking.
#[derive(Default)]
pub struct BatchColumns {
    pub output_values: Vec<Sats>,
    pub output_types: Vec<OutputType>,
    pub output_indexes: Vec<TypeIndex>,
    pub input_values: Vec<Sats>,
    pub input_heights: Vec<Height>,
    pub input_types: Vec<OutputType>,
    pub input_indexes: Vec<TypeIndex>,
    pub tx_in_counts: Vec<Count>,
    pub tx_out_counts: Vec<Count>,
}

/// Output, input, and transaction count column readers for address tracking.
pub struct ColumnReaders<'a> {
    indexer: &'a Indexer,
    mappings: &'a MappingsVecs,
    inputs: TxInReaders<'a>,
}

impl<'a> ColumnReaders<'a> {
    pub fn new(
        indexer: &'a Indexer,
        mappings: &'a MappingsVecs,
        output_heights: &'a HeightMap<TxOutIndex>,
    ) -> Self {
        Self {
            indexer,
            mappings,
            inputs: TxInReaders::new(output_heights),
        }
    }

    /// Runs `process` on the batches in order, until it breaks, reading the next batch's columns
    /// beside it (a `rayon::join`: the read is a job an idle worker steals, never a thread blocked
    /// on a channel), so reads stay off the processing path. A single batch (an ordinary 1-3
    /// block update) has nothing to overlap: it is read and processed in place.
    pub fn for_each_batch(
        &mut self,
        bounds: &BlockBounds,
        mut process: impl FnMut(&Batch<'_>, &BatchColumns) -> Result<ControlFlow<()>> + Send,
    ) -> Result<()> {
        let tx_bounds = TxBounds::new(self.indexer, bounds.blocks.clone());
        let mut batches = bounds.batches(&tx_bounds);
        let Some(mut batch) = batches.next() else {
            return Ok(());
        };
        let (mut columns, mut next_columns) = (BatchColumns::default(), BatchColumns::default());
        self.collect(&batch, &mut columns)?;
        for next in batches {
            let (processed, read) = join(
                || process(&batch, &columns),
                || self.collect(&next, &mut next_columns),
            );
            let flow = processed?;
            read?;
            if flow.is_break() {
                return Ok(());
            }
            batch = next;
            mem::swap(&mut columns, &mut next_columns);
        }
        process(&batch, &columns).map(drop)
    }

    /// Reads every output, input, and transaction count column for `batch` concurrently in one
    /// contiguous range call per column, then resolves spent-output creation heights in parallel
    /// chunks.
    fn collect(&mut self, batch: &Batch<'_>, columns: &mut BatchColumns) -> Result<()> {
        let BatchColumns {
            output_values,
            output_types,
            output_indexes,
            input_values,
            input_heights,
            input_types,
            input_indexes,
            tx_in_counts,
            tx_out_counts,
        } = columns;
        let (out_from, out_to) = (batch.outputs.start, batch.outputs.end);
        let (in_from, in_to) = (batch.inputs.start, batch.inputs.end);
        let (tx_from, tx_to) = (batch.txs.start, batch.txs.end);
        let vecs = self.indexer.vecs();
        let outputs = &vecs.outputs;
        let inputs = &vecs.inputs;
        let tx_index = &self.mappings.tx_index;
        let references_buf = &mut self.inputs.references_buf;

        rayon::in_place_scope(|scope| {
            scope.spawn(|_| outputs.value.collect_range_into_at(out_from, out_to, output_values));
            scope.spawn(|_| {
                outputs
                    .output_type
                    .collect_range_into_at(out_from, out_to, output_types);
            });
            scope.spawn(|_| {
                outputs
                    .type_index
                    .collect_range_into_at(out_from, out_to, output_indexes);
            });
            scope.spawn(|_| {
                inputs
                    .value
                    .collect_range_into_at(in_from, in_to, input_values);
            });
            scope.spawn(|_| {
                inputs
                    .output_type
                    .collect_range_into_at(in_from, in_to, input_types);
            });
            scope.spawn(|_| {
                inputs
                    .type_index
                    .collect_range_into_at(in_from, in_to, input_indexes);
            });
            scope.spawn(|_| {
                tx_in_counts.clear();
                tx_index
                    .input_count
                    .read_uncached_into_at(tx_from, tx_to, tx_in_counts);
            });
            scope.spawn(|_| {
                tx_out_counts.clear();
                tx_index
                    .output_count
                    .read_uncached_into_at(tx_from, tx_to, tx_out_counts);
            });
            inputs
                .txout_index
                .collect_range_into_at(in_from, in_to, references_buf);
        });

        let out_count = out_to - out_from;
        if output_values.len() != out_count
            || output_types.len() != out_count
            || output_indexes.len() != out_count
        {
            return Err(Error::NotFound(
                "incomplete distribution output columns".into(),
            ));
        }

        let in_count = in_to - in_from;
        if input_values.len() != in_count
            || input_types.len() != in_count
            || input_indexes.len() != in_count
        {
            return Err(Error::NotFound(
                "incomplete distribution input columns".into(),
            ));
        }

        let tx_count = tx_to - tx_from;
        if tx_in_counts.len() != tx_count || tx_out_counts.len() != tx_count {
            return Err(Error::NotFound(
                "incomplete distribution transaction count columns".into(),
            ));
        }

        self.inputs.resolve_heights(batch, input_heights)
    }
}
