mod block;
mod kinds;

use std::{
    mem,
    ops::Range,
    time::{Duration, Instant},
};

use bitview_compute::{try_join, write_locked};
use bitview_plugin_indexer::{Indexer, InputRow};
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{Boolean, Count, ExpectedCount, TxInIndex, TxOutIndex, TypeIndex};
use bitview_vecs::{BlockSeries, CachedSeries, LazyIndexedVec, LazyPreviousDeltaVec};
use bitview_error::{OptionData, Result};
use bitview_exit::Exit;
use bitview_primitives::{
    Cents, CheckedSub, CoinjoinCandidate, FeeRate, Height, OutputType, Sats, SigOps, TxIndex, TxShape, VSize, Version,
};
use rayon::prelude::*;
use tracing::info;
use vecdb::{
    AnyStoredVec, AnyVec, BytesVecReader, ComputeVec, Cursor, PcoVec, PcoVecValue,
    ReadableCloneableVec, ReadableVec, VecIndex, WritableVec,
};

use super::Vecs;
use crate::{
    distribution::{CountedDistribution, Rows, Sizes, Stats},
    fees::ranges::BlockRanges,
    resume::prepare_blocks,
};
pub use block::BlockComponents;
use block::{Block, is};
use kinds::{
    BATCH_PAYOUT, COINJOIN, CONSOLIDATION, CPFP_CHILD, CPFP_PARENT, Columns, INSCRIPTION,
    NONSTANDARD, ONE_INPUT, ONE_OUTPUT, PLAIN, READ, SEGWIT, Tally, VERSIONS,
};
pub(crate) use kinds::{Tallied, Valued};

/// Heights one parallel task reads and computes independently.
const TASK_HEIGHTS: usize = 64;
/// Heights per wave of parallel tasks, bounding the eight per-transaction vectors buffered before
/// each flush (~3M transactions per wave at the tip).
const WAVE_HEIGHTS: usize = 1_024;
/// Minimum transactions in a wave before flushing the per-transaction `PcoVec`s in parallel;
/// tip updates stay serial on the calling thread so they never take cores from HTTP requests.
const PARALLEL_WRITE_TXS: usize = 65_536;

/// Lazy reader for the ~0.1% of transactions that are CoinJoin candidates; untouched when a task
/// has none. Input rows and output values come directly from the task's flat buffers.
struct CoinjoinReader<'a> {
    candidate: CoinjoinCandidate<(OutputType, TypeIndex)>,
    input_type_index: Cursor<'a, TxInIndex, TypeIndex, PcoVec<TxInIndex, TypeIndex>>,
    output_type: BytesVecReader<TxOutIndex, OutputType>,
    output_type_index: Cursor<'a, TxOutIndex, TypeIndex, PcoVec<TxOutIndex, TypeIndex>>,
}

impl<'a> CoinjoinReader<'a> {
    fn new(indexer: &'a Indexer) -> Self {
        let vecs = indexer.vecs();
        Self {
            candidate: CoinjoinCandidate::default(),
            input_type_index: vecs.inputs.type_index.cursor(),
            output_type: vecs.outputs.output_type.reader(),
            output_type_index: vecs.outputs.type_index.cursor(),
        }
    }

    fn is_coinjoin(
        &mut self,
        first_input: usize,
        in_rows: &[InputRow],
        first_output: usize,
        out_values: &[Sats],
    ) -> bool {
        let address = |output_type: OutputType, index| output_type.is_addr().then_some((output_type, index));
        self.candidate.clear(in_rows.len() + out_values.len());
        in_rows.iter().enumerate().all(|(offset, &row)| {
            let index = first_input + offset;
            self.candidate.add(
                row.value,
                address(row.output_type, self.input_type_index.get(index).unwrap()),
            )
        }) && out_values.iter().enumerate().all(|(offset, &value)| {
            let index = first_output + offset;
            self.candidate.add(
                value,
                address(
                    self.output_type.get_at(index),
                    self.output_type_index
                        .get(index)
                        .expect("aligned type index"),
                ),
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
/// `BlockComponents` scratch across the task and dropping transient buffers before returning.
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
    columns.read(heights, task_first_tx, &tx_counts, &mut bits);

    let task_tx_len = task_end_tx - task_first_tx;
    let task_in_len = task_in_end - task_in_start;
    let task_out_len = task_out_end - task_out_start;

    let mut weights = Vec::with_capacity(task_tx_len);
    txs.weight
        .read_uncached_into_at(task_first_tx, task_end_tx, &mut weights);
    let mut tx_rows = Vec::with_capacity(task_tx_len);
    txs.row
        .read_uncached_into_at(task_first_tx, task_end_tx, &mut tx_rows);
    let mut tx_versions = Vec::with_capacity(task_tx_len);
    txs.tx_version
        .read_uncached_into_at(task_first_tx, task_end_tx, &mut tx_versions);
    let mut txout_starts = Vec::with_capacity(task_tx_len);
    txs.first_txout_index
        .read_uncached_into_at(task_first_tx, task_end_tx, &mut txout_starts);
    // Ascending, so walked alongside the transactions.
    let mut op_return_txs = Vec::with_capacity(op_ret_end - op_ret_start);
    op_returns
        .to_tx_index
        .read_uncached_into_at(op_ret_start, op_ret_end, &mut op_return_txs);
    let mut spent_txouts = Vec::with_capacity(task_in_len);
    inputs
        .txout_index
        .read_uncached_into_at(task_in_start, task_in_end, &mut spent_txouts);
    let mut input_rows = Vec::with_capacity(task_in_len);
    inputs
        .row
        .read_uncached_into_at(task_in_start, task_in_end, &mut input_rows);
    let mut output_values = Vec::with_capacity(task_out_len);
    outputs
        .value
        .read_uncached_into_at(task_out_start, task_out_end, &mut output_values);

    let mut block = Block::default();
    let mut block_txin_starts = Vec::new();
    let mut components = BlockComponents::default();
    let mut coinjoin_reader = None;
    let mut computed = Vec::with_capacity(task_len);
    let mut first_tx = task_first_tx;
    let mut op_ret_pos = 0usize;

    for (offset, &n) in tx_counts.iter().enumerate() {
        let tx_rel = first_tx - task_first_tx;
        let tx_range = tx_rel..tx_rel + n;
        let block_tx_rows = &tx_rows[tx_range.clone()];
        block_txin_starts.clear();
        block_txin_starts.extend(block_tx_rows.iter().map(|r| r.first_txin_index));
        let block_txout_starts = &txout_starts[tx_range];
        let input_begin = block_txin_starts[0].to_usize();
        let input_end = in_bounds
            .get(offset + 1)
            .map_or(input_len, |index| index.to_usize());
        let output_end = out_bounds
            .get(offset + 1)
            .map_or(output_len, |index| index.to_usize());
        let block_in_range = input_begin - task_in_start..input_end - task_in_start;
        let block_spent_txouts = &spent_txouts[block_in_range.clone()];
        let block_input_rows = &input_rows[block_in_range];

        block.reset(first_tx);
        block.height = task_start + offset;
        block.task_offset = tx_rel;
        block.input_begin = input_begin;
        block.output_end = output_end;

        // SegWit serialization weighs its witness bytes once, not four times.
        block.vsizes.reserve(n);
        block.weights.reserve(n);
        block.masks.reserve(n);
        block.payments.reserve(n);
        block.input_values.reserve(n);
        block.output_values.reserve(n);
        for tx in 0..n {
            let idx = tx_rel + tx;
            let weight = weights[idx];
            let row = block_tx_rows[tx];
            let sigop = row.total_sigop_cost;
            let size = u64::from(u32::from(row.total_size));
            let version = tx_versions[idx];
            block.vsizes.push(weight.into());
            block
                .weights
                .push(SigOps::from(sigop).adjust_weight(weight.into()));
            // 1, 2, 3, then any other (the indexer's 255).
            let version_kind = (*version as usize).wrapping_sub(1).min(3);
            let mut mask = (u64::from(u64::from(weight) != 4 * size) << SEGWIT)
                | (1 << (VERSIONS + version_kind));

            let first_input = block_txin_starts[tx].to_usize();
            let next_input = block_txin_starts
                .get(tx + 1)
                .map_or(input_end, |i| i.to_usize());
            let tx_inputs = next_input - first_input;
            let first_output = block_txout_starts[tx].to_usize();
            let next_output = block_txout_starts
                .get(tx + 1)
                .map_or(output_end, |i| i.to_usize());
            let tx_outputs = next_output - first_output;
            let tx_in_rows =
                &input_rows[first_input - task_in_start..next_input - task_in_start];
            let tx_out_values =
                &output_values[first_output - task_out_start..next_output - task_out_start];
            block
                .input_values
                .push(tx_in_rows.iter().map(|r| r.value).sum());
            block
                .output_values
                .push(tx_out_values.iter().copied().sum());

            block.bip69_expected += bip69_chance(tx_inputs, tx_outputs);
            block.tally.one_input_one_output += u64::from(tx_inputs == 1 && tx_outputs == 1);
            block.tally.one_input_two_output += u64::from(tx_inputs == 1 && tx_outputs == 2);
            let mut paying = tx_outputs;
            while op_ret_pos < op_return_txs.len()
                && op_return_txs[op_ret_pos].to_usize() == first_tx + tx
            {
                paying -= 1;
                op_ret_pos += 1;
            }
            // All but one, its likely change, when there are several.
            block
                .payments
                .push((paying - usize::from(paying > 1)) as u32);
            let has_op_return = paying < tx_outputs;
            let plain = tx != 0 && !has_op_return && !bit_set(&bits[INSCRIPTION], idx);
            block.tally.plain += u64::from(plain);
            let shape = TxShape::of(tx_inputs, tx_outputs);
            let consolidation = shape == TxShape::Consolidation;
            let batch_payout = tx != 0 && shape == TxShape::BatchPayout;
            let coinjoin = shape == TxShape::ManyToMany
                && plain
                && coinjoin_reader
                    .get_or_insert_with(|| CoinjoinReader::new(indexer))
                    .is_coinjoin(first_input, tx_in_rows, first_output, tx_out_values);
            mask |= (u64::from(tx_inputs == 1) << ONE_INPUT)
                | (u64::from(tx_outputs == 1) << ONE_OUTPUT)
                | (u64::from(coinjoin) << COINJOIN)
                | (u64::from(consolidation) << CONSOLIDATION)
                | (u64::from(batch_payout) << BATCH_PAYOUT)
                | (u64::from(plain) << PLAIN);
            block.masks.push(mask);
        }

        block.compute(
            &mut components,
            &bits,
            &block_txin_starts,
            block_txout_starts,
            block_spent_txouts,
            block_input_rows,
            indexer,
        )?;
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

fn push<'a, T: PcoVecValue>(
    heights: impl Iterator<Item = &'a mut BlockSeries<T>>,
    values: impl IntoIterator<Item = T>,
) {
    for (height, value) in heights.zip(values) {
        height.push(value);
    }
}

impl Vecs {
    /// The fee pass: the one walk of every transaction with its inputs' values, so all that needs
    /// them is computed in it: the per-block fee, effective fee rate and `vsize` distributions,
    /// every kind's value (`valued`, and its CPFP roles'), the counts it tallies (payments,
    /// transaction shapes, ephemeral dust), BIP-69's chance matches, nonstandard transactions,
    /// structural patterns (CoinJoin, consolidation, batch payout), plain transactions and
    /// inscriptions' fees; then the cumulative fee total.
    pub(crate) fn compute(
        &mut self,
        indexer: &Indexer,
        mappings: &MappingsVecs,
        vsize: &mut CountedDistribution<VSize, Sizes>,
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

    /// The fees' and effective fee rates' percentiles over whole periods.
    pub(crate) fn compute_periods(
        &mut self,
        indexer: &Indexer,
        mappings: &MappingsVecs,
        vsizes: &impl ReadableVec<TxIndex, VSize>,
        blocks: &Range<usize>,
        exit: &Exit,
    ) -> Result<()> {
        let first_tx = &indexer.vecs().transactions.first_tx_index;
        try_join(
            || {
                let rows = Rows {
                    first_tx,
                    values: &self.fee.tx,
                    vsizes: None,
                    skipped: 1,
                };
                self.fee
                    .distribution
                    .compute_periods(&rows, mappings, blocks, exit)
            },
            || {
                let rows = Rows {
                    first_tx,
                    values: &self.effective_fee_rate.tx,
                    vsizes: Some(vsizes),
                    skipped: 1,
                };
                self.effective_fee_rate
                    .distribution
                    .compute_periods(&rows, mappings, blocks, exit)
            },
        )
    }

    /// What each block's fees were beyond its cheapest rate, then in dollars. Apart from the fee
    /// pass, whose outputs restart together: one more there would compute them all again.
    pub(crate) fn compute_above_cheapest_rate(
        &mut self,
        start: Height,
        price: &impl ReadableVec<Height, Cents>,
        vsize_cumulative: &impl ReadableCloneableVec<Height, VSize>,
        exit: &Exit,
    ) -> Result<()> {
        let at_cheapest = LazyIndexedVec::new(
            "fees_at_cheapest_rate",
            Version::ZERO,
            &self.effective_fee_rate.distribution.min,
            &LazyPreviousDeltaVec::new("tx_vsize", Version::ZERO, vsize_cumulative),
            // No rate where only the coinbase is: no fee either.
            |_, cheapest: FeeRate, vsize| cheapest.or_zero().fee_for_vsize(vsize),
        );
        self.above_cheapest_rate.compute_from_pair(
            start,
            price,
            &self.total,
            &at_cheapest,
            |_, fees, at_cheapest| fees.checked_sub(at_cheapest).unwrap_or_default(),
            exit,
        )
    }

    /// The fee pass's outputs, one restart group: per transaction, then per block.
    fn outputs_mut<'a>(
        &'a mut self,
        vsize: &'a mut CountedDistribution<VSize, Sizes>,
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
        fn stored(height: &mut (impl AnyStoredVec + 'static)) -> &mut dyn AnyStoredVec {
            height
        }
        blocks.extend(self.fee.distribution.heights_mut().map(stored));
        blocks.extend(self.effective_fee_rate.distribution.heights_mut().map(stored));
        blocks.extend(vsize.heights_mut().map(stored));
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
        vsize: &mut CountedDistribution<VSize, Sizes>,
        transfer_volume: &mut CachedSeries<Sats>,
        valued: &mut Valued<'_>,
        exit: &Exit,
    ) -> Result<()> {
        let vecs = indexer.vecs();
        let columns = Columns::new(indexer);
        let (txs, inputs, outputs) = (&vecs.transactions, &vecs.inputs, &vecs.outputs);
        let (input_rows, output_values, spent_txouts) =
            (&inputs.row, &outputs.value, &inputs.txout_index);
        let tx_counts = &mappings.height.tx_count;
        let version = input_rows.version()
            + output_values.version()
            + txs.first_txout_index.version()
            + inputs.first_txin_index.version()
            + outputs.first_txout_index.version()
            + txs.first_tx_index.version()
            + txs.row.version()
            + tx_counts.version()
            + txs.weight.version()
            + txs.tx_version.version()
            + columns.version()
            + vecs.op_return.first_index.version()
            + vecs.op_return.to_tx_index.version()
            + outputs.output_type.version()
            + inputs.type_index.version()
            + outputs.type_index.version()
            + spent_txouts.version();
        let (heights, tx_range) = {
            let (mut txs_out, mut blocks_out) = self.outputs_mut(vsize, transfer_volume, valued);
            prepare_blocks(
                &mut txs_out,
                &mut blocks_out,
                version,
                indexer,
                mappings,
                exit,
            )?
        };
        if heights.is_empty() {
            return Ok(());
        }
        let Range { start, end: max_height } = heights;

        let mut cumulative = (
            transfer_volume.collect_last().unwrap_or_default(),
            valued.inscription_fees.collect_last().unwrap_or_default(),
        );

        let mut height = start;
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
            let mut wave_txs = 0usize;
            for blocks in tasks {
                for block in blocks {
                    wave_txs += block.fees.len();
                    self.push_block(block, vsize, transfer_volume, valued, &mut cumulative);
                }
            }
            pushed_txs += wave_txs;
            self.write_fees(vsize, transfer_volume, valued, wave_txs, exit)?;
            height = wave_end;
            exit.check()?;
            if height < max_height && last_progress.elapsed() >= Duration::from_secs(10) {
                info!(
                    "Computing transaction fees: block {}/{}, transactions {}/{}",
                    height - 1,
                    max_height - 1,
                    pushed_txs,
                    tx_range.len(),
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
        vsize: &mut CountedDistribution<VSize, Sizes>,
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
        push(self.fee.distribution.heights_mut(), block.fee_stats);
        push(
            self.effective_fee_rate.distribution.heights_mut(),
            block.rate_stats,
        );
        push(vsize.heights_mut(), block.vsize_stats);
        self.coinbase_value.push(block.coinbase_value);
        self.total.push(block.total_fee);
        cumulative.0 += block.transfer_volume;
        transfer_volume.push(cumulative.0);
    }

    fn write_fees(
        &mut self,
        vsize: &mut CountedDistribution<VSize, Sizes>,
        transfer_volume: &mut CachedSeries<Sats>,
        valued: &mut Valued<'_>,
        wave_txs: usize,
        exit: &Exit,
    ) -> Result<()> {
        let (mut txs, blocks) = self.outputs_mut(vsize, transfer_volume, valued);
        if wave_txs < PARALLEL_WRITE_TXS {
            return write_locked(txs.into_iter().chain(blocks), exit);
        }
        // Hold one exit guard across the whole wave write (parallel per-tx PCO flushes plus
        // per-block vecs) so a soft quit waits for every vec to finish before exiting.
        let _lock = exit.lock();
        txs.par_iter_mut()
            .try_for_each(|vec| vec.write().map(|_| ()))?;
        for vec in blocks {
            vec.write()?;
        }
        Ok(())
    }
}
