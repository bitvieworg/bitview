use std::ops::Range;

use bitview_distribution::readers::BlockBounds;
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::HeightMap;
use bitview_primitives::TxOutIndex;
use brk_error::{Error, Result};
use brk_exit::Exit;
use brk_types::{Cents, Height, OutputType};
use rayon::prelude::*;
use vecdb::{AnyStoredVec, AnyVec, ReadableVec, unlikely};

use super::write::write;
use crate::{
    Vecs,
    block::{BlockDelta, normalize_supply, remove_overwritten},
    state::UTXOStates,
};

/// Blocks per Rayon task inside a chunk; chunks of at most this size run sequentially.
const SUB_CHUNK_BLOCKS: usize = 256;

/// Reusable workspace for replaying chunks of blocks into `UTXOStates` and cohort vecs.
pub struct BlockReplay<'a> {
    indexer: &'a Indexer,
    output_heights: &'a HeightMap<TxOutIndex>,
    prices: &'a [Cents],
    deltas: Vec<BlockDelta>,
}

impl<'a> BlockReplay<'a> {
    pub fn new(
        indexer: &'a Indexer,
        output_heights: &'a HeightMap<TxOutIndex>,
        prices: &'a [Cents],
    ) -> Self {
        Self {
            indexer,
            output_heights,
            prices,
            deltas: Vec::new(),
        }
    }

    pub fn process_chunk(
        &mut self,
        vecs: &mut Vecs,
        states: &mut UTXOStates,
        blocks: Range<usize>,
        tail: bool,
        exit: &Exit,
    ) -> Result<()> {
        if blocks.is_empty() {
            return Ok(());
        }
        let last_height = Height::from(blocks.end - 1);
        let bounds = BlockBounds::new(self.indexer, blocks.clone());

        self.deltas.resize_with(blocks.len(), BlockDelta::default);
        if blocks.len() > SUB_CHUNK_BLOCKS {
            let indexer = self.indexer;
            let output_heights = self.output_heights;
            let prices = self.prices;
            let start = blocks.start;
            self.deltas
                .par_chunks_mut(SUB_CHUNK_BLOCKS)
                .enumerate()
                .try_for_each(|(chunk_idx, out)| {
                    let from = start + chunk_idx * SUB_CHUNK_BLOCKS;
                    scan_range(
                        indexer,
                        output_heights,
                        &bounds,
                        from..from + out.len(),
                        prices,
                        out,
                    )
                })?;
        } else {
            scan_range(
                self.indexer,
                self.output_heights,
                &bounds,
                blocks.clone(),
                self.prices,
                &mut self.deltas,
            )?;
        }
        for (offset, delta) in self.deltas.iter().enumerate() {
            apply_block_delta(
                vecs,
                states,
                Height::from(blocks.start + offset),
                self.prices,
                delta,
            );
        }

        let _lock = exit.lock();
        write(vecs, states, last_height, tail)?;
        if !tail {
            vecs.db.flush();
        }
        Ok(())
    }
}

/// The indexer's post-quantum mark, read only at unknown-script outputs and spends.
fn is_post_quantum(indexer: &Indexer, output: TxOutIndex) -> Result<bool> {
    let indexed = indexer.vecs();
    indexed
        .outputs
        .type_index
        .collect_one(output)
        .and_then(|type_index| indexed.scripts.is_post_quantum.collect_one(type_index.into()))
        .map(bool::from)
        .ok_or_else(|| Error::NotFound("an unknown script's post-quantum mark".into()))
}

/// Streams outputs then inputs for `blocks` through direct range cursors, writing each block's
/// resolved delta into `out`.
fn scan_range(
    indexer: &Indexer,
    output_heights: &HeightMap<TxOutIndex>,
    bounds: &BlockBounds,
    blocks: Range<usize>,
    prices: &[Cents],
    out: &mut [BlockDelta],
) -> Result<()> {
    debug_assert_eq!(blocks.len(), out.len());
    debug_assert!(!blocks.is_empty());
    out.fill_with(BlockDelta::default);
    let indexed = indexer.vecs();
    let out_range = bounds.outputs(blocks.clone());
    let in_range = bounds.inputs(blocks.clone());

    // Pass 1: outputs; drop cursors before opening input cursors to halve per-worker IO buffers.
    {
        let outputs = &indexed.outputs;
        if outputs.value.len() < out_range.end
            || outputs.output_type.stored_len() < out_range.end
            || outputs.is_unspendable.stored_len() < out_range.end
        {
            return Err(Error::NotFound(
                "incomplete distribution output columns".into(),
            ));
        }
        let mut output_types = outputs
            .output_type
            .range_cursor_at(out_range.start, out_range.end);
        let mut unspendable = outputs
            .is_unspendable
            .range_cursor_at(out_range.start, out_range.end);
        let mut block_idx = 0usize;
        let mut block_end = bounds.outputs(blocks.start..blocks.start + 1).end;
        let mut txout_pos = out_range.start;

        outputs
            .value
            .try_for_each_range_at(out_range.start, out_range.end, |value| {
                while unlikely(txout_pos == block_end) {
                    normalize_supply(
                        Height::from(blocks.start + block_idx),
                        &mut out[block_idx].received,
                    );
                    block_idx += 1;
                    let h = blocks.start + block_idx;
                    block_end = bounds.outputs(h..h + 1).end;
                }
                let ty = output_types.next().expect("aligned output type");
                let is_unspendable = unspendable.next().expect("aligned unspendable flag");
                out[block_idx].received.add(value, ty, is_unspendable);
                if unlikely(ty == OutputType::UnknownScript)
                    && is_post_quantum(indexer, TxOutIndex::from(txout_pos))?
                {
                    out[block_idx]
                        .post_quantum
                        .receive(value, !is_unspendable.is_true());
                }
                txout_pos += 1;
                Ok::<_, Error>(())
            })?;

        debug_assert_eq!(txout_pos, out_range.end);
        normalize_supply(
            Height::from(blocks.start + block_idx),
            &mut out[block_idx].received,
        );
    }

    // Pass 2: inputs (spends).
    {
        let inputs = &indexed.inputs;
        if inputs.value.stored_len() < in_range.end
            || inputs.output_type.stored_len() < in_range.end
            || inputs.txout_index.stored_len() < in_range.end
        {
            return Err(Error::NotFound(
                "incomplete distribution input columns".into(),
            ));
        }
        let mut input_values = inputs.value.range_cursor_at(in_range.start, in_range.end);
        let mut input_types = inputs
            .output_type
            .range_cursor_at(in_range.start, in_range.end);
        let mut input_refs = inputs
            .txout_index
            .range_cursor_at(in_range.start, in_range.end);

        for (offset, block_delta) in out.iter_mut().enumerate() {
            let height = blocks.start + offset;
            let block_in = bounds.inputs(height..height + 1);
            // Skip the coinbase input at the start of the block.
            let spend_count = block_in.len().saturating_sub(1);
            if !block_in.is_empty() {
                input_values.advance(1);
                input_types.advance(1);
                input_refs.advance(1);
            }
            if spend_count == 0 {
                continue;
            }
            let price = prices[height];
            for _ in 0..spend_count {
                let value = input_values.next().expect("aligned input value");
                let ty = input_types.next().expect("aligned input type");
                let reference = input_refs.next().expect("aligned input reference");
                debug_assert!(!reference.is_coinbase());
                let origin = output_heights
                    .get(reference)
                    .ok_or_else(|| Error::NotFound("spent output creation height".into()))?;
                block_delta
                    .spends
                    .add(value, ty, prices[usize::from(origin)], price);
                if unlikely(ty == OutputType::UnknownScript)
                    && is_post_quantum(indexer, reference)?
                {
                    block_delta.post_quantum.spend(value);
                }
            }
        }
        debug_assert_eq!(input_refs.position(), in_range.end);
    }

    Ok(())
}

fn apply_block_delta(
    vecs: &mut Vecs,
    states: &mut UTXOStates,
    height: Height,
    prices: &[Cents],
    delta: &BlockDelta,
) {
    let price = prices[usize::from(height)];
    states.apply_block(delta, price);
    remove_overwritten(height, states, prices);
    vecs.cohorts.push(states, price);
    states
        .type_
        .iter_mut()
        .chain(states.amount_range.iter_mut())
        .for_each(|s| s.reset_block());
    states.post_quantum_script.reset_block();
}
