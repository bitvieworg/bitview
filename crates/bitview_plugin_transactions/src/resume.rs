use std::ops::Range;

use bitview_compute::prepare_computed;
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::Version;
use vecdb::{AnyStoredVec, AnyVec, ReadableVec, VecIndex};

/// Resumes a pass over whole blocks that writes per-transaction (`txs`) and per-block
/// (`blocks`) outputs at the first block either group lacks, bounded by the indexer's
/// published lengths. Validates every output against `version`, then truncates both groups to
/// that block and persists the truncation, even with nothing left to compute.
///
/// Returns the blocks left and the transactions left, each up to the indexer's end.
pub(crate) fn prepare_blocks(
    txs: &mut [&mut dyn AnyStoredVec],
    blocks: &mut [&mut dyn AnyStoredVec],
    version: Version,
    indexer: &Indexer,
    mappings: &MappingsVecs,
    exit: &Exit,
) -> Result<(Range<usize>, Range<usize>)> {
    let starting = indexer.compute_start();
    let source = &indexer.vecs().transactions;
    let (end_tx, end_height) = (source.row.len(), source.first_tx_index.len());
    let tx_len = prepare_computed(&mut *txs, version, starting.tx_index.to_usize(), exit)?;
    let block_len = prepare_computed(&mut *blocks, version, starting.height.to_usize(), exit)?;
    let start = block_len.min(
        mappings
            .tx_heights
            .resume_height(tx_len, end_tx, end_height),
    );
    let start_tx = source
        .first_tx_index
        .collect_one_at(start)
        .map_or(end_tx, |tx| tx.to_usize());
    let _lock = exit.lock();
    for vec in txs.iter_mut() {
        vec.any_truncate_if_needed_at(start_tx)?;
        vec.write()?;
    }
    for vec in blocks.iter_mut() {
        vec.any_truncate_if_needed_at(start)?;
        vec.write()?;
    }
    Ok((start..end_height, start_tx..end_tx))
}
