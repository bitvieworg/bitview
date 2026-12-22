use std::ops::Range;

use bitview_cohort::{OutputTypeId, SpendableType};
use bitview_compute::{WRITE_INTERVAL, par_waves, prepare_computed};
use bitview_plugin_indexer::{Indexer, overwritten_output};
use bitview_primitives::{SupplyState, TxOutIndex};
use bitview_traversable::Traversable;
use bitview_vecs::CachedSeries;
use bitview_error::{OptionData, Result};
use bitview_exit::Exit;
use bitview_primitives::{Height, Sats, TxIndex};
use statedb::{Amount, Creations};
use vecdb::{AnyStoredVec, AnyVec, Bytes, ReadableVec, VecIndex, WritableVec};

use crate::{STORAGE, by_type::OutputValue, counts::Coinbase};

/// What the walk over each block's outputs fills beside the creation journal.
pub(crate) struct Targets<'a> {
    /// The value sent to OP_RETURN outputs, through every block.
    pub(crate) op_return: &'a mut CachedSeries<Sats>,
    /// The value sent to unspendable outputs (Core's coin-pruning rule), per block.
    pub(crate) unspendable_value: &'a mut CachedSeries<Sats>,
    pub(crate) values: &'a mut SpendableType<OutputValue>,
    pub(crate) coinbase: &'a mut Coinbase,
}

impl Targets<'_> {
    fn stored_mut(&mut self) -> Vec<&mut dyn AnyStoredVec> {
        let mut stored: Vec<&mut dyn AnyStoredVec> = vec![
            &mut *self.op_return,
            &mut *self.unspendable_value,
        ];
        stored.extend(
            self.values
                .iter_mut()
                .map(|output| &mut output.value.cumulative.sats.height as &mut dyn AnyStoredVec),
        );
        stored.extend(self.coinbase.iter_any_stored_mut());
        stored
    }
}

struct BlockOutputs {
    by_type_sats: [Sats; OutputTypeId::COUNT],
    unspendable: Sats,
    supply: Amount,
    coinbase_outputs: u64,
    coinbase_types: [u64; OutputTypeId::COUNT],
    hash: [u8; 32],
}

struct BlockAccum {
    by_type: [(Sats, u64); OutputTypeId::COUNT],
    coinbase_types: [u64; OutputTypeId::COUNT],
    pruned: SupplyState,
}

impl BlockAccum {
    fn new() -> Self {
        Self {
            by_type: [(Sats::ZERO, 0u64); OutputTypeId::COUNT],
            coinbase_types: [0u64; OutputTypeId::COUNT],
            pruned: SupplyState::default(),
        }
    }

    fn finish_block(&mut self, h: usize, coinbase_outputs: usize, hash: [u8; 32]) -> BlockOutputs {
        let mut by_type_sats = [Sats::ZERO; OutputTypeId::COUNT];
        // Every output but the unspendable ones: the supply created.
        let mut supply = SupplyState::default();
        for (slot, &(value, count)) in self.by_type.iter().enumerate() {
            by_type_sats[slot] = value;
            supply.value += value;
            supply.utxo_count += count;
        }
        supply -= &self.pruned;
        let supply = if h == 0 {
            SupplyState::default()
        } else {
            supply
        };
        let block = BlockOutputs {
            by_type_sats,
            unspendable: self.pruned.value,
            supply: Amount {
                sats: u64::from(supply.value),
                count: supply.utxo_count,
            },
            coinbase_outputs: coinbase_outputs as u64,
            coinbase_types: self.coinbase_types,
            hash,
        };
        self.by_type = [(Sats::ZERO, 0u64); OutputTypeId::COUNT];
        self.coinbase_types = [0u64; OutputTypeId::COUNT];
        self.pruned = SupplyState::default();
        block
    }
}

pub(crate) fn compute_sats(
    mut targets: Targets<'_>,
    created: &mut Creations,
    range: Range<usize>,
    indexer: &Indexer,
    exit: &Exit,
) -> Result<()> {
    let vecs = indexer.vecs();
    let (first_txout, output_types, values, unspendable) = (
        &vecs.outputs.first_txout_index,
        &vecs.outputs.output_type,
        &vecs.outputs.value,
        &vecs.outputs.is_unspendable,
    );
    let (first_tx, tx_first_txout) = (
        &vecs.transactions.first_tx_index,
        &vecs.transactions.first_txout_index,
    );
    // The producer's own version and its inputs': a bump of either rebuilds the journal.
    let version = STORAGE.schema_version()
        + first_txout.version()
        + output_types.version()
        + values.version()
        + unspendable.version()
        + first_tx.version()
        + tx_first_txout.version();
    let end = range.end;
    let start = {
        let _lock = exit.lock();
        created.validate_version(u32::from(version).into())?;
        let start = prepare_computed(
            targets.stored_mut(),
            version,
            range.start.min(created.end()),
            exit,
        )?;
        created.truncate(start)?;
        start
    };
    if start >= end {
        return Ok(());
    }

    let total = end - start;
    let value_len = values.len();
    let mut txout_bounds = first_txout.collect_range_at(start, end);
    debug_assert_eq!(txout_bounds.len(), total, "complete output boundaries");
    txout_bounds.push(
        first_txout
            .collect_one_at(end)
            .unwrap_or(TxOutIndex::from(value_len)),
    );
    let mut tx_bounds = first_tx.collect_range_at(start, end);
    debug_assert_eq!(tx_bounds.len(), total, "complete transaction boundaries");
    tx_bounds.push(
        first_tx
            .collect_one_at(end)
            .unwrap_or(TxIndex::from(tx_first_txout.len())),
    );

    let mut cumulative = targets.op_return.collect_last().unwrap_or_default();

    par_waves(
        total,
        |rel| {
            let blocks = compute_chunk(
                start + rel.start,
                &txout_bounds[rel.start..=rel.end],
                &tx_bounds[rel.start..=rel.end],
                indexer,
            )?;
            Ok((start + rel.start, blocks))
        },
        |(chunk_start, blocks)| {
            push_chunk(
                chunk_start,
                blocks,
                &mut targets,
                created,
                &mut cumulative,
                end,
                exit,
            )
        },
    )
}

fn compute_chunk(
    chunk_start: usize,
    txout_bounds: &[TxOutIndex],
    tx_bounds: &[TxIndex],
    indexer: &Indexer,
) -> Result<Vec<BlockOutputs>> {
    let vecs = indexer.vecs();
    let chunk_len = txout_bounds.len() - 1;
    let chunk_end = chunk_start + chunk_len;

    // Resolve coinbase output counts for multi-transaction blocks in one sorted batch read;
    // single-transaction blocks have only the coinbase so every output is a coinbase output.
    let mut next_tx_indices = Vec::new();
    for pair in tx_bounds.windows(2) {
        let next_tx = pair[0].to_usize() + 1;
        if next_tx < pair[1].to_usize() {
            next_tx_indices.push(next_tx);
        }
    }
    let coinbase_ends = if next_tx_indices.is_empty() {
        Vec::new()
    } else {
        vecs.transactions.first_txout_index.read_sorted_at(&next_tx_indices)
    };
    debug_assert_eq!(coinbase_ends.len(), next_tx_indices.len());

    let mut cb_pos = 0;
    let mut block_lens = Vec::with_capacity(chunk_len);
    for (out_pair, tx_pair) in txout_bounds.windows(2).zip(tx_bounds.windows(2)) {
        let out_start = out_pair[0].to_usize();
        let out_end = out_pair[1].to_usize();
        let block_outputs = out_end - out_start;
        let coinbase_outputs = if tx_pair[0].to_usize() + 1 < tx_pair[1].to_usize() {
            let cb_end = coinbase_ends[cb_pos].to_usize();
            cb_pos += 1;
            cb_end - out_start
        } else {
            block_outputs
        };
        debug_assert!(coinbase_outputs <= block_outputs);
        block_lens.push((block_outputs, coinbase_outputs));
    }

    let (chunk_begin, chunk_finish) = (
        txout_bounds[0].to_usize(),
        txout_bounds[chunk_len].to_usize(),
    );
    let mut output_types = vecs
        .outputs
        .output_type
        .range_cursor_at(chunk_begin, chunk_finish);
    let mut unspendable = vecs
        .outputs
        .is_unspendable
        .range_cursor_at(chunk_begin, chunk_finish);
    let mut hashes = vecs
        .blocks
        .blockhash
        .bounded_cursor_at(chunk_start, chunk_end);

    let mut out = Vec::with_capacity(chunk_len);
    let mut accum = BlockAccum::new();
    let mut block_idx = 0;
    let mut in_block = 0;

    // Stream OverflowVec once per chunk (opens the overflow sidecar once instead of per refill).
    vecs.outputs
        .value
        .try_for_each_range_at(chunk_begin, chunk_finish, |value| -> Result<()> {
            while in_block == block_lens[block_idx].0 {
                let hash = hashes.next().data()?.to_bytes();
                out.push(accum.finish_block(
                    chunk_start + block_idx,
                    block_lens[block_idx].1,
                    hash,
                ));
                block_idx += 1;
                in_block = 0;
            }
            let slot = OutputTypeId::from_output_type(
                output_types.next().expect("aligned output type"),
            )
            .index();
            if in_block < block_lens[block_idx].1 {
                accum.coinbase_types[slot] += 1;
            }
            let (total, count) = &mut accum.by_type[slot];
            *total += value;
            *count += 1;
            if unspendable
                .next()
                .expect("aligned unspendable flag")
                .is_true()
            {
                accum.pruned.value += value;
                accum.pruned.utxo_count += 1;
            }
            in_block += 1;
            Ok(())
        })?;

    while block_idx < chunk_len {
        debug_assert_eq!(in_block, block_lens[block_idx].0);
        let hash = hashes.next().data()?.to_bytes();
        out.push(accum.finish_block(
            chunk_start + block_idx,
            block_lens[block_idx].1,
            hash,
        ));
        block_idx += 1;
        in_block = 0;
    }
    debug_assert_eq!(out.len(), chunk_len);
    Ok(out)
}

fn push_chunk(
    chunk_start: usize,
    blocks: Vec<BlockOutputs>,
    targets: &mut Targets<'_>,
    created: &mut Creations,
    cumulative: &mut Sats,
    end: usize,
    exit: &Exit,
) -> Result<()> {
    let op_return = OutputTypeId::OpReturn.index();
    for (offset, block) in blocks.into_iter().enumerate() {
        let h = chunk_start + offset;
        *cumulative += block.by_type_sats[op_return];
        targets.op_return.push(*cumulative);
        targets.unspendable_value.push(block.unspendable);
        for (output, total) in targets.values.iter_mut().zip(block.by_type_sats) {
            output.value.push_sats(total);
        }
        targets
            .coinbase
            .push_block(block.coinbase_outputs, &block.coinbase_types);
        let correction = overwritten_output(Height::from(h)).map(|(origin, v)| {
            (
                u32::from(origin),
                Amount {
                    sats: u64::from(v.value),
                    count: v.utxo_count,
                },
            )
        });
        // No lock: a push only buffers, and the journal drops what no commit covers when it opens.
        created.push(block.hash, block.supply, correction)?;
        if (h + 1).is_multiple_of(WRITE_INTERVAL) || h + 1 == end {
            let _lock = exit.lock();
            for vec in targets.stored_mut() {
                vec.write()?;
            }
            created.commit()?;
        }
    }
    exit.check()?;
    Ok(())
}
