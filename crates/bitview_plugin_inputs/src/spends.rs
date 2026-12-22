use std::{io, mem};

use bitview_compute::{WRITE_INTERVAL, par_waves, prepare_computed};
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::{HeightMap, Vecs as Mappings};
use bitview_primitives::{TxInIndex, TxOutIndex};
use bitview_traversable::Traversable;
use bitview_error::{Error, Result};
use bitview_exit::Exit;
use bitview_primitives::{Height, Sats};
use statedb::{Amount, SpendEncoder, Spends};
use tracing::info;
use vecdb::{AnyVec, Bytes, ReadableVec, VecIndex};

use crate::{STORAGE, counts::SpendAges};

/// Direct-indexed recency window in blocks: covers every [`SpendAges::AGES`] limit (`<= 2016`)
/// and catches recent spends without hashing or sorting.
const RECENT_WINDOW: usize = 2_048;

const _: () = assert!(SpendAges::AGES[SpendAges::AGES.len() - 1] < RECENT_WINDOW as u32);

struct BlockAges {
    within: [u64; SpendAges::AGES.len()],
    same_block: u64,
}

struct EncodedChunk {
    start: usize,
    ages: Vec<BlockAges>,
    encoded: Vec<u8>,
    record_ends: Vec<usize>,
}

/// Reusable per-worker scratch state grouping a block's spends by origin height in ascending
/// order: recent origins (`age < RECENT_WINDOW`) go into an L1-resident array; older origins
/// spill to a small sorted vec.
struct BlockAggregator {
    recent: Vec<Amount>,
    touched: Vec<u16>,
    older: Vec<(u32, u64)>,
    rows: Vec<(u32, Amount)>,
}

impl BlockAggregator {
    fn new() -> Self {
        Self {
            recent: vec![Amount::default(); RECENT_WINDOW],
            touched: Vec::new(),
            older: Vec::new(),
            rows: Vec::new(),
        }
    }

    fn aggregate_block(
        &mut self,
        h: usize,
        input_count: usize,
        mut next_value: impl FnMut() -> Sats,
        mut next_origin: impl FnMut() -> TxOutIndex,
        output_heights: &HeightMap<TxOutIndex>,
        build_rows: bool,
    ) -> Result<BlockAges> {
        let h_u32 = u32::try_from(h)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "height exceeds u32"))?;
        self.older.clear();
        self.touched.clear();
        for _ in 0..input_count {
            let value = next_value();
            let origin = output_heights.get(next_origin()).ok_or_else(|| {
                Error::NotFound("missing creation height for spent output".into())
            })?;
            let origin = u32::from(origin);
            let age = h_u32.checked_sub(origin).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "invalid spent origin")
            })?;
            if (age as usize) < RECENT_WINDOW {
                let slot = &mut self.recent[age as usize];
                if slot.count == 0 {
                    self.touched.push(age as u16);
                }
                slot.sats += u64::from(value);
                slot.count += 1;
            } else if build_rows {
                self.older.push((origin, u64::from(value)));
            }
        }

        let mut within = [0u64; SpendAges::AGES.len()];
        let mut same_block = 0;

        if build_rows {
            self.rows.clear();
            if !self.older.is_empty() {
                self.older.sort_unstable_by_key(|&(origin, _)| origin);
                for &(origin, sats) in &self.older {
                    if let Some(last) = self.rows.last_mut()
                        && last.0 == origin
                    {
                        last.1.sats += sats;
                        last.1.count += 1;
                    } else {
                        self.rows.push((origin, Amount { sats, count: 1 }));
                    }
                }
            }
            // Descending `age` yields strictly ascending `origin = h - age`, all strictly above
            // every origin in `older` (`<= h - RECENT_WINDOW`).
            self.touched.sort_unstable_by(|a, b| b.cmp(a));
            for &age in &self.touched {
                let amount = mem::take(&mut self.recent[age as usize]);
                let age_u32 = u32::from(age);
                for (within_slot, limit) in within.iter_mut().zip(SpendAges::AGES) {
                    if age_u32 <= limit {
                        *within_slot += amount.count;
                    }
                }
                if age == 0 {
                    same_block = amount.count;
                }
                self.rows.push((h_u32 - age_u32, amount));
            }
        } else {
            for &age in &self.touched {
                let amount = mem::take(&mut self.recent[age as usize]);
                let age_u32 = u32::from(age);
                for (within_slot, limit) in within.iter_mut().zip(SpendAges::AGES) {
                    if age_u32 <= limit {
                        *within_slot += amount.count;
                    }
                }
                if age == 0 {
                    same_block = amount.count;
                }
            }
        }

        Ok(BlockAges { within, same_block })
    }
}

/// Groups each block's spends by the height of the output they spend, streaming the indexer's
/// input values and spent outputs in order; creation heights come from the in-memory
/// output-height map.
pub(crate) fn compute(
    spends: &mut Spends,
    indexer: &Indexer,
    mappings: &Mappings,
    from: Height,
    end: Height,
    ages: &mut SpendAges,
    exit: &Exit,
) -> Result<()> {
    let vecs = indexer.vecs();
    let first = &vecs.inputs.first_txin_index;
    let txout_indexes = &*vecs.inputs.txout_index;
    debug_assert!(from <= end && usize::from(end) <= first.len());
    {
        let _lock = exit.lock();
        prepare(spends, indexer, from)?;
    }
    // A block whose ages are missing is walked again, without being journaled twice.
    let journaled = spends.end();
    let version = vecs.inputs.txout_index.version() + vecs.inputs.first_txin_index.version();
    let start = prepare_computed(
        ages.iter_any_stored_mut().collect::<Vec<_>>(),
        version,
        journaled,
        exit,
    )?;
    let end = usize::from(end);
    if start == end {
        return Ok(());
    }
    let total = end - start;
    let mut boundaries = first.collect_range_at(start, end);
    debug_assert_eq!(boundaries.len(), total, "complete input boundaries");
    boundaries.push(
        first
            .collect_one_at(end)
            .unwrap_or(TxInIndex::from(txout_indexes.len())),
    );
    let output_heights = mappings.output_heights.load_full();

    // Bounded waves keep transient encoded buffers bounded and commit regularly.
    par_waves(
        total,
        |rel| {
            encode_chunk(
                start + rel.start,
                &boundaries[rel.start..=rel.end],
                indexer,
                &output_heights,
                journaled,
            )
        },
        |chunk| {
            let mut rec_start = 0;
            let mut rec_idx = 0;
            for (offset, block_ages) in chunk.ages.into_iter().enumerate() {
                let h = chunk.start + offset;
                ages.push_counts(block_ages.within, block_ages.same_block);
                // No lock: a push only buffers, and the journal drops what no commit covers when
                // it opens.
                if h >= journaled {
                    let rec_end = chunk.record_ends[rec_idx];
                    rec_idx += 1;
                    debug_assert_eq!(h, spends.end());
                    spends.push_encoded(&chunk.encoded[rec_start..rec_end])?;
                    rec_start = rec_end;
                }
                flush_checkpoint(ages, spends, start, end, h, exit)?;
            }
            debug_assert_eq!(rec_idx, chunk.record_ends.len());
            debug_assert_eq!(rec_start, chunk.encoded.len());
            exit.check()?;
            Ok(())
        },
    )
}

fn encode_chunk(
    chunk_start: usize,
    boundaries: &[TxInIndex],
    indexer: &Indexer,
    output_heights: &HeightMap<TxOutIndex>,
    journaled: usize,
) -> Result<EncodedChunk> {
    let vecs = indexer.vecs();
    let chunk_len = boundaries.len() - 1;
    let chunk_end = chunk_start + chunk_len;
    let (begin, finish) = (boundaries[0].to_usize(), boundaries[chunk_len].to_usize());
    let mut rows = vecs.inputs.row.range_cursor_at(begin, finish);
    let mut origins = vecs.inputs.txout_index.range_cursor_at(begin, finish);
    let mut hashes = vecs.blocks.blockhash.bounded_cursor_at(chunk_start, chunk_end);
    let mut agg = BlockAggregator::new();
    let mut encoder = SpendEncoder::default();
    let mut ages = Vec::with_capacity(chunk_len);
    let mut encoded = Vec::new();
    let mut record_ends = Vec::with_capacity(chunk_end.saturating_sub(journaled.max(chunk_start)));

    for (offset, pair) in boundaries.windows(2).enumerate() {
        // The first input belongs to the coinbase and has no previous output.
        rows.advance(1);
        origins.advance(1);
        let h = chunk_start + offset;
        let non_coinbase = pair[1].to_usize().saturating_sub(pair[0].to_usize() + 1);
        let block_ages = agg.aggregate_block(
            h,
            non_coinbase,
            || rows.next().unwrap().value,
            || origins.next().unwrap(),
            output_heights,
            h >= journaled,
        )?;
        let hash = hashes.next().unwrap();
        ages.push(block_ages);
        if h >= journaled {
            encoder.encode(h, hash.to_bytes(), &agg.rows, &mut encoded)?;
            record_ends.push(encoded.len());
        }
    }

    Ok(EncodedChunk {
        start: chunk_start,
        ages,
        encoded,
        record_ends,
    })
}

fn flush_checkpoint(
    ages: &mut SpendAges,
    spends: &mut Spends,
    start: usize,
    end: usize,
    h: usize,
    exit: &Exit,
) -> Result<()> {
    if (h + 1).is_multiple_of(WRITE_INTERVAL) || h + 1 == end {
        let _lock = exit.lock();
        for column in ages.iter_any_stored_mut() {
            column.write()?;
        }
        spends.commit()?;
        if h + 1 < end {
            info!(
                "Computing input origins: {:.0}%",
                (h + 1 - start) as f64 / (end - start) as f64 * 100.0
            );
        }
    }
    Ok(())
}

fn prepare(spends: &mut Spends, indexer: &Indexer, from: Height) -> Result<()> {
    let vecs = indexer.vecs();
    // The producer's own version and its inputs': a bump of either rebuilds the journal.
    let version = STORAGE.schema_version()
        + vecs.inputs.row.version()
        + vecs.inputs.txout_index.version()
        + vecs.inputs.first_txin_index.version()
        + vecs.outputs.first_txout_index.version();
    spends.validate_version(u32::from(version).into())?;
    if usize::from(from) < spends.end() {
        spends.truncate(usize::from(from))?;
    }
    let len = spends.end();
    if len > 0
        && Some(spends.hash(len - 1)?)
            != vecs
                .blocks
                .blockhash
                .collect_one(Height::from(len - 1))
                .map(|hash| hash.to_bytes())
    {
        return Err(Error::NotFound(
            "spend journal chain prefix mismatch".into(),
        ));
    }
    Ok(())
}
