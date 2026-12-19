mod block;
mod kinds;
mod values;

use std::{
    mem,
    ops::Range,
    time::{Duration, Instant},
};

use bitview_compute::write_locked;
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{Boolean, Count, ExpectedCount, TxInIndex, TxOutIndex, TypeIndex};
use bitview_traversable::Traversable;
use bitview_vecs::CachedSeries;
use brk_error::{OptionData, Result};
use brk_exit::Exit;
use brk_types::{FeeRate, Height, OutputType, Sats, SigOps, VSize};
use rayon::prelude::*;
use tracing::info;
use vecdb::{
    AnyStoredVec, AnyVec, BytesVecReader, ComputeVec, Cursor, OverflowVecReader, PcoVec,
    ReadableVec, VecIndex, WritableVec,
};

use super::Vecs;
use crate::{
    distribution::{Stats, TxDistribution},
    fees::ranges::BlockRanges,
    patterns::Candidate,
    resume::prepare_blocks,
};
use block::{Block, Components, is};
use kinds::{
    BATCH_PAYOUT, COINJOIN, CONSOLIDATION, CPFP_CHILD, CPFP_PARENT, Columns, INSCRIPTION,
    NONSTANDARD, ONE_INPUT, ONE_OUTPUT, READ, SEGWIT, Tally, VERSIONS,
};
pub(crate) use kinds::{Tallied, Valued};

/// Heights one parallel task reads and computes independently.
const TASK_HEIGHTS: usize = 64;
/// Heights per wave of parallel tasks, bounding the eight per-transaction vectors buffered before
/// each flush (~3M transactions per wave at the tip).
const WAVE_HEIGHTS: usize = 1_024;

/// Lazy reader for the ~0.1% of transactions that are CoinJoin candidates; untouched when a task
/// has none.
struct CoinjoinReader<'a> {
    candidate: Candidate,
    input_value: Cursor<'a, TxInIndex, Sats, PcoVec<TxInIndex, Sats>>,
    input_type: Cursor<'a, TxInIndex, OutputType, PcoVec<TxInIndex, OutputType>>,
    input_type_index: Cursor<'a, TxInIndex, TypeIndex, PcoVec<TxInIndex, TypeIndex>>,
    output_value: OverflowVecReader<TxOutIndex, Sats>,
    output_type: BytesVecReader<TxOutIndex, OutputType>,
    output_type_index: Cursor<'a, TxOutIndex, TypeIndex, PcoVec<TxOutIndex, TypeIndex>>,
}

impl<'a> CoinjoinReader<'a> {
    fn new(indexer: &'a Indexer) -> Self {
        let vecs = indexer.vecs();
        Self {
            candidate: Candidate::default(),
            input_value: vecs.inputs.value.cursor(),
            input_type: vecs.inputs.output_type.cursor(),
            input_type_index: vecs.inputs.type_index.cursor(),
            output_value: vecs.outputs.value.reader(),
            output_type: vecs.outputs.output_type.reader(),
            output_type_index: vecs.outputs.type_index.cursor(),
        }
    }

    fn is_coinjoin(&mut self, mut tx_inputs: Range<usize>, mut tx_outputs: Range<usize>) -> bool {
        self.candidate
            .clear((tx_inputs.len() + tx_outputs.len()) / 2);
        tx_inputs.all(|index| {
            self.candidate.add(
                self.input_value.get(index).unwrap(),
                self.input_type.get(index).unwrap(),
                self.input_type_index.get(index).unwrap(),
            )
        }) && tx_outputs.all(|index| {
            self.candidate.add(
                self.output_value.get_at(index),
                self.output_type.get_at(index),
                self.output_type_index
                    .get(index)
                    .expect("aligned type index"),
            )
        })
    }
}

#[inline]
fn bit_set(words: &[u64], index: usize) -> bool {
    (words[index / 64] >> (index % 64)) & 1 != 0
}

/// The chance that `inputs` and `outputs` in random order are sorted: one over each's factorial,
/// the outputs taken as distinct. Past 20 of either it is below 1 in 21!, and counted as none:
/// under 10^-10 transactions over all of mainnet's. Each transaction looks it up rather than
/// dividing.
#[inline]
fn bip69_chance(inputs: usize, outputs: usize) -> f64 {
    const CHANCES: [[f64; 21]; 21] = {
        let mut factorials = [1.0; 21];
        let mut n = 1;
        while n < 21 {
            factorials[n] = factorials[n - 1] * n as f64;
            n += 1;
        }
        let mut table = [[0.0; 21]; 21];
        let mut i = 0;
        while i < 21 {
            let mut o = 0;
            while o < 21 {
                table[i][o] = 1.0 / (factorials[i] * factorials[o]);
                o += 1;
            }
            i += 1;
        }
        table
    };
    CHANCES
        .get(inputs)
        .and_then(|row| row.get(outputs))
        .copied()
        .unwrap_or(0.0)
}

/// One block's computed outputs, stripped of transient input/output/txout scratch before
/// returning from a parallel task.
struct ComputedBlock {
    fees: Vec<Sats>,
    effective_fee_rates: Vec<FeeRate>,
    masks: Vec<u64>,
    values: Vec<Sats>,
    inscription_fees: Sats,
    bip69_expected: f64,
    tally: Tally,
    ranges: BlockRanges,
    vsize_total: VSize,
    fee_stats: Stats<Sats>,
    rate_stats: Stats<FeeRate>,
    vsize_stats: Stats<VSize>,
    coinbase_value: Sats,
    total_fee: Sats,
    transfer_volume: Sats,
}

/// Reads and computes `heights` independently on one worker thread, keeping one reused `Block` and
/// `Components` scratch across the task and dropping transient buffers before returning.
fn compute_task(
    indexer: &Indexer,
    tx_counts_vec: &impl ReadableVec<Height, Count>,
    columns: Columns<'_>,
    heights: Range<usize>,
    max_height: usize,
) -> Result<Vec<ComputedBlock>> {
    let vecs = indexer.vecs();
    let (txs, inputs, outputs, op_returns) = (
        &vecs.transactions,
        &vecs.inputs,
        &vecs.outputs,
        &vecs.op_return,
    );
    let task_start = heights.start;
    let task_end = heights.end;
    let task_len = heights.len();
    let tx_counts: Vec<usize> = tx_counts_vec
        .collect_range_at(task_start, task_end)
        .into_iter()
        .map(|n| u64::from(n) as usize)
        .collect();
    let task_first_tx = txs.first_tx_index.collect_one_at(task_start).data()?.to_usize();
    let task_end_tx = task_first_tx + tx_counts.iter().sum::<usize>();

    let input_len = inputs.txout_index.len();
    let output_len = outputs.value.len();
    let in_bounds = inputs
        .first_txin_index
        .collect_range_at(task_start, (task_end + 1).min(max_height));
    let task_in_start = in_bounds[0].to_usize();
    let task_in_end = in_bounds
        .get(task_len)
        .map_or(input_len, |index| index.to_usize());
    let out_bounds = outputs
        .first_txout_index
        .collect_range_at(task_start, (task_end + 1).min(max_height));
    let task_out_start = out_bounds[0].to_usize();
    let task_out_end = out_bounds
        .get(task_len)
        .map_or(output_len, |index| index.to_usize());
    let op_ret_start = op_returns.first_index.collect_one_at(task_start).data()?.to_usize();
    let op_ret_end = if task_end < max_height {
        op_returns.first_index.collect_one_at(task_end).data()?.to_usize()
    } else {
        op_returns.to_tx_index.len()
    };

    let mut bits: [Vec<u64>; READ] = Default::default();
    columns
        .reader(heights, task_first_tx..task_end_tx)
        .read(&tx_counts, &mut bits);

    let mut weights = txs.weight.range_cursor_at(task_first_tx, task_end_tx);
    let mut sigops = txs.total_sigop_cost.range_cursor_at(task_first_tx, task_end_tx);
    let mut sizes = txs.total_size.range_cursor_at(task_first_tx, task_end_tx);
    let mut tx_versions = txs.tx_version.range_cursor_at(task_first_tx, task_end_tx);
    let mut txin_starts = txs.first_txin_index.range_cursor_at(task_first_tx, task_end_tx);
    let mut txout_starts = txs.first_txout_index.range_cursor_at(task_first_tx, task_end_tx);
    // Ascending, so walked alongside the transactions.
    let mut op_return_txs = op_returns.to_tx_index.range_cursor_at(op_ret_start, op_ret_end);
    let mut next_op_return_tx = op_return_txs.next();
    let mut spent_txouts = inputs.txout_index.range_cursor_at(task_in_start, task_in_end);
    let mut input_value = inputs.value.range_cursor_at(task_in_start, task_in_end);
    let mut output_value = outputs.value.bounded_cursor_at(task_out_start, task_out_end);

    let mut block = Block::default();
    let mut components = Components::default();
    let mut coinjoin_reader = None;
    let mut scratch_sizes = Vec::new();
    let mut scratch_sigops = Vec::new();
    let mut computed = Vec::with_capacity(task_len);
    let mut first_tx = task_first_tx;

    for (offset, &n) in tx_counts.iter().enumerate() {
        block.reset(first_tx);
        block.height = task_start + offset;
        block.task_offset = first_tx - task_first_tx;

        // SegWit serialization weighs its witness bytes once, not four times.
        block.vsizes.reserve(n);
        block.weights.reserve(n);
        block.masks.reserve(n);
        sizes.collect_into(n, &mut scratch_sizes);
        sigops.collect_into(n, &mut scratch_sigops);
        let mut size = scratch_sizes.iter();
        let mut sigop = scratch_sigops.iter();
        weights.for_each(n, |weight| {
            block.vsizes.push(weight.into());
            block
                .weights
                .push(SigOps::from(*sigop.next().unwrap()).adjust_weight(weight.into()));
            let size = u64::from(u32::from(*size.next().unwrap()));
            block
                .masks
                .push(u64::from(u64::from(weight) != 4 * size) << SEGWIT);
        });
        let mut mask = block.masks.iter_mut();
        tx_versions.for_each(n, |version| {
            // 1, 2, 3, then any other (the indexer's 255).
            let kind = (*version as usize).wrapping_sub(1).min(3);
            *mask.next().unwrap() |= 1 << (VERSIONS + kind);
        });
        txin_starts.collect_into(n, &mut block.txin_starts);
        block.input_begin = block.txin_starts[0].to_usize();
        let input_end = in_bounds
            .get(offset + 1)
            .map_or(input_len, |index| index.to_usize());
        let output_end = out_bounds
            .get(offset + 1)
            .map_or(output_len, |index| index.to_usize());
        block.output_end = output_end;
        txout_starts.collect_into(n, &mut block.output_starts);
        for (tx, mask) in block.masks.iter_mut().enumerate() {
            let first_input = block.txin_starts[tx].to_usize();
            let next_input = block
                .txin_starts
                .get(tx + 1)
                .map_or(input_end, |i| i.to_usize());
            let tx_inputs = next_input - first_input;
            let first_output = block.output_starts[tx].to_usize();
            let next_output = block
                .output_starts
                .get(tx + 1)
                .map_or(output_end, |i| i.to_usize());
            let tx_outputs = next_output - first_output;
            block.bip69_expected += bip69_chance(tx_inputs, tx_outputs);
            block.tally.one_input_one_output += u64::from(tx_inputs == 1 && tx_outputs == 1);
            block.tally.one_input_two_output += u64::from(tx_inputs == 1 && tx_outputs == 2);
            let mut paying = tx_outputs;
            while next_op_return_tx.is_some_and(|op_tx| op_tx.to_usize() == first_tx + tx) {
                paying -= 1;
                next_op_return_tx = op_return_txs.next();
            }
            // All but one, its likely change, when there are several.
            block.payments.push((paying - usize::from(paying > 1)) as u32);
            let has_op_return = paying < tx_outputs;
            let consolidation = tx_inputs >= tx_outputs * 5;
            let batch_payout = tx != 0 && tx_outputs >= tx_inputs * 5;
            let coinjoin = tx_inputs >= 5
                && tx_outputs >= 5
                && tx_inputs < tx_outputs * 5
                && tx_outputs < tx_inputs * 5
                && !has_op_return
                && !bit_set(&bits[INSCRIPTION], block.task_offset + tx)
                && coinjoin_reader
                    .get_or_insert_with(|| CoinjoinReader::new(indexer))
                    .is_coinjoin(first_input..next_input, first_output..next_output);
            *mask |= (u64::from(tx_inputs == 1) << ONE_INPUT)
                | (u64::from(tx_outputs == 1) << ONE_OUTPUT)
                | (u64::from(coinjoin) << COINJOIN)
                | (u64::from(consolidation) << CONSOLIDATION)
                | (u64::from(batch_payout) << BATCH_PAYOUT);
        }
        input_value.for_each(
            input_end - block.input_begin,
            values::sum(&block.txin_starts, input_end, &mut block.input_values),
        );
        let output_begin = block.output_starts[0].to_usize();
        output_value.for_each(
            output_end - output_begin,
            values::sum(&block.output_starts, output_end, &mut block.output_values),
        );
        spent_txouts.collect_into(input_end - block.input_begin, &mut block.spent_txouts);

        block.compute(&mut components, &bits, indexer)?;
        let vsize_total = block.vsizes.iter().copied().sum();
        computed.push(ComputedBlock {
            fees: mem::take(&mut block.fees),
            effective_fee_rates: mem::take(&mut block.effective_fee_rates),
            masks: mem::take(&mut block.masks),
            values: mem::take(&mut block.values),
            inscription_fees: block.inscription_fees,
            bip69_expected: block.bip69_expected,
            tally: mem::take(&mut block.tally),
            ranges: mem::take(&mut block.ranges),
            vsize_total,
            fee_stats: block.fee_stats,
            rate_stats: block.rate_stats,
            vsize_stats: block.vsize_stats,
            coinbase_value: block.output_values[0],
            total_fee: block.total_fee,
            transfer_volume: block.transfer_volume,
        });
        first_tx += n;
    }

    Ok(computed)
}

impl Vecs {
    /// The fee pass: the one walk of every transaction with its inputs' values, so all that needs
    /// them is computed in it: the per-block fee, effective fee rate and `vsize` distributions,
    /// every kind's value (`valued`, and its CPFP roles'), the counts it tallies (payments,
    /// transaction shapes, ephemeral dust), BIP-69's chance matches, nonstandard transactions,
    /// structural patterns (CoinJoin, consolidation, batch payout) and inscriptions' fees; then
    /// the cumulative fee total.
    pub(crate) fn compute(
        &mut self,
        indexer: &Indexer,
        mappings: &MappingsVecs,
        vsize: &mut TxDistribution<VSize>,
        transfer_volume: &mut CachedSeries<Sats>,
        valued: &mut Valued<'_>,
        exit: &Exit,
    ) -> Result<()> {
        self.compute_fees(indexer, mappings, vsize, transfer_volume, valued, exit)?;
        self.total_cumulative.compute_cumulative(
            indexer.compute_start().height,
            &self.total,
            exit,
        )?;
        Ok(())
    }

    /// The fee pass's outputs, one restart group: per transaction, then per block.
    fn outputs_mut<'a>(
        &'a mut self,
        vsize: &'a mut TxDistribution<VSize>,
        transfer_volume: &'a mut CachedSeries<Sats>,
        valued: &'a mut Valued<'_>,
    ) -> ([&'a mut dyn AnyStoredVec; 8], Vec<&'a mut dyn AnyStoredVec>) {
        let (parent_flag, [parent_count, parent_value]) = self.cpfp_parent.stored_mut();
        let (child_flag, [child_count, child_value]) = self.cpfp_child.stored_mut();
        let (
            [
                nonstandard_flag,
                coinjoin_flag,
                consolidation_flag,
                batch_payout_flag,
            ],
            valued_blocks,
        ) = valued.stored_mut();
        let mut blocks: Vec<&mut dyn AnyStoredVec> = vec![
            &mut self.coinbase_value,
            transfer_volume,
            &mut self.total,
            parent_count,
            child_count,
            parent_value,
            child_value,
        ];
        blocks.extend(valued_blocks);
        blocks.extend(self.fee.distribution.iter_any_stored_mut());
        blocks.extend(self.effective_fee_rate.distribution.iter_any_stored_mut());
        blocks.extend(vsize.iter_any_stored_mut());
        blocks.extend(self.ranges.stored_mut());
        (
            [
                &mut self.fee.tx,
                &mut self.effective_fee_rate.tx,
                parent_flag,
                child_flag,
                nonstandard_flag,
                coinjoin_flag,
                consolidation_flag,
                batch_payout_flag,
            ],
            blocks,
        )
    }

    fn compute_fees(
        &mut self,
        indexer: &Indexer,
        mappings: &MappingsVecs,
        vsize: &mut TxDistribution<VSize>,
        transfer_volume: &mut CachedSeries<Sats>,
        valued: &mut Valued<'_>,
        exit: &Exit,
    ) -> Result<()> {
        let starting_lengths = indexer.compute_start();
        let vecs = indexer.vecs();
        let columns = Columns::new(indexer);
        let (txs, inputs, outputs) = (&vecs.transactions, &vecs.inputs, &vecs.outputs);
        let (input_values, output_values, spent_txouts) =
            (&inputs.value, &outputs.value, &inputs.txout_index);
        let tx_counts = &mappings.height.tx_index_count;
        let version = input_values.version()
            + output_values.version()
            + txs.first_txout_index.version()
            + inputs.first_txin_index.version()
            + outputs.first_txout_index.version()
            + txs.first_tx_index.version()
            + txs.first_txin_index.version()
            + tx_counts.version()
            + txs.weight.version()
            + txs.total_sigop_cost.version()
            + txs.total_size.version()
            + txs.tx_version.version()
            + columns.version()
            + vecs.op_return.first_index.version()
            + vecs.op_return.to_tx_index.version()
            + outputs.output_type.version()
            + inputs.output_type.version()
            + inputs.type_index.version()
            + outputs.type_index.version()
            + spent_txouts.version();
        let target = txs.first_txin_index.len();
        let max_height = txs.first_tx_index.len();
        let (heights, start_tx) = {
            let (mut txs_out, mut blocks_out) = self.outputs_mut(vsize, transfer_volume, valued);
            prepare_blocks(
                &mut txs_out,
                &mut blocks_out,
                version,
                starting_lengths,
                target,
                max_height,
                mappings,
                &txs.first_tx_index,
                exit,
            )?
        };
        let start_height = heights.start;
        if heights.is_empty() {
            return Ok(());
        }

        let mut cumulative = (
            transfer_volume.collect_last().unwrap_or_default(),
            valued.inscription_fees.collect_last().unwrap_or_default(),
        );

        let mut height = start_height;
        let mut pushed_txs = 0usize;
        let mut last_progress = Instant::now();
        while height < max_height {
            let wave_end = (height + WAVE_HEIGHTS).min(max_height);
            let tasks: Vec<Vec<ComputedBlock>> = (height..wave_end)
                .into_par_iter()
                .step_by(TASK_HEIGHTS)
                .map(|from| {
                    compute_task(
                        indexer,
                        tx_counts,
                        columns,
                        from..(from + TASK_HEIGHTS).min(wave_end),
                        max_height,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            for blocks in tasks {
                for block in blocks {
                    pushed_txs += block.fees.len();
                    self.push_block(block, vsize, transfer_volume, valued, &mut cumulative);
                }
            }
            self.write_fees(vsize, transfer_volume, valued, exit)?;
            height = wave_end;
            exit.park_if_shutting_down();
            if height < max_height && last_progress.elapsed() >= Duration::from_secs(10) {
                info!(
                    "Computing transaction fees: block {}/{}, transactions {}/{}",
                    height - 1,
                    max_height - 1,
                    pushed_txs,
                    target - start_tx,
                );
                last_progress = Instant::now();
            }
        }

        Ok(())
    }

    /// Pushes one computed block's per-transaction and per-block values.
    fn push_block(
        &mut self,
        block: ComputedBlock,
        vsize: &mut TxDistribution<VSize>,
        transfer_volume: &mut CachedSeries<Sats>,
        valued: &mut Valued<'_>,
        cumulative: &mut (Sats, Sats),
    ) {
        let mut parent_count = 0;
        let mut child_count = 0;
        let mut nonstandard_count = 0;
        let mut coinjoin_count = 0;
        let mut consolidation_count = 0;
        let mut batch_payout_count = 0;
        for ((&fee, &effective), &mask) in block
            .fees
            .iter()
            .zip(&block.effective_fee_rates)
            .zip(&block.masks)
        {
            let is_parent = is(mask, CPFP_PARENT);
            let is_child = is(mask, CPFP_CHILD);
            let is_nonstandard = is(mask, NONSTANDARD);
            let is_coinjoin = is(mask, COINJOIN);
            let is_consolidation = is(mask, CONSOLIDATION);
            let is_batch_payout = is(mask, BATCH_PAYOUT);
            parent_count += u64::from(is_parent);
            child_count += u64::from(is_child);
            nonstandard_count += u64::from(is_nonstandard);
            coinjoin_count += u64::from(is_coinjoin);
            consolidation_count += u64::from(is_consolidation);
            batch_payout_count += u64::from(is_batch_payout);
            self.fee.tx.push(fee);
            self.effective_fee_rate.tx.push(effective);
            self.cpfp_parent.flag.push(Boolean::from(is_parent));
            self.cpfp_child.flag.push(Boolean::from(is_child));
            valued.nonstandard_flag.push(Boolean::from(is_nonstandard));
            valued
                .patterns
                .coinjoin
                .flag
                .push(Boolean::from(is_coinjoin));
            valued
                .patterns
                .consolidation
                .flag
                .push(Boolean::from(is_consolidation));
            valued
                .patterns
                .batch_payout
                .flag
                .push(Boolean::from(is_batch_payout));
        }
        self.cpfp_parent.count.push_block(Count::from(parent_count));
        self.cpfp_child.count.push_block(Count::from(child_count));
        self.cpfp_parent.count.value.push(block.values[CPFP_PARENT]);
        self.cpfp_child.count.value.push(block.values[CPFP_CHILD]);
        valued
            .nonstandard_count
            .push_block(Count::from(nonstandard_count));
        valued
            .patterns
            .coinjoin
            .count
            .push_block(Count::from(coinjoin_count));
        valued
            .patterns
            .consolidation
            .count
            .push_block(Count::from(consolidation_count));
        valued
            .patterns
            .batch_payout
            .count
            .push_block(Count::from(batch_payout_count));
        for (bit, value) in valued.values_mut() {
            value.push(block.values[bit]);
        }
        self.ranges.push_block(&block.ranges);
        valued.tallied.push_block(&block.tally);
        valued.vsize_total.push_block(block.vsize_total);
        valued
            .bip69_expected
            .push_block(ExpectedCount::from(block.bip69_expected));
        cumulative.1 += block.inscription_fees;
        valued.inscription_fees.push(cumulative.1);
        self.fee.distribution.push(block.fee_stats);
        self.effective_fee_rate.distribution.push(block.rate_stats);
        vsize.push(block.vsize_stats);
        self.coinbase_value.push(block.coinbase_value);
        self.total.push(block.total_fee);
        cumulative.0 += block.transfer_volume;
        transfer_volume.push(cumulative.0);
    }

    fn write_fees(
        &mut self,
        vsize: &mut TxDistribution<VSize>,
        transfer_volume: &mut CachedSeries<Sats>,
        valued: &mut Valued<'_>,
        exit: &Exit,
    ) -> Result<()> {
        let (txs, blocks) = self.outputs_mut(vsize, transfer_volume, valued);
        write_locked(txs.into_iter().chain(blocks), exit)
    }
}
