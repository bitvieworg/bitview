use std::{io::Read, sync::Arc};

use crate::{ReadPin, check_bound};
use bitcoin::{
    BlockHash as BitcoinBlockHash,
    consensus::{Decodable, encode::VarInt},
    hashes::Hash,
    io::FromStd,
};
use bitview_plugin_blocks_v1::BlockV1Row;
use bitview_plugin_pools::pools;
use bitview_primitives::{Bytes32, Count, Count16, Difficulty, Lengths, PoolSlug, Pools};
use bitview_types::{BlockExtras, BlockHeader, BlockInfo, BlockInfoV1, BlockPool};
use brk_types::{
    BlkPosition, BlockHash, Cents, CheckedSub, Dollars, FeeRate, Height, Hex, Sats, Timestamp,
    TxIndex, Weight, Weight32,
};
use vecdb::{AnyVec, ReadableVec, VecIndex, VecValue};

use super::{AdjacentRows, StaleBlocks, coinbase::Coinbase, header::HEADER_SIZE};
use crate::{Error, OptionData, Query, Result, api::mempool_fee_rate};

/// Reads strictly ascending `rows`: uses the contiguous range path when every row is consecutive
/// (`v1_blocks_height`), falling back to `read_sorted_at` for sparse sets (`pool_blocks`).
#[inline]
fn read_heights<I: VecIndex, T: VecValue>(
    vec: &impl ReadableVec<I, T>,
    rows: &[usize],
    contiguous: bool,
) -> Vec<T> {
    if rows.is_empty() {
        Vec::new()
    } else if contiguous {
        vec.collect_range_at(rows[0], rows[rows.len() - 1] + 1)
    } else {
        vec.read_sorted_at(rows)
    }
}

#[inline]
fn is_contiguous(rows: &[usize]) -> bool {
    rows.len() <= 1 || rows[rows.len() - 1] - rows[0] + 1 == rows.len()
}

/// Covers the 80-byte block header, transaction-count varint, and typical coinbase transaction;
/// larger coinbases re-read a growing prefix, up to the block's size.
const HEADER_AND_COINBASE_BYTES: usize = 1024;

/// Applies per-request mutable overlays (stale-block orphans and block audit summary) onto a
/// built V1 block row.
fn overlay_block_v1(
    row: &mut BlockInfoV1,
    stale: &StaleBlocks,
    audit: Option<brk_mempool::audit::Summary>,
) {
    let id = row.info.id;
    // Until the list's next read, a reorg can leave a row's own block on it.
    row.extras.orphans = stale
        .at(row.info.height)
        .iter()
        .filter(|orphan| orphan.hash != id)
        .cloned()
        .collect();
    row.extras.match_rate = audit.map(|s| s.match_percent());
    row.extras.expected_fees = audit.map(|s| s.expected_fees);
    row.extras.expected_weight = audit.map(|s| s.expected_weight);
    row.extras.similarity = audit.map(|s| s.similarity);
}

#[inline]
fn decode_fee_rate(raw: u64) -> FeeRate {
    if raw == u64::MAX {
        FeeRate::from(f64::NAN)
    } else {
        FeeRate::from_milli(raw)
    }
}

/// Reads an oversized coinbase from `.blk` by growing the prefix up to the block's full size,
/// checking the block header against `expected_hash` before trusting the bytes.
fn read_overflow_coinbase(
    reader: &brk_reader::Reader,
    position: BlkPosition,
    block_size: usize,
    varint_len: usize,
    expected_hash: &BlockHash,
) -> Result<Coinbase> {
    let mut cap = (HEADER_AND_COINBASE_BYTES * 16).min(block_size);
    loop {
        let full = reader.read_raw_bytes(position, cap)?;
        let Some(raw_header) = full.get(..HEADER_SIZE) else {
            return Err(Error::Internal("Failed to read block header"));
        };
        Query::verify_header(raw_header, expected_hash)?;
        if let Some(slice) = full.get(HEADER_SIZE + varint_len..)
            && let Some(coinbase) = Coinbase::parse_prefix(slice)
        {
            return Ok(coinbase);
        }
        if cap >= block_size {
            return Err(Error::Internal("Failed to decode coinbase transaction"));
        }
        cap = (cap * 4).min(block_size);
    }
}

struct BlockV1Data<'a> {
    info: BlockInfo,
    raw_header: &'a [u8],
    varint_len: usize,
    coinbase: Coinbase,
    total_fees: Sats,
    reward: Sats,
    total_inputs: u64,
    total_outputs: u64,
    utxo_set_size: u64,
    total_input_amt: Sats,
    fee_range: [FeeRate; 7],
    fee_percentiles: [Sats; 7],
    segwit_total_txs: u32,
    segwit_total_size: u64,
    segwit_total_weight: Weight,
    pool: Option<(PoolSlug, u64)>,
    price: Option<Dollars>,
}

/// Assembles one `BlockInfoV1` from pre-captured immutable fields and applies per-request overlays.
fn assemble_block_v1(
    data: BlockV1Data<'_>,
    all_pools: &Pools,
    stale: &StaleBlocks,
    audit: Option<brk_mempool::audit::Summary>,
) -> Result<BlockInfoV1> {
    let BlockV1Data {
        info,
        raw_header,
        varint_len,
        coinbase:
            Coinbase {
                raw_hex: coinbase_raw,
                primary_address: coinbase_address,
                addresses: coinbase_addresses,
                payout_asm: coinbase_signature,
                scriptsig_ascii: coinbase_signature_ascii,
                scriptsig_bytes,
                total_size: coinbase_total_size,
                weight: coinbase_weight,
                lock_time: coinbase_lock_time,
                sequence: coinbase_sequence,
            },
        total_fees,
        reward,
        total_inputs,
        total_outputs,
        utxo_set_size,
        total_input_amt,
        fee_range,
        fee_percentiles,
        segwit_total_txs,
        segwit_total_size,
        segwit_total_weight,
        pool,
        price,
    } = data;

    let (weight, size, tx_count) = (info.weight, info.size, info.tx_count);
    let total_fees_u64 = u64::from(total_fees);
    // Bitcoin Core's average fee rate (`getblockstats`): fees over the fee-paying
    // transactions' weight, without the header, the transaction count and the coinbase.
    let fee_paying_weight = u64::from(weight)
        .saturating_sub(4 * (HEADER_SIZE + varint_len) as u64)
        .saturating_sub(u64::from(coinbase_weight));
    let non_coinbase = u64::from(tx_count - 1);
    let non_coinbase_size =
        (size as usize).saturating_sub(HEADER_SIZE + varint_len + coinbase_total_size);

    let pool = pool.map(|(slug, block_number)| {
        let pool = all_pools.get(slug);
        BlockPool {
            id: pool.mempool_unique_id(),
            name: pool.name.to_string(),
            slug,
            block_number,
            miner_names: if slug == PoolSlug::Ocean {
                Coinbase::datum_miner_names(&scriptsig_bytes)
            } else {
                None
            },
        }
    });

    // Non-coinbase output value: input value minus fees.
    let total_output_amt = total_input_amt
        .checked_sub(total_fees)
        .ok_or(Error::Internal("Block fees exceed input volume"))?;

    let fee_range = fee_range.map(mempool_fee_rate);
    let extras = BlockExtras {
        total_fees,
        median_fee: fee_range[3],
        fee_range,
        reward,
        pool,
        avg_fee: Sats::from(total_fees_u64.checked_div(non_coinbase).unwrap_or(0)),
        avg_fee_rate: mempool_fee_rate(FeeRate::from(
            total_fees_u64 as f64 * 4.0 / fee_paying_weight as f64,
        )),
        coinbase_raw,
        coinbase_address,
        coinbase_addresses,
        coinbase_signature,
        coinbase_signature_ascii,
        avg_tx_size: (non_coinbase_size as f64 / tx_count as f64 * 100.0).round() / 100.0,
        total_inputs,
        total_outputs,
        total_output_amt,
        median_fee_amt: fee_percentiles[3],
        fee_percentiles,
        segwit_total_txs,
        segwit_total_size,
        segwit_total_weight,
        header: Hex::from(raw_header),
        utxo_set_change: total_outputs as i64 - total_inputs as i64,
        utxo_set_size,
        total_input_amt,
        // Unrounded, as mempool.space reports it.
        virtual_size: u64::from(weight) as f64 / 4.0,
        coinbase_bip54: Coinbase::bip54(
            info.height,
            info.timestamp,
            coinbase_lock_time,
            coinbase_sequence,
        ),
        first_seen: None,
        orphans: Vec::new(),
        match_rate: None,
        expected_fees: None,
        expected_weight: None,
        similarity: None,
        price,
    };

    let mut row = BlockInfoV1 {
        info,
        stale: false,
        extras,
    };
    overlay_block_v1(&mut row, stale, audit);
    Ok(row)
}

enum CapturedBlocksV1 {
    Rows {
        heights: Vec<usize>,
        rows: Vec<BlockV1Row>,
        /// `(index_in_heights, position, block_size)` for rows whose coinbase exceeded inline storage.
        overflows: Vec<(usize, BlkPosition, u32)>,
    },
    Columns(Box<CapturedColumnsV1>),
}

struct CapturedColumnsV1 {
    columns: BlockColumns,
    blockhashes: Vec<BlockHash>,
    pool_slugs: Vec<PoolSlug>,
    pool_block_numbers: Vec<u64>,
    segwit_txs: Vec<Count16>,
    segwit_sizes: Vec<Bytes32>,
    segwit_weights: Vec<Weight32>,
    fee_sats: Vec<Sats>,
    coinbase_sats: Vec<Sats>,
    input_counts: Vec<Count>,
    output_counts: Vec<Count>,
    utxo_set_sizes: Vec<Count>,
    prices: Vec<Cents>,
    input_volumes: Vec<Sats>,
    fee_ranges: [Vec<FeeRate>; 7],
    fee_percentiles: [Vec<Sats>; 7],
}

impl Query {
    /// The canonical hash at `height` in one published chain view, and whether it lies below
    /// the reorg window.
    pub fn resolve_block_hash(&self, height: Height) -> Result<(BlockHash, bool)> {
        let guard = self.pin_safe_lengths()?;
        let hash = self.block_hash_by_height(height, &guard)?;
        Ok((hash, guard.lengths().is_settled(height)))
    }

    /// Block hash by height within the retained published prefix.
    /// Bounded typed-index read with a semantic
    /// bounds gate (`OutOfRange` for past-tip, `Internal` if the data
    /// is unexpectedly missing inside the gate).
    pub(crate) fn block_hash_by_height(
        &self,
        height: Height,
        guard: &ReadPin,
    ) -> Result<BlockHash> {
        check_bound(guard, height, guard.lengths().height)?;
        if height >= guard.lengths().height {
            return Err(Error::OutOfRange("Block height out of range".into()));
        }
        self.indexer()
            .vecs()
            .blocks
            .blockhash
            .collect_one(height)
            .data()
    }

    /// Build descending-height rows within the caller's protected safe bounds.
    pub(super) fn blocks_range_at(
        &self,
        begin: usize,
        end: usize,
        guard: &ReadPin,
    ) -> Result<Vec<BlockInfo>> {
        let heights: Vec<usize> = (begin..end).collect();
        let tx_rows = AdjacentRows::new(&heights, guard.lengths().height.to_usize());
        BlockColumns::prefetch(self, &heights, &tx_rows);
        self.indexer().vecs().blocks.blockhash.prefetch_all_at(&heights);
        let columns = BlockColumns::capture_heights(self, heights, &tx_rows, guard.lengths())?;
        let blockhashes = self.indexer().vecs().blocks.blockhash.collect_range_at(begin, end);
        if blockhashes.len() != columns.len() {
            return Err(Error::Internal("Incomplete block data"));
        }
        let places: Vec<_> = columns
            .positions
            .iter()
            .map(|&position| (position, HEADER_SIZE))
            .collect();
        let raw_headers = self.reader().read_raw_batch(&places)?;
        let mut blocks = Vec::with_capacity(columns.len());
        for i in (0..columns.len()).rev() {
            let id = blockhashes[i];
            let header = Self::decode_header(&raw_headers[i], &id)?;
            blocks.push(columns.info(i, id, header, columns.tx_counts[i]));
        }
        Ok(blocks)
    }
    /// Capture every column for strictly ascending `heights` under one pin. Reads the
    /// pre-materialized `blocks_v1` row store (one `LZ4Vec` file, plus `.blk` only for rare
    /// oversized coinbases) when populated, falling back to the columnar read otherwise; the
    /// returned builder uses only owned values and immutable block files.
    pub(super) fn capture_blocks_v1_heights(
        &self,
        heights: Vec<usize>,
        pin: &ReadPin,
        stale: Arc<StaleBlocks>,
        audits: Vec<Option<brk_mempool::audit::Summary>>,
    ) -> Result<impl FnOnce() -> Result<Vec<BlockInfoV1>> + '_> {
        let count = heights.len();
        let indexer = self.indexer();
        let plugins = self.plugins();
        let reader = self.reader();
        let all_pools = pools();

        let needed = heights.last().map_or(0, |&h| h + 1);
        let captured = if count == 0 {
            CapturedBlocksV1::Rows {
                heights,
                rows: Vec::new(),
                overflows: Vec::new(),
            }
        } else if bitview_plugin_blocks_v1::STORAGE.available()
            && plugins.blocks_v1.rows.len() >= needed
        {
            let contiguous = is_contiguous(&heights);
            plugins.blocks_v1.rows.prefetch_all_at(&heights);
            let rows = read_heights(&plugins.blocks_v1.rows, &heights, contiguous);
            if rows.len() != count {
                return Err(Error::Internal("Incomplete block v1 row data"));
            }
            let overflow_indices: Vec<usize> = rows
                .iter()
                .enumerate()
                .filter_map(|(i, row)| (row.coinbase_len == 0).then_some(i))
                .collect();
            let overflows = if overflow_indices.is_empty() {
                Vec::new()
            } else {
                let overflow_heights: Vec<usize> =
                    overflow_indices.iter().map(|&i| heights[i]).collect();
                let ov_contiguous = is_contiguous(&overflow_heights);
                let blocks_vecs = &indexer.vecs().blocks;
                blocks_vecs.position.prefetch_all_at(&overflow_heights);
                blocks_vecs.size.prefetch_all_at(&overflow_heights);
                let positions =
                    read_heights(&blocks_vecs.position, &overflow_heights, ov_contiguous);
                let sizes = read_heights(&*blocks_vecs.size, &overflow_heights, ov_contiguous);
                if positions.len() != overflow_indices.len() || sizes.len() != overflow_indices.len()
                {
                    return Err(Error::Internal("Incomplete block overflow data"));
                }
                overflow_indices
                    .into_iter()
                    .zip(positions.into_iter().zip(sizes))
                    .map(|(i, (pos, size))| (i, pos, *size))
                    .collect()
            };
            CapturedBlocksV1::Rows {
                heights,
                rows,
                overflows,
            }
        } else {
            let tx_rows = AdjacentRows::new(&heights, pin.lengths().height.to_usize());
            let blocks_vecs = &indexer.vecs().blocks;
            BlockColumns::prefetch(self, &heights, &tx_rows);
            blocks_vecs.blockhash.prefetch_all_at(&heights);
            if bitview_plugin_pools::STORAGE.available() {
                plugins.pools.block_pool.prefetch_all_at(&heights);
            }
            blocks_vecs.segwit_tx_count.prefetch_all_at(&heights);
            blocks_vecs.segwit_tx_size.prefetch_all_at(&heights);
            blocks_vecs.segwit_tx_weight.prefetch_all_at(&heights);
            plugins.mining.rewards.fees.block.sats.prefetch_all_at(&heights);
            plugins.mining.rewards.coinbase.block.sats.prefetch_all_at(&heights);
            plugins.inputs.count.block.prefetch_all_at(&heights);
            plugins.outputs.count.block.prefetch_all_at(&heights);
            plugins.utxo_set.count.height.prefetch_all_at(&heights);
            plugins.price.spot.cents.height.prefetch_all_at(&heights);
            plugins.transactions.transfer_volume.block.sats.prefetch_all_at(&heights);
            plugins
                .transactions
                .fees
                .effective_fee_rate
                .distribution
                .map_with_suffix(|_, v| v.height.prefetch_all_at(&heights));
            plugins
                .transactions
                .fees
                .fee
                .distribution
                .map_with_suffix(|_, v| v.height.prefetch_all_at(&heights));

            let columns = BlockColumns::capture_heights(self, heights, &tx_rows, pin.lengths())?;
            let heights = &columns.heights;
            let contiguous = is_contiguous(heights);
            let blockhashes = read_heights(&indexer.vecs().blocks.blockhash, heights, contiguous);
            let pool_slugs = if bitview_plugin_pools::STORAGE.available() {
                let slugs = read_heights(&plugins.pools.block_pool, heights, contiguous);
                if slugs.len() != count {
                    return Err(Error::Internal("Incomplete block pool data"));
                }
                slugs
            } else {
                Vec::new()
            };
            let pool_block_numbers = plugins.pools.heights.block_numbers_at(&pool_slugs, heights);

            let segwit_txs =
                read_heights(&*indexer.vecs().blocks.segwit_tx_count, heights, contiguous);
            let segwit_sizes =
                read_heights(&*indexer.vecs().blocks.segwit_tx_size, heights, contiguous);
            let segwit_weights =
                read_heights(&*indexer.vecs().blocks.segwit_tx_weight, heights, contiguous);

            let fee_sats =
                read_heights(&plugins.mining.rewards.fees.block.sats.height, heights, contiguous);
            let coinbase_sats = read_heights(
                &plugins.mining.rewards.coinbase.block.sats.height,
                heights,
                contiguous,
            );
            let input_counts = read_heights(&plugins.inputs.count.block.height, heights, contiguous);
            let output_counts =
                read_heights(&plugins.outputs.count.block.height, heights, contiguous);
            let utxo_set_sizes = read_heights(&plugins.utxo_set.count.height, heights, contiguous);
            let prices = read_heights(&plugins.price.spot.cents.height, heights, contiguous);
            let input_volumes = read_heights(
                &plugins.transactions.transfer_volume.block.sats.height,
                heights,
                contiguous,
            );

            // Effective fee rates: CPFP-adjusted.
            let fr = plugins
                .transactions
                .fees
                .effective_fee_rate
                .distribution
                .map_with_suffix(|_, v| read_heights(&v.height, heights, contiguous));
            // Fee amounts, in sats.
            let fa = plugins
                .transactions
                .fees
                .fee
                .distribution
                .map_with_suffix(|_, v| read_heights(&v.height, heights, contiguous));

            let fee_ranges = [fr.min, fr.p10, fr.p25, fr.median, fr.p75, fr.p90, fr.max];
            let fee_percentiles = [fa.min, fa.p10, fa.p25, fa.median, fa.p75, fa.p90, fa.max];

            if [
                blockhashes.len(),
                segwit_txs.len(),
                segwit_sizes.len(),
                segwit_weights.len(),
                fee_sats.len(),
                coinbase_sats.len(),
                input_counts.len(),
                output_counts.len(),
                utxo_set_sizes.len(),
                input_volumes.len(),
                prices.len(),
            ]
            .into_iter()
            .chain(fee_ranges.iter().map(Vec::len))
            .chain(fee_percentiles.iter().map(Vec::len))
            .any(|len| len != count)
            {
                return Err(Error::Internal("Incomplete extended block data"));
            }

            CapturedBlocksV1::Columns(Box::new(CapturedColumnsV1 {
                columns,
                blockhashes,
                pool_slugs,
                pool_block_numbers,
                segwit_txs,
                segwit_sizes,
                segwit_weights,
                fee_sats,
                coinbase_sats,
                input_counts,
                output_counts,
                utxo_set_sizes,
                prices,
                input_volumes,
                fee_ranges,
                fee_percentiles,
            }))
        };

        Ok(move || match captured {
            CapturedBlocksV1::Rows {
                heights,
                rows,
                overflows,
            } => {
                let overflow_prefixes = if overflows.is_empty() {
                    None
                } else {
                    let positions: Vec<_> = overflows.iter().map(|&(_, pos, _)| pos).collect();
                    Some(reader.read_raw_prefix_batch(&positions, HEADER_AND_COINBASE_BYTES * 4)?)
                };
                let mut blocks = Vec::with_capacity(count);
                let mut next_overflow = overflows.len();
                for i in (0..count).rev() {
                    let row = &rows[i];
                    let id = BlockHash::from(BitcoinBlockHash::from_byte_array(row.blockhash));
                    let header = Self::decode_header(&row.header, &id)?;
                    let height = Height::from(heights[i]);
                    let info = BlockInfo {
                        id,
                        height,
                        version: header.version,
                        timestamp: Timestamp::from(row.timestamp),
                        bits: header.bits,
                        nonce: header.nonce,
                        difficulty: f64::from_bits(row.difficulty_bits),
                        merkle_root: header.merkle_root,
                        tx_count: row.tx_count,
                        size: u64::from(row.size),
                        weight: Weight::from(u64::from(row.weight)),
                        previous_block_hash: (height != Height::ZERO)
                            .then_some(header.previous_block_hash),
                        median_time: Timestamp::from(row.median_time),
                    };
                    let varint_len = usize::from(row.varint_len);
                    let coinbase = if row.coinbase_len > 0 {
                        Coinbase::parse_prefix(&row.coinbase_bytes[..usize::from(row.coinbase_len)])
                            .ok_or(Error::Internal(
                                "Failed to decode inline coinbase transaction",
                            ))?
                    } else {
                        next_overflow = next_overflow
                            .checked_sub(1)
                            .ok_or(Error::Internal("Missing overflow block position"))?;
                        let (ov_idx, pos, block_size) = overflows[next_overflow];
                        debug_assert_eq!(ov_idx, i);
                        let pref = overflow_prefixes
                            .as_ref()
                            .expect("overflow prefixes fetched")
                            .get(next_overflow);
                        let Some(raw_header) = pref.get(..HEADER_SIZE) else {
                            return Err(Error::Internal("Failed to read block header"));
                        };
                        Self::verify_header(raw_header, &id)?;
                        match pref
                            .get(HEADER_SIZE + varint_len..)
                            .and_then(Coinbase::parse_prefix)
                        {
                            Some(coinbase) => coinbase,
                            None => read_overflow_coinbase(
                                reader,
                                pos,
                                block_size as usize,
                                varint_len,
                                &id,
                            )?,
                        }
                    };
                    let price_f64 = f64::from_bits(row.price_bits);
                    let pool = (row.has_pool != 0).then(|| {
                        (
                            PoolSlug::from(row.pool_slug),
                            u64::from(row.pool_block_number),
                        )
                    });
                    blocks.push(assemble_block_v1(
                        BlockV1Data {
                            info,
                            raw_header: &row.header,
                            varint_len,
                            coinbase,
                            total_fees: Sats::from(row.total_fees),
                            reward: Sats::from(row.reward),
                            total_inputs: row.total_inputs,
                            total_outputs: row.total_outputs,
                            utxo_set_size: row.utxo_set_size,
                            total_input_amt: Sats::from(row.total_input_amt),
                            fee_range: row.fee_range.map(decode_fee_rate),
                            fee_percentiles: row.fee_percentiles.map(Sats::from),
                            segwit_total_txs: row.segwit_txs,
                            segwit_total_size: row.segwit_size,
                            segwit_total_weight: Weight::from(row.segwit_weight),
                            pool,
                            price: (!price_f64.is_nan()).then(|| Dollars::from(price_f64)),
                        },
                        all_pools,
                        &stale,
                        audits[i],
                    )?);
                }
                Ok(blocks)
            }
            CapturedBlocksV1::Columns(captured) => {
                let CapturedColumnsV1 {
                    columns,
                    blockhashes,
                    pool_slugs,
                    pool_block_numbers,
                    segwit_txs,
                    segwit_sizes,
                    segwit_weights,
                    fee_sats,
                    coinbase_sats,
                    input_counts,
                    output_counts,
                    utxo_set_sizes,
                    prices,
                    input_volumes,
                    fee_ranges,
                    fee_percentiles,
                } = *captured;

                let prefixes =
                    reader.read_raw_prefix_batch(&columns.positions, HEADER_AND_COINBASE_BYTES)?;
                let mut blocks = Vec::with_capacity(count);

                for i in (0..count).rev() {
                    let tx_count = columns.tx_counts[i];
                    let Some((raw_header, mut rest)) =
                        prefixes.get(i).split_at_checked(HEADER_SIZE)
                    else {
                        return Err(Error::Internal("Failed to read block header"));
                    };
                    let id = blockhashes[i];
                    let header = Self::decode_header(raw_header, &id)?;
                    let varint_len = Self::read_block_tx_count(&mut rest, tx_count)?;
                    let coinbase = match Coinbase::parse_prefix(rest) {
                        Some(coinbase) => coinbase,
                        None => read_overflow_coinbase(
                            reader,
                            columns.positions[i],
                            *columns.sizes[i] as usize,
                            varint_len,
                            &id,
                        )?,
                    };
                    let info = columns.info(i, id, header, tx_count);
                    let pool = pool_slugs
                        .get(i)
                        .map(|&slug| (slug, pool_block_numbers[i]));
                    blocks.push(assemble_block_v1(
                        BlockV1Data {
                            info,
                            raw_header,
                            varint_len,
                            coinbase,
                            total_fees: fee_sats[i],
                            reward: coinbase_sats[i],
                            total_inputs: *input_counts[i],
                            total_outputs: *output_counts[i],
                            utxo_set_size: *utxo_set_sizes[i],
                            total_input_amt: input_volumes[i],
                            fee_range: std::array::from_fn(|k| fee_ranges[k][i]),
                            fee_percentiles: std::array::from_fn(|k| fee_percentiles[k][i]),
                            segwit_total_txs: u32::from(*segwit_txs[i]),
                            segwit_total_size: u64::from(*segwit_sizes[i]),
                            segwit_total_weight: segwit_weights[i].into(),
                            pool,
                            price: (!prices[i].is_nan()).then(|| Dollars::from(prices[i])),
                        },
                        all_pools,
                        &stale,
                        audits[i],
                    )?);
                }

                Ok(blocks)
            }
        })
    }
    /// The half-open window of `count` heights ending at the requested height (default the
    /// safe tip), clamped to the published `height_len` (zero for no blocks): a window past the
    /// tip keeps only its published part.
    pub(crate) fn resolve_block_range(
        start_height: Option<Height>,
        count: u32,
        height_len: Height,
    ) -> (usize, usize) {
        let height_len = height_len.to_usize();
        let end = start_height.map_or(height_len, |height| height.to_usize().saturating_add(1));
        let begin = end.saturating_sub(count as usize).min(height_len);
        (begin, end.min(height_len))
    }
    pub(crate) fn block_tx_count(first: TxIndex, next: TxIndex, limit: TxIndex) -> Result<u32> {
        (*next)
            .checked_sub(*first)
            .filter(|&count| count != 0 && next <= limit)
            .ok_or(Error::Internal("Invalid block transaction range"))
    }
    /// Validate the on-disk count before interpreting the following coinbase.
    pub(crate) fn read_block_tx_count(reader: impl Read, expected: u32) -> Result<usize> {
        let count = VarInt::consensus_decode(&mut FromStd::new(reader))
            .map_err(|_| Error::Internal("Failed to decode block transaction count"))?;
        if count.0 != u64::from(expected) {
            return Err(Error::Internal(
                "Block transaction count differs from index",
            ));
        }
        Ok(count.size())
    }
}

/// The columns of blocks at strictly ascending `heights`, captured complete under one pin.
struct BlockColumns {
    heights: Vec<usize>,
    difficulties: Vec<Difficulty>,
    sizes: Vec<Bytes32>,
    weights: Vec<Weight32>,
    positions: Vec<BlkPosition>,
    tx_counts: Vec<u32>,
    timestamps: Vec<Timestamp>,
    median_times: Vec<Timestamp>,
}

impl BlockColumns {
    fn prefetch(query: &Query, heights: &[usize], tx_rows: &AdjacentRows) {
        if heights.is_empty() {
            return;
        }
        let vecs = query.indexer().vecs();
        let blocks = &vecs.blocks;
        blocks.difficulty.prefetch_all_at(heights);
        blocks.size.prefetch_all_at(heights);
        blocks.weight.prefetch_all_at(heights);
        blocks.position.prefetch_all_at(heights);
        vecs.transactions
            .first_tx_index
            .prefetch_all_at(tx_rows.as_slice());
        blocks.timestamp.prefetch_all_at(heights);
        blocks.median_time.prefetch_all_at(heights);
    }

    /// Blocks at strictly ascending `heights` within the published heights of `safe`. Callers
    /// issue [`Self::prefetch`] alongside any other columns they read.
    fn capture_heights(
        query: &Query,
        heights: Vec<usize>,
        tx_rows: &AdjacentRows,
        safe: Lengths,
    ) -> Result<Self> {
        let height_len = safe.height.to_usize();
        debug_assert!(heights.windows(2).all(|w| w[0] < w[1]));
        debug_assert!(heights.last().is_none_or(|&h| h < height_len));
        let count = heights.len();
        let contiguous = is_contiguous(&heights);
        let tx_slice = tx_rows.as_slice();
        let tx_contiguous = is_contiguous(tx_slice);
        let vecs = query.indexer().vecs();
        let blocks = &vecs.blocks;
        let difficulties = read_heights(&blocks.difficulty, &heights, contiguous);
        let sizes = read_heights(&*blocks.size, &heights, contiguous);
        let weights = read_heights(&*blocks.weight, &heights, contiguous);
        let positions = read_heights(&blocks.position, &heights, contiguous);
        let first_tx_indexes = read_heights(&vecs.transactions.first_tx_index, tx_slice, tx_contiguous);
        let timestamps = read_heights(&blocks.timestamp, &heights, contiguous);
        let median_times = read_heights(&blocks.median_time, &heights, contiguous);

        // The published bounds cover these columns; validate returned lengths
        // before indexing so incomplete local data cannot produce partial rows.
        if [
            difficulties.len(),
            sizes.len(),
            weights.len(),
            positions.len(),
            timestamps.len(),
            median_times.len(),
        ]
        .into_iter()
        .any(|len| len != count)
            || first_tx_indexes.len() != tx_rows.as_slice().len()
        {
            return Err(Error::Internal("Incomplete block data"));
        }

        let tx_counts = tx_rows
            .spans(&heights, &first_tx_indexes, safe.tx_index)
            .map(|(first, next)| Query::block_tx_count(first, next, safe.tx_index))
            .collect::<Result<Vec<_>>>()?;

        Ok(Self {
            heights,
            difficulties,
            sizes,
            weights,
            positions,
            tx_counts,
            timestamps,
            median_times,
        })
    }

    fn len(&self) -> usize {
        self.heights.len()
    }

    /// Row `i` with its verified header.
    fn info(&self, i: usize, id: BlockHash, header: BlockHeader, tx_count: u32) -> BlockInfo {
        let height = Height::from(self.heights[i]);
        BlockInfo {
            id,
            height,
            version: header.version,
            timestamp: self.timestamps[i],
            bits: header.bits,
            nonce: header.nonce,
            difficulty: *self.difficulties[i],
            merkle_root: header.merkle_root,
            tx_count,
            size: u64::from(*self.sizes[i]),
            weight: self.weights[i].into(),
            previous_block_hash: (height != Height::ZERO).then_some(header.previous_block_hash),
            median_time: self.median_times[i],
        }
    }
}
