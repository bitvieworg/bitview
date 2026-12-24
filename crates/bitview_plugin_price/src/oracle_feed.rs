use std::ops::Range;

use bitview_plugin_indexer::Indexer;
use bitview_primitives::{Float64, Height, Lengths, TxOutIndex};
use bitview_error::{Error, Result};
use bitview_oracle::{HistogramRaw, Oracle, PaymentFilter, REPLAY, START_HEIGHT, Tally};
use bitview_primitives::{OutputType, Sats};
use rayon::prelude::*;
use vecdb::{AnyVec, ReadableVec, StorageMode, VecIndex};

/// Heights per batch: large range reads (memory-mapped small reads stall on page faults),
/// small enough that a parallel window of `current_num_threads()` batches stays bounded in RAM
/// while keeping NVMe reads deep enough to saturate the SSD.
const BATCH_HEIGHTS: usize = 250;

/// The oracle as it stood after block `end - 1`, from the answers stored in `bins` and the blocks
/// it still weighs, never below its first. `cap` keeps the replay inside a publication.
pub fn warm_oracle<IM: StorageMode>(
    indexer: &Indexer<IM>,
    bins: &impl ReadableVec<Height, Float64>,
    end: usize,
    cap: Option<&Lengths>,
) -> Result<Oracle> {
    // (The answer before the first block replayed, then one a block.)
    let start = end.saturating_sub(REPLAY).max(START_HEIGHT.min(end));
    let bins = bins.collect_range_at(start - 1, end);
    if bins.len() != end + 1 - start {
        return Err(Error::Internal("Oracle answers missing before the blocks it replays"));
    }
    let mut oracle = Oracle::new(bins[0].into());
    read_blocks(indexer, start..end, cap, &Histograms, |height, payments| {
        oracle.replay(&payments, bins[height + 1 - start].into());
    })?;
    Ok(oracle)
}

/// Feeds a range of blocks to an oracle, `each` its height and answer.
pub fn feed_blocks<IM: StorageMode>(
    oracle: &mut Oracle,
    indexer: &Indexer<IM>,
    range: Range<usize>,
    mut each: impl FnMut(usize, f64),
) -> Result<()> {
    read_blocks(indexer, range, None, &Histograms, |height, payments| {
        each(height, oracle.process(&payments));
    })
}

/// The block at `height`'s outputs, each under the first rule of the oracle's filter that skips it,
/// or a payment.
pub fn block_tally<IM: StorageMode>(
    indexer: &Indexer<IM>,
    height: usize,
    cap: Option<&Lengths>,
) -> Result<Tally> {
    let mut tally = Tally::default();
    read_blocks(indexer, height..height + 1, cap, &Tallies, |_, t| tally = t)?;
    Ok(tally)
}

/// Each block's payments as the oracle filters them, at their exact amounts, in block order.
pub fn block_payments<IM: StorageMode>(
    indexer: &Indexer<IM>,
    range: Range<usize>,
    cap: Option<&Lengths>,
    each: impl FnMut(usize, Vec<Sats>),
) -> Result<()> {
    read_blocks(indexer, range, cap, &Payments, each)
}

/// What each block's outputs are read into, block by block in parallel: its coinbase's count, and
/// its other transactions' outputs.
trait ReadBlock: Sync {
    type Out: Send;

    fn read<Outputs>(
        &self,
        filter: PaymentFilter,
        coinbase: usize,
        txs: impl Iterator<Item = Outputs>,
    ) -> Self::Out
    where
        Outputs: ExactSizeIterator<Item = (Sats, OutputType)> + Clone;
}

/// The oracle's histogram of the block's payments.
struct Histograms;

impl ReadBlock for Histograms {
    type Out = HistogramRaw;

    fn read<Outputs>(
        &self,
        filter: PaymentFilter,
        _: usize,
        txs: impl Iterator<Item = Outputs>,
    ) -> HistogramRaw
    where
        Outputs: ExactSizeIterator<Item = (Sats, OutputType)> + Clone,
    {
        filter.histogram(txs)
    }
}

/// The block's payments, at their exact amounts.
struct Payments;

impl ReadBlock for Payments {
    type Out = Vec<Sats>;

    fn read<Outputs>(
        &self,
        filter: PaymentFilter,
        _: usize,
        txs: impl Iterator<Item = Outputs>,
    ) -> Vec<Sats>
    where
        Outputs: ExactSizeIterator<Item = (Sats, OutputType)> + Clone,
    {
        let mut payments = Vec::new();
        for outputs in txs {
            filter.for_each_payment(outputs, |sats| payments.push(sats));
        }
        payments
    }
}

/// Each output of the block, coinbase included, under the first rule that skips it, or a payment.
struct Tallies;

impl ReadBlock for Tallies {
    type Out = Tally;

    fn read<Outputs>(
        &self,
        filter: PaymentFilter,
        coinbase: usize,
        txs: impl Iterator<Item = Outputs>,
    ) -> Tally
    where
        Outputs: ExactSizeIterator<Item = (Sats, OutputType)> + Clone,
    {
        filter.tally(coinbase, txs)
    }
}

/// Read a range of blocks' outputs in batches (large range reads), each block read by `reader` in
/// parallel, then handed to `each` in block order.
fn read_blocks<IM: StorageMode, R: ReadBlock>(
    indexer: &Indexer<IM>,
    range: Range<usize>,
    cap: Option<&Lengths>,
    reader: &R,
    mut each: impl FnMut(usize, R::Out),
) -> Result<()> {
    let vecs = indexer.vecs();
    let (total_txs, total_outputs, height_len) = match cap {
        Some(c) => (
            c.tx_index.to_usize(),
            c.txout_index.to_usize(),
            c.height.to_usize(),
        ),
        None => (
            vecs.transactions.txid.len(),
            vecs.outputs.value.len(),
            vecs.transactions.first_tx_index.len(),
        ),
    };

    if range.start > range.end || range.end > height_len {
        return Err(Error::Internal("Invalid oracle block range"));
    }
    if range.is_empty() {
        return Ok(());
    }
    // One extra boundary for the last block's end.
    let collect_end = (range.end + 1).min(height_len);
    let first_tx_indexes = vecs
        .transactions
        .first_tx_index
        .collect_range_at(range.start, collect_end);
    let out_firsts = vecs
        .outputs
        .first_txout_index
        .collect_range_at(range.start, collect_end);
    let tx_at = |idx: usize| {
        first_tx_indexes
            .get(idx)
            .map_or(total_txs, |i| i.to_usize())
    };
    let out_at = |idx: usize| out_firsts.get(idx).map_or(total_outputs, |i| i.to_usize());

    let first_txout_index = &vecs.transactions.first_txout_index;
    let output_values = &vecs.outputs.value;
    let output_types_vec = &vecs.outputs.output_type;

    let read_batch = |batch: Range<usize>| {
        let (tx_base, tx_end) = (tx_at(batch.start), tx_at(batch.end));
        let (out_base, out_end) = (out_at(batch.start), out_at(batch.end));
        let first_outputs: Vec<TxOutIndex> =
            first_txout_index.collect_range_at(tx_base, tx_end);
        let values: Vec<Sats> = output_values.collect_range_at(out_base, out_end);
        let output_types: Vec<OutputType> = output_types_vec.collect_range_at(out_base, out_end);
        debug_assert!(
            first_outputs.len() == tx_end - tx_base
                && values.len() == out_end - out_base
                && output_types.len() == values.len(),
            "complete oracle output data"
        );
        let first_output = |tx: usize| first_outputs[tx - tx_base].to_usize();

        batch
            .into_par_iter()
            .map(|idx| {
                // Skip each block's coinbase: the oracle models payments, not issuance.
                let txs = tx_at(idx) + 1..tx_at(idx + 1);
                let block_out_end = out_at(idx + 1);
                debug_assert!(
                    txs.clone().all(|tx| first_output(tx) >= out_at(idx)
                        && first_output(tx) <= block_out_end
                        && (tx == txs.start || first_output(tx - 1) <= first_output(tx))),
                    "ordered transaction output boundaries inside their block"
                );
                let tx_outputs = txs.clone().map(|tx| {
                    let lo = first_output(tx) - out_base;
                    let hi = if tx + 1 < txs.end {
                        first_output(tx + 1)
                    } else {
                        block_out_end
                    } - out_base;
                    values[lo..hi]
                        .iter()
                        .copied()
                        .zip(output_types[lo..hi].iter().copied())
                });
                // (The coinbase's outputs run up to the next transaction's, or the block's end.)
                let coinbase = txs.clone().next().map_or(block_out_end, first_output) - out_at(idx);
                reader.read(
                    PaymentFilter::for_height(range.start + idx),
                    coinbase,
                    tx_outputs,
                )
            })
            .collect::<Vec<_>>()
    };

    // Read and fold a window of batches in parallel so cold storage reads run at full queue depth
    // instead of stalling one column at a time, then hand blocks over in ascending height order.
    let batches: Vec<Range<usize>> = (0..range.len())
        .step_by(BATCH_HEIGHTS)
        .map(|start| start..(start + BATCH_HEIGHTS).min(range.len()))
        .collect();
    for window in batches.chunks(rayon::current_num_threads()) {
        let results: Vec<Vec<R::Out>> = window
            .par_iter()
            .map(|batch| read_batch(batch.clone()))
            .collect();
        for (batch, blocks) in window.iter().zip(results) {
            for (offset, block) in blocks.into_iter().enumerate() {
                each(range.start + batch.start + offset, block);
            }
        }
    }
    Ok(())
}
