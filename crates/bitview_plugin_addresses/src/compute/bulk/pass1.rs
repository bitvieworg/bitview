use std::{cmp::Ordering, fs::File, io, ops::ControlFlow, path::Path, time::Instant};

use bitview_distribution::readers::{BlockBounds, ColumnReaders};
use bitview_primitives::{AddrTypeId, ByAddrType, Count, TypeIndex};
use bitview_error::Result;
use bitview_primitives::{OutputType, TxIndex};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use tracing::info;

use crate::{
    block::{ExposedLookup, GroupScratch, NONE_YET, Outflow, TxCounts, for_each_addr_in_block},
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
/// Contiguous address indices per shard chunk (`65,536` addresses = `8 KiB` of bitset per chunk):
/// sequential `type_index` scans stay within one shard's contiguous cache lines instead of
/// striping every 16th address across all 16 shards.
const SPENT_CHUNK_BITS: u32 = 16;
const SPENT_CHUNK_LEN: usize = 1 << SPENT_CHUNK_BITS;
const SPENT_CHUNK_MASK: usize = SPENT_CHUNK_LEN - 1;
const SPENT_STRIPE_BITS: u32 = SPENT_CHUNK_BITS + SPENT_SHARD_SHIFT;
const SPENT_STRIPE_MASK: usize = (1 << SPENT_STRIPE_BITS) - 1;

/// Per-shard bloom words (`512 × 8 B = 4 KiB/shard`; `16 × 4 KiB = 64 KiB` total, L1-resident
/// across all 16 shards during `Outflow::of_block`).
const BLOOM_WORD_BITS: u32 = 9;
const BLOOM_WORDS_PER_SHARD: usize = 1 << BLOOM_WORD_BITS;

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

const fn spent_shard_and_bit(idx: usize) -> (usize, usize) {
    let chunk = idx >> SPENT_CHUNK_BITS;
    let shard = chunk & SPENT_SHARD_MASK;
    let local_chunk = chunk >> SPENT_SHARD_SHIFT;
    let bit = (local_chunk << SPENT_CHUNK_BITS) | (idx & SPENT_CHUNK_MASK);
    (shard, bit)
}

const fn bloom_slot(key: u64) -> (usize, u64) {
    let mut h = key.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let word = (h >> (u64::BITS - BLOOM_WORD_BITS)) as usize;
    let b1 = (h >> (u64::BITS - BLOOM_WORD_BITS - 6)) & 63;
    let b2 = (h >> (u64::BITS - BLOOM_WORD_BITS - 12)) & 63;
    (word, (1u64 << b1) | (1u64 << b2))
}

/// 16-way sharded 1-bit-per-address tracker recording whether each hashed (`P2PKH`/`P2SH`/
/// `P2WPKH`/`P2WSH`) address has spent in or before the current batch (~178 MiB on mainnet).
/// Sharding by contiguous 64K-index chunks (`(type_index >> 16) & 15`) lets all 16 shards update
/// in parallel with zero atomics while keeping sequential scans inside contiguous cache lines.
struct HashedSpentBits {
    shards: [[Vec<u64>; 4]; SPENT_SHARDS],
}

impl HashedSpentBits {
    fn new(totals: &ByAddrType<usize>) -> Self {
        let counts = [totals.p2pkh, totals.p2sh, totals.p2wpkh, totals.p2wsh];
        let shards = std::array::from_fn(|shard| {
            std::array::from_fn(|h| {
                let count = counts[h];
                let full_stripes = count >> SPENT_STRIPE_BITS;
                let rem = count & SPENT_STRIPE_MASK;
                let rem_chunks = rem >> SPENT_CHUNK_BITS;
                let rem_tail = rem & SPENT_CHUNK_MASK;
                let shard_addrs = (full_stripes << SPENT_CHUNK_BITS)
                    + match shard.cmp(&rem_chunks) {
                        Ordering::Less => SPENT_CHUNK_LEN,
                        Ordering::Equal => rem_tail,
                        Ordering::Greater => 0,
                    };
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
    batch_bloom: &'a [[u64; BLOOM_WORDS_PER_SHARD]],
}

impl ExposedLookup for Pass1ExposedLookup<'_> {
    fn exposing_tx(&self, output_type: OutputType, type_index: TypeIndex) -> Option<TxIndex> {
        let h = hashed_type_idx(output_type)?;
        let raw = u32::from(type_index);
        let (shard, bit) = spent_shard_and_bit(raw as usize);
        if !self.spent.get_raw(shard, h, bit) {
            return Some(NONE_YET);
        }
        let key = hashed_key(h, raw);
        let (bword, bmask) = bloom_slot(key);
        if self.batch_bloom[shard][bword] & bmask != bmask {
            return None;
        }
        self.batch_first_spend[shard].get(&key).copied()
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

    fn append_batch(&mut self, blocks: &[BlockEncoded]) -> io::Result<()> {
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
                        writer.flush_aligned(PART_FLUSH_THRESHOLD * 2)?;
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

#[derive(Default)]
struct BlockEncoded {
    bytes: Vec<u8>,
    part_slices: Vec<(u32, u32, u32)>,
    fresh_spends: [Vec<(u8, u32, u32)>; SPENT_SHARDS],
    direct_reuse: Count,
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
    let ReplayEnv { indexer, exit, .. } = env;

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
    let mut batch_bloom = vec![[0u64; BLOOM_WORDS_PER_SHARD]; SPENT_SHARDS];
    let mut blocks: Vec<BlockEncoded> = Vec::new();
    let mut direct_reuse = Vec::with_capacity(end_usize);
    let mut outflows = Vec::with_capacity(end_usize);

    let bounds = BlockBounds::new(indexer, 0..end_usize);
    columns.for_each_batch(&bounds, |batch, cols| {
        exit.park_if_shutting_down();

        // Step 1a: per-block parallel grouping, direct_reuse, fresh_spends, and event encoding.
        let block_count = batch.blocks.len();
        if blocks.len() < block_count {
            blocks.resize_with(block_count, BlockEncoded::default);
        }
        let batch_blocks = &mut blocks[..block_count];
        let spent_ref = &spent;
        batch_blocks
            .par_iter_mut()
            .zip(batch.blocks.clone())
            .for_each_init(GroupScratch::default, |scratch, (block, height)| {
                let (first, tx_range) = batch.block_txs(height);
                let txs = TxCounts {
                    first,
                    inputs: &cols.tx_in_counts[tx_range.clone()],
                    outputs: &cols.tx_out_counts[tx_range],
                };
                let estimated_bytes =
                    (batch.block_spends(height).len() + batch.block_outputs(height).len()) * 10;

                block.bytes.clear();
                block.bytes.reserve(estimated_bytes);
                block.part_slices.clear();
                for v in &mut block.fresh_spends {
                    v.clear();
                }

                let mut cur_part: Option<u32> = None;
                let mut cur_start = 0usize;

                let block_direct_reuse =
                    for_each_addr_in_block(height, batch, cols, &txs, scratch, |ev| {
                        let ti = u32::from(ev.type_index);
                        if let Some(first_spend) = ev.spends.first()
                            && let Some(h) = hashed_type_idx(ev.addr_type.output_type())
                        {
                            let (shard, bit) = spent_shard_and_bit(ti as usize);
                            if !spent_ref.get_raw(shard, h, bit) {
                                block.fresh_spends[shard].push((h as u8, ti, first_spend.tx_index));
                            }
                        }
                        let part_id = (part_bases_arr[ev.addr_type as usize]
                            + ((ti as usize) >> PART_BITS))
                            as u32;
                        if cur_part != Some(part_id) {
                            if let Some(prev) = cur_part {
                                block.part_slices.push((
                                    prev,
                                    cur_start as u32,
                                    block.bytes.len() as u32,
                                ));
                            }
                            cur_part = Some(part_id);
                            cur_start = block.bytes.len();
                            encode_block(height, &mut block.bytes);
                        }
                        let local_idx = ti & LOCAL_MASK;
                        if let Some(recv) = ev.received {
                            encode_recv(local_idx, &recv, ev.tx_count, &mut block.bytes);
                            for spend in ev.spends {
                                encode_spend(
                                    local_idx,
                                    spend.value,
                                    spend.creation_height,
                                    0,
                                    &mut block.bytes,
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
                                &mut block.bytes,
                            );
                            for spend in rest {
                                encode_spend(
                                    local_idx,
                                    spend.value,
                                    spend.creation_height,
                                    0,
                                    &mut block.bytes,
                                );
                            }
                        }
                    });
                block.direct_reuse = block_direct_reuse;
                if let Some(prev) = cur_part {
                    block
                        .part_slices
                        .push((prev, cur_start as u32, block.bytes.len() as u32));
                }
            });

        // Step 1b: 16 shards update `spent`, `batch_first_spend`, and `batch_bloom` in parallel in
        // chronological block order.
        let batch_blocks: &[BlockEncoded] = batch_blocks;
        spent
            .shards
            .par_iter_mut()
            .zip(batch_first_spend.par_iter_mut())
            .zip(batch_bloom.par_iter_mut())
            .enumerate()
            .for_each(|(shard_idx, ((shard_bits, first_spend), bloom))| {
                if !first_spend.is_empty() {
                    first_spend.clear();
                    bloom.fill(0);
                }
                for block in batch_blocks {
                    for &(h, ti, tx_u32) in &block.fresh_spends[shard_idx] {
                        let h = usize::from(h);
                        let (shard, bit) = spent_shard_and_bit(ti as usize);
                        debug_assert_eq!(shard, shard_idx);
                        let word = &mut shard_bits[h][bit >> 6];
                        let mask = 1u64 << (bit & 63);
                        if *word & mask == 0 {
                            *word |= mask;
                            let key = hashed_key(h, ti);
                            first_spend.insert(key, TxIndex::new(tx_u32));
                            let (bword, bmask) = bloom_slot(key);
                            bloom[bword] |= bmask;
                        }
                    }
                }
            });

        // Step 1c: compute `Outflow::of_block` in parallel while flushing encoded events to spools.
        let lookup = Pass1ExposedLookup {
            spent: &spent,
            batch_first_spend: &batch_first_spend,
            batch_bloom: &batch_bloom,
        };
        let (batch_outflows, flush_res) = rayon::join(
            || {
                batch
                    .blocks
                    .clone()
                    .into_par_iter()
                    .map(|height| {
                        let (first, tx_range) = batch.block_txs(height);
                        let txs = TxCounts {
                            first,
                            inputs: &cols.tx_in_counts[tx_range.clone()],
                            outputs: &cols.tx_out_counts[tx_range],
                        };
                        Outflow::of_block(height, batch, cols, &txs, &lookup)
                    })
                    .collect::<Vec<_>>()
            },
            || writers.append_batch(batch_blocks),
        );
        flush_res?;

        for block in batch_blocks {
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
