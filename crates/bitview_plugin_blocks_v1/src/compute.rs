use bitview_compute::{Inputs, par_waves};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_plugin_pools::STORAGE as POOLS_STORAGE;
use brk_error::{Error, Result};
use brk_types::{FeeRate, Height, Version};
use vecdb::{AnyStoredVec, AnyVec, ReadableVec, VecIndex};

use crate::{BlockV1Row, Dependencies, START_BYTES, Vecs};

const HEADER_BYTES: usize = 80;

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let Dependencies {
            indexer,
            inputs,
            outputs,
            mining,
            transactions,
            pools,
            price,
            utxo_set,
        } = dependencies;
        let exit = context.exit();

        let reader = indexer.reader();
        let blocks = &indexer.vecs().blocks;
        let txs = &indexer.vecs().transactions;
        let fees = &mining.rewards.fees.block.sats.height;
        let rewards = &mining.rewards.coinbase.block.sats.height;
        let input_counts = &inputs.count.block.height;
        let output_counts = &outputs.count.block.height;
        let utxo_counts = &utxo_set.count.height;
        let input_volumes = &transactions.transfer_volume.block.sats.height;
        let prices = &price.spot.cents.height;
        let rates = &transactions.fees.effective_fee_rate.distribution;
        let rates = [
            &rates.min.height,
            &rates.p10.height,
            &rates.p25.height,
            &rates.median.height,
            &rates.p75.height,
            &rates.p90.height,
            &rates.max.height,
        ];
        let amounts = &transactions.fees.fee.distribution;
        let amounts = [
            &amounts.min.height,
            &amounts.p10.height,
            &amounts.p25.height,
            &amounts.median.height,
            &amounts.p75.height,
            &amounts.p90.height,
            &amounts.max.height,
        ];
        let block_pool = POOLS_STORAGE.available().then_some(&pools.block_pool);

        let columns: [&dyn AnyVec; 18] = [
            &blocks.blockhash,
            &blocks.difficulty,
            &blocks.position,
            &blocks.timestamp,
            &blocks.median_time,
            &*blocks.size,
            &*blocks.weight,
            &*blocks.segwit_tx_count,
            &*blocks.segwit_tx_size,
            &*blocks.segwit_tx_weight,
            &txs.first_tx_index,
            fees,
            rewards,
            input_counts,
            output_counts,
            utxo_counts,
            input_volumes,
            prices,
        ];
        let range = Inputs::new(
            Version::ONE,
            columns
                .into_iter()
                .chain(rates.map(|column| column as &dyn AnyVec))
                .chain(amounts.map(|column| column as &dyn AnyVec))
                .chain(block_pool.map(|column| column as &dyn AnyVec)),
        )
        .prepare(
            [&mut self.rows as &mut dyn AnyStoredVec],
            indexer.compute_start().height.to_usize(),
            exit,
        )?;
        if range.is_empty() {
            return Ok(());
        }

        let tx_len = txs.txid.len();
        let height_len = txs.first_tx_index.len();
        par_waves(
            range.len(),
            |chunk| {
                let (from, to) = (range.start + chunk.start, range.start + chunk.end);

                let mut first_txs: Vec<usize> = txs
                    .first_tx_index
                    .collect_range_at(from, (to + 1).min(height_len))
                    .into_iter()
                    .map(VecIndex::to_usize)
                    .collect();
                if to == height_len {
                    first_txs.push(tx_len);
                }
                let coinbase_sizes = txs.total_size.read_sorted_at(&first_txs[..to - from]);

                let blockhashes = blocks.blockhash.collect_range_at(from, to);
                let difficulties = blocks.difficulty.collect_range_at(from, to);
                let positions = blocks.position.collect_range_at(from, to);
                let timestamps = blocks.timestamp.collect_range_at(from, to);
                let median_times = blocks.median_time.collect_range_at(from, to);
                let sizes = blocks.size.collect_range_at(from, to);
                let weights = blocks.weight.collect_range_at(from, to);
                let segwit_txs = blocks.segwit_tx_count.collect_range_at(from, to);
                let segwit_sizes = blocks.segwit_tx_size.collect_range_at(from, to);
                let segwit_weights = blocks.segwit_tx_weight.collect_range_at(from, to);
                let fees = fees.collect_range_at(from, to);
                let rewards = rewards.collect_range_at(from, to);
                let input_counts = input_counts.collect_range_at(from, to);
                let output_counts = output_counts.collect_range_at(from, to);
                let utxo_counts = utxo_counts.collect_range_at(from, to);
                let input_volumes = input_volumes.collect_range_at(from, to);
                let prices = prices.collect_range_at(from, to);
                let rates = rates.map(|column| column.collect_range_at(from, to));
                let amounts = amounts.map(|column| column.collect_range_at(from, to));
                let slugs =
                    block_pool.map_or_else(Vec::new, |column| column.collect_range_at(from, to));
                let pool_block_numbers = pools.heights.block_numbers(&slugs, Height::from(from));

                let places: Vec<_> = positions
                    .iter()
                    .zip(&sizes)
                    .map(|(&position, &size)| (position, START_BYTES.min(*size as usize)))
                    .collect();
                let starts = reader.read_raw_batch(&places)?;

                (0..to - from)
                    .map(|i| {
                        // Checked here once: requests serve these bytes as they are.
                        let header = &starts[i][..HEADER_BYTES];
                        let height = Height::from(from + i);
                        reader.verify_header(height, positions[i], header, &blockhashes[i])?;
                        let mut start = [0; START_BYTES];
                        start[..starts[i].len()].copy_from_slice(&starts[i]);
                        let tx_count = first_txs[i + 1]
                            .checked_sub(first_txs[i])
                            .filter(|&count| count != 0)
                            .ok_or(Error::Internal("Invalid block transaction range"))?;
                        Ok(BlockV1Row {
                            difficulty: *difficulties[i],
                            position: u64::from(positions[i]),
                            total_fees: u64::from(fees[i]),
                            reward: u64::from(rewards[i]),
                            total_inputs: *input_counts[i],
                            total_outputs: *output_counts[i],
                            utxo_set_size: *utxo_counts[i],
                            total_input_amt: u64::from(input_volumes[i]),
                            price_cents: *prices[i],
                            fee_range: rates.each_ref().map(|column| {
                                let rate: FeeRate = column[i];
                                if f64::from(rate).is_nan() {
                                    0
                                } else {
                                    rate.milli()
                                }
                            }),
                            fee_percentiles: amounts.each_ref().map(|column| u64::from(column[i])),
                            segwit_size: *segwit_sizes[i],
                            segwit_weight: u32::from(segwit_weights[i]),
                            tx_count: tx_count as u32,
                            size: *sizes[i],
                            weight: u32::from(weights[i]),
                            timestamp: *timestamps[i],
                            median_time: *median_times[i],
                            pool_block_number: pool_block_numbers
                                .get(i)
                                .map_or(0, |&number| number as u32),
                            coinbase_size: *coinbase_sizes[i] as u32,
                            segwit_txs: *segwit_txs[i],
                            pool_slug: slugs.get(i).map_or(0, |&slug| u16::from(u8::from(slug))),
                            start,
                        })
                    })
                    .collect()
            },
            |rows: Vec<BlockV1Row>| {
                exit.park_if_shutting_down();
                let _lock = exit.lock();
                self.rows.write_slice(&rows)?;
                Ok(())
            },
        )?;

        let _lock = exit.lock();
        self.db.flush();
        Ok(())
    }
}
