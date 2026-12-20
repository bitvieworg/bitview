use bitcoin::{
    consensus::{Decodable, encode::VarInt},
    io::FromStd,
};
use bitview_compute::{Inputs, par_waves};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_plugin_pools::STORAGE as POOLS_STORAGE;
use brk_error::{Error, Result};
use brk_types::{Dollars, Height, RawTx, Version, sha256d};
use vecdb::{AnyStoredVec, AnyVec, ReadableVec, VecIndex};

use crate::{BlockV1Row, Dependencies, MAX_INLINE_COINBASE, Vecs};

const HEADER_SIZE: usize = 80;
/// 80-byte block header + up to 9-byte tx-count varint + inline coinbase prefix.
const PREFIX_BYTES: usize = 1120;
const _: () = assert!(HEADER_SIZE + 9 + MAX_INLINE_COINBASE <= PREFIX_BYTES);

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let Dependencies {
            indexer,
            mining,
            transactions,
            pools,
            price,
            utxo_count,
        } = dependencies;
        let exit = context.exit();

        let idx_vecs = indexer.vecs();
        let blocks = &idx_vecs.blocks;
        let txs = &idx_vecs.transactions;
        let idx_inputs = &idx_vecs.inputs;
        let idx_outputs = &idx_vecs.outputs;
        let fr = &transactions.fees.effective_fee_rate.distribution;
        let fa = &transactions.fees.fee.distribution;
        let pools_available = POOLS_STORAGE.available();

        let base_inputs: [&dyn AnyVec; 32] = [
            &blocks.blockhash,
            &blocks.difficulty,
            &*blocks.size,
            &*blocks.weight,
            &blocks.position,
            &blocks.timestamp,
            &blocks.median_time,
            &*blocks.segwit_tx_count,
            &*blocks.segwit_tx_size,
            &*blocks.segwit_tx_weight,
            &txs.first_tx_index,
            &idx_inputs.first_txin_index,
            &idx_outputs.first_txout_index,
            &mining.rewards.fees.block.sats.height,
            &mining.rewards.coinbase.block.sats.height,
            utxo_count,
            &price.spot.cents.height,
            &transactions.transfer_volume.block.sats.height,
            &fr.min.height,
            &fr.p10.height,
            &fr.p25.height,
            &fr.median.height,
            &fr.p75.height,
            &fr.p90.height,
            &fr.max.height,
            &fa.min.height,
            &fa.p10.height,
            &fa.p25.height,
            &fa.median.height,
            &fa.p75.height,
            &fa.p90.height,
            &fa.max.height,
        ];
        let inputs = Inputs::new(
            Version::ONE,
            base_inputs
                .into_iter()
                .chain(pools_available.then_some(&pools.block_pool as &dyn AnyVec)),
        );

        let range = inputs.prepare(
            [&mut self.rows as &mut dyn AnyStoredVec],
            indexer.compute_start().height.to_usize(),
            exit,
        )?;
        if range.is_empty() {
            return Ok(());
        }

        let reader = indexer.reader();
        let total_txs = txs.txid.len();
        let total_txins = idx_inputs.txout_index.len();
        let total_txouts = idx_outputs.value.len();
        let first_tx_len = txs.first_tx_index.len();
        let first_txin_len = idx_inputs.first_txin_index.len();
        let first_txout_len = idx_outputs.first_txout_index.len();
        let start = range.start;

        par_waves(
            range.len(),
            |rel| {
                let chunk_start = start + rel.start;
                let chunk_end = start + rel.end;
                let count = chunk_end - chunk_start;

                let blockhashes = blocks.blockhash.collect_range_at(chunk_start, chunk_end);
                let difficulties = blocks.difficulty.collect_range_at(chunk_start, chunk_end);
                let sizes = blocks.size.collect_range_at(chunk_start, chunk_end);
                let weights = blocks.weight.collect_range_at(chunk_start, chunk_end);
                let positions = blocks.position.collect_range_at(chunk_start, chunk_end);
                let timestamps = blocks.timestamp.collect_range_at(chunk_start, chunk_end);
                let median_times = blocks.median_time.collect_range_at(chunk_start, chunk_end);
                let segwit_txs = blocks
                    .segwit_tx_count
                    .collect_range_at(chunk_start, chunk_end);
                let segwit_sizes = blocks
                    .segwit_tx_size
                    .collect_range_at(chunk_start, chunk_end);
                let segwit_weights = blocks
                    .segwit_tx_weight
                    .collect_range_at(chunk_start, chunk_end);

                let first_txs = txs
                    .first_tx_index
                    .collect_range_at(chunk_start, (chunk_end + 1).min(first_tx_len));
                let first_txins = idx_inputs
                    .first_txin_index
                    .collect_range_at(chunk_start, (chunk_end + 1).min(first_txin_len));
                let first_txouts = idx_outputs
                    .first_txout_index
                    .collect_range_at(chunk_start, (chunk_end + 1).min(first_txout_len));

                let fee_sats = mining
                    .rewards
                    .fees
                    .block
                    .sats
                    .height
                    .collect_range_at(chunk_start, chunk_end);
                let coinbase_sats = mining
                    .rewards
                    .coinbase
                    .block
                    .sats
                    .height
                    .collect_range_at(chunk_start, chunk_end);
                let utxo_set_sizes = utxo_count.collect_range_at(chunk_start, chunk_end);
                let prices = price
                    .spot
                    .cents
                    .height
                    .collect_range_at(chunk_start, chunk_end);
                let input_volumes = transactions
                    .transfer_volume
                    .block
                    .sats
                    .height
                    .collect_range_at(chunk_start, chunk_end);

                let fr_min = fr.min.height.collect_range_at(chunk_start, chunk_end);
                let fr_p10 = fr.p10.height.collect_range_at(chunk_start, chunk_end);
                let fr_p25 = fr.p25.height.collect_range_at(chunk_start, chunk_end);
                let fr_med = fr.median.height.collect_range_at(chunk_start, chunk_end);
                let fr_p75 = fr.p75.height.collect_range_at(chunk_start, chunk_end);
                let fr_p90 = fr.p90.height.collect_range_at(chunk_start, chunk_end);
                let fr_max = fr.max.height.collect_range_at(chunk_start, chunk_end);

                let fa_min = fa.min.height.collect_range_at(chunk_start, chunk_end);
                let fa_p10 = fa.p10.height.collect_range_at(chunk_start, chunk_end);
                let fa_p25 = fa.p25.height.collect_range_at(chunk_start, chunk_end);
                let fa_med = fa.median.height.collect_range_at(chunk_start, chunk_end);
                let fa_p75 = fa.p75.height.collect_range_at(chunk_start, chunk_end);
                let fa_p90 = fa.p90.height.collect_range_at(chunk_start, chunk_end);
                let fa_max = fa.max.height.collect_range_at(chunk_start, chunk_end);

                let (pool_slugs, pool_block_numbers) = if pools_available {
                    let slugs = pools.block_pool.collect_range_at(chunk_start, chunk_end);
                    let numbers = pools
                        .heights
                        .block_numbers(&slugs, Height::from(chunk_start));
                    (slugs, numbers)
                } else {
                    (Vec::new(), Vec::new())
                };

                let prefixes = reader.read_raw_prefix_batch(&positions, PREFIX_BYTES)?;
                let mut rows = Vec::with_capacity(count);

                for i in 0..count {
                    let next_tx = first_txs.get(i + 1).map_or(total_txs, |&v| v.to_usize());
                    let tx_count = next_tx
                        .checked_sub(first_txs[i].to_usize())
                        .and_then(|n| u32::try_from(n).ok())
                        .filter(|&n| n != 0)
                        .ok_or(Error::Internal("Invalid block transaction range"))?;

                    let next_in = first_txins
                        .get(i + 1)
                        .map_or(total_txins, |&v| v.to_usize());
                    let total_inputs = next_in
                        .checked_sub(first_txins[i].to_usize())
                        .and_then(|n| n.checked_sub(1))
                        .ok_or(Error::Internal("Invalid block input range"))?
                        as u64;

                    let next_out = first_txouts
                        .get(i + 1)
                        .map_or(total_txouts, |&v| v.to_usize());
                    let total_outputs = next_out
                        .checked_sub(first_txouts[i].to_usize())
                        .ok_or(Error::Internal("Invalid block output range"))?
                        as u64;

                    let Some((raw_header, mut rest)) =
                        prefixes.get(i).split_at_checked(HEADER_SIZE)
                    else {
                        return Err(Error::Internal("Failed to read block header"));
                    };
                    let blockhash: [u8; 32] = *blockhashes[i];
                    if sha256d(raw_header) != blockhash {
                        return Err(Error::Internal("Block header differs from index"));
                    }
                    let varint = VarInt::consensus_decode(&mut FromStd::new(&mut rest))
                        .map_err(|_| Error::Internal("Failed to decode block transaction count"))?;
                    if varint.0 != u64::from(tx_count) {
                        return Err(Error::Internal(
                            "Block transaction count differs from index",
                        ));
                    }
                    let varint_len = varint.size() as u8;

                    let mut coinbase_bytes = [0u8; MAX_INLINE_COINBASE];
                    let coinbase_len = match RawTx::parse_prefix(rest) {
                        Some(cb) if cb.total_size() <= MAX_INLINE_COINBASE => {
                            let len = cb.total_size();
                            coinbase_bytes[..len].copy_from_slice(&rest[..len]);
                            len as u16
                        }
                        _ => 0,
                    };

                    let price_bits = if prices[i].is_nan() {
                        f64::NAN.to_bits()
                    } else {
                        (*Dollars::from(prices[i])).to_bits()
                    };

                    let (has_pool, pool_slug, pool_block_number) = if pools_available {
                        (
                            1u8,
                            u8::from(pool_slugs[i]),
                            u32::try_from(pool_block_numbers[i])
                                .map_err(|_| Error::Internal("Pool block number overflow"))?,
                        )
                    } else {
                        (0u8, 0u8, 0u32)
                    };

                    let header: [u8; 80] = raw_header.try_into().unwrap();
                    rows.push(BlockV1Row {
                        difficulty_bits: (*difficulties[i]).to_bits(),
                        segwit_size: u64::from(*segwit_sizes[i]),
                        segwit_weight: u64::from(segwit_weights[i]),
                        total_fees: u64::from(fee_sats[i]),
                        reward: u64::from(coinbase_sats[i]),
                        total_inputs,
                        total_outputs,
                        utxo_set_size: *utxo_set_sizes[i],
                        total_input_amt: u64::from(input_volumes[i]),
                        price_bits,
                        fee_range: [
                            fr_min[i].milli(),
                            fr_p10[i].milli(),
                            fr_p25[i].milli(),
                            fr_med[i].milli(),
                            fr_p75[i].milli(),
                            fr_p90[i].milli(),
                            fr_max[i].milli(),
                        ],
                        fee_percentiles: [
                            u64::from(fa_min[i]),
                            u64::from(fa_p10[i]),
                            u64::from(fa_p25[i]),
                            u64::from(fa_med[i]),
                            u64::from(fa_p75[i]),
                            u64::from(fa_p90[i]),
                            u64::from(fa_max[i]),
                        ],
                        tx_count,
                        size: *sizes[i],
                        weight: u32::from(weights[i]),
                        timestamp: *timestamps[i],
                        median_time: *median_times[i],
                        segwit_txs: u32::from(*segwit_txs[i]),
                        pool_block_number,
                        coinbase_len,
                        pool_slug,
                        has_pool,
                        varint_len,
                        header,
                        blockhash,
                        coinbase_bytes,
                    });
                }

                Ok(rows)
            },
            |rows| {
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
