use std::{io::Read, sync::Arc};

use crate::{ReadPin, check_bound};
use bitcoin::{
    consensus::{Decodable, encode::VarInt},
    io::FromStd,
};
use bitview_plugin_blocks_v1::{BlockV1Row, START_BYTES};
use bitview_plugin_pools::pools;
use bitview_primitives::{Bytes32, Difficulty, Lengths, PoolSlug};
use bitview_types::{BlockExtras, BlockHeader, BlockInfo, BlockInfoV1, BlockPool};
use brk_types::{
    BlkPosition, BlockHash, Cents, CheckedSub, Dollars, FeeRate, Height, Hex, Sats, Timestamp,
    TxIndex, Weight, Weight32,
};
use vecdb::{ReadableVec, VecIndex, VecValue};

use super::{
    AdjacentRows, StaleBlocks,
    coinbase::Coinbase,
    header::{HEADER_SIZE, stored_header},
};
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
            let height = Height::from(columns.heights[i]);
            let header =
                self.decode_header(height, columns.positions[i], &raw_headers[i], &id)?;
            blocks.push(columns.info(i, id, header, columns.tx_counts[i]));
        }
        Ok(blocks)
    }
    /// Capture the rows of strictly ascending `heights` under one pin; the returned builder uses
    /// only them and immutable block files.
    pub(super) fn capture_blocks_v1_heights(
        &self,
        heights: Vec<usize>,
        pin: &ReadPin,
        stale: Arc<StaleBlocks>,
        audits: Vec<Option<brk_mempool::audit::Summary>>,
    ) -> Result<impl FnOnce() -> Result<Vec<BlockInfoV1>> + '_> {
        let count = heights.len();
        debug_assert!(heights.last().is_none_or(|&h| h < pin.lengths().height.to_usize()));
        let stored = &self.plugins().blocks_v1.rows;
        stored.prefetch_all_at(&heights);
        let rows = read_heights(stored, &heights, is_contiguous(&heights));
        if rows.len() != count {
            return Err(Error::Internal("Incomplete block v1 row data"));
        }
        let has_pools = bitview_plugin_pools::STORAGE.available();

        Ok(move || {
            // The blocks whose coinbase runs past the row's bytes, from their files.
            let coinbase_end = |row: &BlockV1Row| {
                HEADER_SIZE + VarInt::from(row.tx_count).size() + row.coinbase_size as usize
            };
            let long: Vec<_> = rows
                .iter()
                .map(|row| (BlkPosition::from(row.position), coinbase_end(row)))
                .filter(|&(_, size)| size > START_BYTES)
                .collect();
            let mut long = self.reader().read_raw_batch(&long)?;
            let mut blocks = Vec::with_capacity(count);

            for i in (0..count).rev() {
                let row = &rows[i];
                let height = Height::from(heights[i]);
                let tx_count = row.tx_count;
                let (raw_header, mut rest) = row.start.split_at(HEADER_SIZE);
                let (id, header) = stored_header(raw_header)?;
                let whole;
                if coinbase_end(row) > START_BYTES {
                    whole = long.pop().data()?;
                    let (header, after) = whole.split_at(HEADER_SIZE);
                    let position = BlkPosition::from(row.position);
                    self.reader().verify_header(height, position, header, &id)?;
                    rest = after;
                }
                let varint_len = Self::read_block_tx_count(&mut rest, tx_count)?;
                let Coinbase {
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
                } = Coinbase::parse_prefix(rest)
                    .ok_or(Error::Internal("Failed to decode coinbase transaction"))?;

                let info = BlockInfo {
                    id,
                    height,
                    version: header.version,
                    timestamp: Timestamp::from(row.timestamp),
                    bits: header.bits,
                    nonce: header.nonce,
                    difficulty: row.difficulty,
                    merkle_root: header.merkle_root,
                    tx_count,
                    size: u64::from(row.size),
                    weight: Weight::from(u64::from(row.weight)),
                    previous_block_hash: (height != Height::ZERO)
                        .then_some(header.previous_block_hash),
                    median_time: Timestamp::from(row.median_time),
                };
                let (weight, size) = (info.weight, info.size);
                let total_fees = Sats::from(row.total_fees);
                let fee_range = row.fee_range.map(FeeRate::from_milli);
                let fee_percentiles = row.fee_percentiles.map(Sats::from);
                // Bitcoin Core's average fee rate (`getblockstats`): fees over the fee-paying
                // transactions' weight, without the header, the transaction count and the coinbase.
                let fee_paying_weight = u64::from(weight)
                    .saturating_sub(4 * (HEADER_SIZE + varint_len) as u64)
                    .saturating_sub(u64::from(coinbase_weight));
                let non_coinbase = u64::from(tx_count - 1);

                let non_coinbase_size =
                    (size as usize).saturating_sub(HEADER_SIZE + varint_len + coinbase_total_size);

                let pool = has_pools.then(|| {
                    let slug = PoolSlug::from(row.pool_slug as u8);
                    let pool = pools().get(slug);
                    BlockPool {
                        id: pool.mempool_unique_id(),
                        name: pool.name.to_string(),
                        slug,
                        block_number: u64::from(row.pool_block_number),
                        miner_names: if slug == PoolSlug::Ocean {
                            Coinbase::datum_miner_names(&scriptsig_bytes)
                        } else {
                            None
                        },
                    }
                });

                let total_input_amt = Sats::from(row.total_input_amt);
                // Non-coinbase output value: input value minus fees.
                let total_output_amt = total_input_amt
                    .checked_sub(total_fees)
                    .ok_or(Error::Internal("Block fees exceed input volume"))?;

                let extras = BlockExtras {
                    total_fees,
                    median_fee: fee_range[3],
                    fee_range,
                    reward: Sats::from(row.reward),
                    pool,
                    avg_fee: Sats::from(row.total_fees.checked_div(non_coinbase).unwrap_or(0)),
                    avg_fee_rate: mempool_fee_rate(FeeRate::from(
                        row.total_fees as f64 * 4.0 / fee_paying_weight as f64,
                    )),
                    coinbase_raw,
                    coinbase_address,
                    coinbase_addresses,
                    coinbase_signature,
                    coinbase_signature_ascii,
                    avg_tx_size: (non_coinbase_size as f64 / tx_count as f64 * 100.0).round()
                        / 100.0,
                    total_inputs: row.total_inputs,
                    total_outputs: row.total_outputs,
                    total_output_amt,
                    median_fee_amt: fee_percentiles[3],
                    fee_percentiles,
                    segwit_total_txs: u32::from(row.segwit_txs),
                    segwit_total_size: u64::from(row.segwit_size),
                    segwit_total_weight: Weight::from(u64::from(row.segwit_weight)),
                    header: Hex::from(raw_header),
                    utxo_set_change: row.total_outputs as i64 - row.total_inputs as i64,
                    utxo_set_size: row.utxo_set_size,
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
                    price: (row.price_cents != *Cents::NAN)
                        .then(|| Dollars::from(Cents::from(row.price_cents))),
                };

                let mut row = BlockInfoV1 {
                    info,
                    stale: false,
                    extras,
                };
                overlay_block_v1(&mut row, &stale, audits[i]);
                blocks.push(row);
            }

            Ok(blocks)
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
