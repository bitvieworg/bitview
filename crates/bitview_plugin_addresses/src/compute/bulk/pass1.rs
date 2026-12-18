use std::{fs::File, io, ops::ControlFlow, path::Path, time::Instant};

use bitview_distribution::readers::{BatchColumns, BlockBounds, ColumnReaders, index_range};
use bitview_primitives::{AddrTypeId, ByAddrType, Count, TypeIndex};
use brk_error::Result;
use brk_types::{OutputType, TxIndex};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use tracing::info;
use vecdb::{AnyVec, ReadableVec};

use crate::{
    block::{ExposedLookup, NONE_YET, Outflow, TxCounts, for_each_addr_in_block},
    compute::ReplayEnv,
};

use super::{
    deltas::SpoolWriter,
    spool::{LOCAL_MASK, PART_BITS, PART_LEN, encode_block, encode_recv, encode_spend},
};

const PART_FLUSH_THRESHOLD: usize = 64 * 1024;

const SPENT_SHARDS: usize = 16;
const SPENT_SHARD_MASK: usize = SPENT_SHARDS - 1;
const SPENT_SHARD_SHIFT: u32 = 4;

const fn hashed_type_idx(ot: OutputType) -> Option<usize> {
    match ot {
        OutputType::P2PKH => Some(0),
        OutputType::P2SH => Some(1),
        OutputType::P2WPKH => Some(2),
        OutputType::P2WSH => Some(3),
        _ => None,
    }
}

fn hashed_key(hashed_idx: usize, type_index: u32) -> u64 {
    ((hashed_idx as u64) << 32) | u64::from(type_index)
}

/// 16-way sharded 1-bit-per-address tracker recording whether each hashed (`P2PKH`/`P2SH`/
/// `P2WPKH`/`P2WSH`) address has spent in or before the current batch (~178 MiB on mainnet).
/// Sharding by `type_index & 15` lets all 16 shards update in parallel with zero atomics.
struct HashedSpentBits {
    shards: [[Vec<u64>; 4]; SPENT_SHARDS],
}

impl HashedSpentBits {
    fn new(totals: &ByAddrType<usize>) -> Self {
        let counts = [totals.p2pkh, totals.p2sh, totals.p2wpkh, totals.p2wsh];
        let shards = std::array::from_fn(|_| {
            std::array::from_fn(|h| {
                let shard_addrs = counts[h].div_ceil(SPENT_SHARDS);
                vec![0u64; shard_addrs.div_ceil(64)]
            })
        });
        Self { shards }
    }

    fn get_raw(&self, shard: usize, hashed_idx: usize, bit: usize) -> bool {
        (self.shards[shard][hashed_idx][bit >> 6] >> (bit & 63)) & 1 != 0
    }
}

struct Pass1ExposedLookup<'a> {
    spent: &'a HashedSpentBits,
    batch_first_spend: &'a [FxHashMap<u64, TxIndex>; SPENT_SHARDS],
}

impl ExposedLookup for Pass1ExposedLookup<'_> {
    fn exposing_tx(&self, output_type: OutputType, type_index: TypeIndex) -> Option<TxIndex> {
        let h = hashed_type_idx(output_type)?;
        let raw = u32::from(type_index);
        let idx = raw as usize;
        let shard = idx & SPENT_SHARD_MASK;
        if !self.spent.get_raw(shard, h, idx >> SPENT_SHARD_SHIFT) {
            return Some(NONE_YET);
        }
        self.batch_first_spend[shard]
            .get(&hashed_key(h, raw))
            .copied()
    }
}

/// Unlinked `F_NOCACHE` temporary files holding chronological event streams per address partition
/// (~50–70 GB transient on mainnet, unlinked automatically on drop/exit).
pub(super) struct PartitionSpools {
    files: Vec<Option<File>>,
}

impl PartitionSpools {
    pub(super) fn take_file(&mut self, part_id: usize) -> File {
        self.files[part_id]
            .take()
            .expect("partition spool already consumed")
    }
}

struct PartitionWriterSet {
    writers: Vec<SpoolWriter>,
}

impl PartitionWriterSet {
    fn new(dir: &Path, total_parts: usize) -> Result<Self> {
        let mut writers = Vec::with_capacity(total_parts);
        for part in 0..total_parts {
            let writer = SpoolWriter::new(dir).map_err(|err| {
                io::Error::new(
                    err.kind(),
                    format!(
                        "create bulk partition spool {part} in {}: {err}",
                        dir.display()
                    ),
                )
            })?;
            writers.push(writer);
        }
        Ok(Self { writers })
    }

    fn append_batch(&mut self, blocks: &[BlockEncoded<'_>]) -> io::Result<()> {
        let mut any_dirty = false;
        for block in blocks {
            for &(part_id, start, end) in &block.part_slices {
                let writer = &mut self.writers[part_id as usize];
                writer
                    .buf
                    .extend_from_slice(&block.bytes[start as usize..end as usize]);
                if writer.buf.len() >= PART_FLUSH_THRESHOLD {
                    any_dirty = true;
                }
            }
        }
        if any_dirty {
            self.writers
                .par_iter_mut()
                .try_for_each(|writer| -> io::Result<()> {
                    if writer.buf.len() >= PART_FLUSH_THRESHOLD {
                        writer.flush_aligned(PART_FLUSH_THRESHOLD)?;
                    }
                    Ok(())
                })?;
        }
        Ok(())
    }

    fn finish(self) -> io::Result<PartitionSpools> {
        let files = self
            .writers
            .into_par_iter()
            .map(|w| w.into_file().map(Some))
            .collect::<io::Result<Vec<_>>>()?;
        Ok(PartitionSpools { files })
    }
}

struct BlockEncoded<'a> {
    bytes: Vec<u8>,
    part_slices: Vec<(u32, u32, u32)>,
    fresh_spends: [Vec<(u8, u32, u32)>; SPENT_SHARDS],
    direct_reuse: Count,
    txs: TxCounts<'a>,
}

/// Output of Pass 1: per-block `direct_reuse` and `outflows`, plus radix-partitioned event spools.
pub(super) struct Pass1Output {
    pub direct_reuse: Vec<Count>,
    pub outflows: Vec<Outflow>,
    pub spools: PartitionSpools,
    pub part_bases: ByAddrType<usize>,
    pub part_counts: ByAddrType<usize>,
}

/// Pass 1: streams `0..end_usize` chronologically across all cores, computing `direct_reuse` and
/// `outflows` via a 16-sharded `HashedSpentBits` bitset while partitioning all address events into
/// `F_NOCACHE` partition spools (~50–70 GB transient on mainnet).
pub(super) fn run_pass1(
    spool_dir: &Path,
    totals: &ByAddrType<usize>,
    env: ReplayEnv<'_>,
    columns: &mut ColumnReaders<'_>,
    end_usize: usize,
) -> Result<Pass1Output> {
    let started = Instant::now();
    let ReplayEnv {
        indexer,
        mappings,
        exit,
        ..
    } = env;

    let mut part_bases = ByAddrType::<usize>::default();
    let mut part_counts = ByAddrType::<usize>::default();
    let mut total_parts = 0usize;
    for (addr_type, &count) in totals.iter() {
        let n = count.div_ceil(PART_LEN);
        *part_bases.get_mut_unwrap(addr_type) = total_parts;
        *part_counts.get_mut_unwrap(addr_type) = n;
        total_parts += n;
    }
    let part_bases_arr: [usize; AddrTypeId::ALL.len()] =
        std::array::from_fn(|i| *AddrTypeId::ALL[i].select(&part_bases));

    let mut writers = PartitionWriterSet::new(spool_dir, total_parts)?;
    let mut spent = HashedSpentBits::new(totals);
    let mut batch_first_spend: [FxHashMap<u64, TxIndex>; SPENT_SHARDS] =
        std::array::from_fn(|_| FxHashMap::default());
    let mut direct_reuse = Vec::with_capacity(end_usize);
    let mut outflows = Vec::with_capacity(end_usize);

    let height_to_first_tx_index = &indexer.vecs().transactions.first_tx_index;
    let mut tx_in_counts_cursor = mappings.tx_index.input_count.cursor();
    let mut tx_out_counts_cursor = mappings.tx_index.output_count.cursor();
    let mut batch_tx_in_counts: Vec<Count> = Vec::new();
    let mut batch_tx_out_counts: Vec<Count> = Vec::new();
    let height_to_first_tx_index_vec: Vec<TxIndex> = height_to_first_tx_index
        .collect_range_at(0, (end_usize + 1).min(height_to_first_tx_index.len()));
    let tx_count = indexer.vecs().transactions.txid.len();

    let bounds = BlockBounds::new(indexer, 0..end_usize);
    columns.for_each_batch(&bounds, |batch, cols| {
        exit.park_if_shutting_down();
        let BatchColumns {
            output_values,
            output_types,
            output_indexes,
            input_values,
            input_heights,
            input_types,
            input_indexes,
        } = cols;

        let batch_tx_range = index_range(
            &height_to_first_tx_index_vec,
            batch.blocks.start,
            batch.blocks.end,
            tx_count,
        );
        rayon::join(
            || {
                tx_in_counts_cursor.collect_range_into_at(
                    batch_tx_range.start,
                    batch_tx_range.end,
                    &mut batch_tx_in_counts,
                );
            },
            || {
                tx_out_counts_cursor.collect_range_into_at(
                    batch_tx_range.start,
                    batch_tx_range.end,
                    &mut batch_tx_out_counts,
                );
            },
        );
        let batch_in_counts = batch_tx_in_counts.as_slice();
        let batch_out_counts = batch_tx_out_counts.as_slice();

        // Step 1a: per-block parallel grouping, direct_reuse, fresh_spends, and event encoding.
        let spent_ref = &spent;
        let blocks: Vec<BlockEncoded<'_>> = batch
            .blocks
            .clone()
            .into_par_iter()
            .map(|height| {
                let transactions =
                    index_range(&height_to_first_tx_index_vec, height, height + 1, tx_count);
                let rel_start = transactions.start - batch_tx_range.start;
                let rel_end = transactions.end - batch_tx_range.start;
                let txs = TxCounts {
                    first: TxIndex::from(transactions.start),
                    inputs: &batch_in_counts[rel_start..rel_end],
                    outputs: &batch_out_counts[rel_start..rel_end],
                };
                let input_range = batch.block_spends(height);
                let output_range = batch.block_outputs(height);

                let in_vals = &input_values[input_range.clone()];
                let in_types = &input_types[input_range.clone()];
                let in_idxs = &input_indexes[input_range.clone()];
                let in_heights = &input_heights[input_range];
                let out_vals = &output_values[output_range.clone()];
                let out_types = &output_types[output_range.clone()];
                let out_idxs = &output_indexes[output_range];

                let mut fresh_spends: [Vec<(u8, u32, u32)>; SPENT_SHARDS] =
                    std::array::from_fn(|_| Vec::new());
                let mut bytes = Vec::with_capacity((in_vals.len() + out_vals.len()) * 10);
                let mut part_slices = Vec::new();
                let mut cur_part: Option<u32> = None;
                let mut cur_start = 0usize;

                let block_direct_reuse = for_each_addr_in_block(
                    txs.input_txs().skip(1),
                    in_vals,
                    in_types,
                    in_idxs,
                    in_heights,
                    txs.output_txs(),
                    out_vals,
                    out_types,
                    out_idxs,
                    |ev| {
                        let ti = u32::from(ev.type_index);
                        if let Some(first_spend) = ev.spends.first()
                            && let Some(h) = hashed_type_idx(ev.addr_type.output_type())
                        {
                            let idx = ti as usize;
                            let shard = idx & SPENT_SHARD_MASK;
                            if !spent_ref.get_raw(shard, h, idx >> SPENT_SHARD_SHIFT) {
                                fresh_spends[shard].push((h as u8, ti, first_spend.tx_index));
                            }
                        }
                        let part_id = (part_bases_arr[ev.addr_type as usize]
                            + ((ti as usize) >> PART_BITS))
                            as u32;
                        if cur_part != Some(part_id) {
                            if let Some(prev) = cur_part {
                                part_slices.push((prev, cur_start as u32, bytes.len() as u32));
                            }
                            cur_part = Some(part_id);
                            cur_start = bytes.len();
                            encode_block(height, &mut bytes);
                        }
                        let local_idx = ti & LOCAL_MASK;
                        if let Some(recv) = ev.received {
                            encode_recv(local_idx, &recv, ev.tx_count, &mut bytes);
                            for spend in ev.spends {
                                encode_spend(
                                    local_idx,
                                    spend.value,
                                    spend.creation_height,
                                    0,
                                    &mut bytes,
                                );
                            }
                        } else {
                            let (first, rest) = ev
                                .spends
                                .split_first()
                                .expect("active address has recv or spends");
                            encode_spend(
                                local_idx,
                                first.value,
                                first.creation_height,
                                ev.tx_count,
                                &mut bytes,
                            );
                            for spend in rest {
                                encode_spend(
                                    local_idx,
                                    spend.value,
                                    spend.creation_height,
                                    0,
                                    &mut bytes,
                                );
                            }
                        }
                    },
                );
                if let Some(prev) = cur_part {
                    part_slices.push((prev, cur_start as u32, bytes.len() as u32));
                }

                BlockEncoded {
                    bytes,
                    part_slices,
                    fresh_spends,
                    direct_reuse: block_direct_reuse,
                    txs,
                }
            })
            .collect();

        // Step 1b: 16 shards update `spent` and `batch_first_spend` in parallel in chronological
        // block order.
        spent
            .shards
            .par_iter_mut()
            .zip(batch_first_spend.par_iter_mut())
            .enumerate()
            .for_each(|(shard_idx, (shard_bits, first_spend))| {
                first_spend.clear();
                for block in &blocks {
                    for &(h, ti, tx_u32) in &block.fresh_spends[shard_idx] {
                        let h = usize::from(h);
                        let bit = (ti as usize) >> SPENT_SHARD_SHIFT;
                        let word = &mut shard_bits[h][bit >> 6];
                        let mask = 1u64 << (bit & 63);
                        if *word & mask == 0 {
                            *word |= mask;
                            first_spend.insert(hashed_key(h, ti), TxIndex::new(tx_u32));
                        }
                    }
                }
            });

        // Step 1c: compute `Outflow::of_block` in parallel while flushing encoded events to spools.
        let lookup = Pass1ExposedLookup {
            spent: &spent,
            batch_first_spend: &batch_first_spend,
        };
        let (batch_outflows, flush_res) = rayon::join(
            || {
                batch
                    .blocks
                    .clone()
                    .into_par_iter()
                    .zip(&blocks)
                    .map(|(height, block)| {
                        Outflow::of_block(height, batch, cols, &block.txs, &lookup)
                    })
                    .collect::<Vec<_>>()
            },
            || writers.append_batch(&blocks),
        );
        flush_res?;

        for block in &blocks {
            direct_reuse.push(block.direct_reuse);
        }
        outflows.extend(batch_outflows);

        Ok(ControlFlow::Continue(()))
    })?;

    exit.park_if_shutting_down();
    let spools = writers.finish()?;
    info!(
        "Addresses bulk Pass 1 (partitioning + outflows, {total_parts} partitions) finished in {:.2?}",
        started.elapsed()
    );
    Ok(Pass1Output {
        direct_reuse,
        outflows,
        spools,
        part_bases,
        part_counts,
    })
}
