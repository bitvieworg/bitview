use std::{iter::repeat_n, time::Instant};

use bitview_compute::{undo_chunks, undo_tail_start};
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{Index40, TxInIndex, TxOutIndex};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::Height;
use tracing::{info, warn};
use vecdb::{AnyVec, ReadableVec, Stamp, VecIndex, free_space};

use super::{Vecs, bootstrap, index::LateSpend};

impl Vecs {
    pub(crate) fn compute(
        &mut self,
        indexer: &Indexer,
        mappings: &MappingsVecs,
        exit: &Exit,
    ) -> Result<()> {
        let starting_lengths = indexer.compute_start();

        let dep_version = indexer.vecs().inputs.txout_index.version()
            + indexer.vecs().outputs.first_txout_index.version()
            + indexer.vecs().inputs.first_txin_index.version()
            + indexer.vecs().outputs.value.version();
        {
            let _lock = exit.lock();
            if bootstrap::is_incomplete(self) {
                let spends = &mut self.spending_txin_index;
                indexer.rewrite_from(Height::ZERO, || spends.reset())?;
            }
            self.spending_txin_index
                .validate_computed_version_or_reset(dep_version)?;
        }
        let end = indexer.vecs().blocks.blockhash.len();
        if end == 0 {
            return Ok(());
        }

        let min_txout_index = {
            let _lock = exit.lock();
            // Zero means uninitialized; every checkpoint counts completed blocks.
            let starting_stamp = Stamp::from(starting_lengths.height.incremented());
            if self.spending_txin_index.stamp() >= starting_stamp {
                // Spends are rewritten in place: readers first fall back to the prefix the
                // rewrite keeps, where the rollback lands (a stamp counts completed blocks), or
                // genesis when it cannot land in `tail` and the index rebuilds.
                let spends = &mut self.spending_txin_index;
                if starting_stamp > spends.base_stamp()
                    && let Some(landing) = spends.tail_rollback_landing(starting_stamp)?
                {
                    let landing_height = Height::from(landing);
                    let landing_txin = indexer
                        .vecs()
                        .inputs
                        .first_txin_index
                        .collect_one(landing_height)
                        .unwrap_or(starting_lengths.txin_index);
                    indexer.rewrite_from(landing_height, || {
                        let landed = spends.rollback_before(starting_stamp, landing_txin)?;
                        debug_assert_eq!(landed, landing, "rollback lands where it planned");
                        Ok(())
                    })?;
                } else {
                    warn!("Could not roll back spent outputs; rebuilding");
                    indexer.rewrite_from(Height::ZERO, || spends.reset())?;
                }
            }
            let min_txout_index = self
                .spending_txin_index
                .len()
                .min(starting_lengths.txout_index.to_usize());

            if min_txout_index < self.spending_txin_index.base_len() {
                warn!("Truncating past frozen spent outputs base; rebuilding");
                let spends = &mut self.spending_txin_index;
                indexer.rewrite_from(Height::ZERO, || spends.reset())?;
                0
            } else {
                self.spending_txin_index
                    .truncate_tail_if_needed(min_txout_index)?;
                self.spending_txin_index
                    .truncate_late_at(starting_lengths.txin_index)?;
                min_txout_index
            }
        };

        // The block holding output `min_txout_index`. Below the starting lengths it lies under
        // the starting height, in the prefix a reorg keeps, which the mappings already resolve.
        let first_txout_index_vec = &indexer.vecs().outputs.first_txout_index;
        let min_height = if min_txout_index >= starting_lengths.txout_index.to_usize() {
            starting_lengths.height.to_usize()
        } else {
            mappings
                .output_heights
                .get(TxOutIndex::from(min_txout_index))
                .unwrap()
                .to_usize()
        };
        debug_assert!(
            min_height <= starting_lengths.height.to_usize(),
            "txouts min_height ({min_height}) exceeds starting_lengths.height ({})",
            starting_lengths.height
        );

        // It writes the whole index again beside the old one. Put off where the disk lacks the room, as only the memory of
        // those spends asks for it: 4 bytes an output, 2.5 for the new one (10 GB at block 981,000) and the rest left free.
        if self.spending_txin_index.late_spends_len() > bootstrap::MAX_LATE_SPENDS
            && free_space(&self.spending_txin_index.db_path())? > 4 * self.spending_txin_index.len() as u64
        {
            self.spending_txin_index
                .refreeze(indexer, dep_version, min_height, exit)?;
        }

        let first_txout_index_data = first_txout_index_vec.collect_range_at(min_height, end);
        let first_txin_index_data = indexer
            .vecs()
            .inputs
            .first_txin_index
            .collect_range_at(min_height, end);
        let first_txout = |height: usize| first_txout_index_data[height - min_height].to_usize();
        let first_txin = |height: usize| first_txin_index_data[height - min_height].to_usize();
        let txin_index_to_txout_index = &*indexer.vecs().inputs.txout_index;

        let mut start = min_height;
        let tail = undo_tail_start(&(start..end));
        if self.spending_txin_index.is_empty()
            && first_txin(tail) > 0
            && first_txout(tail) > bootstrap::MIN_OUTPUTS
        {
            // Freeze everything below the protected tail into the compressed PCO `base`.
            // An empty vector always starts at height zero.
            bootstrap::build(
                self,
                txin_index_to_txout_index,
                first_txin(tail),
                first_txout(tail),
                Stamp::from(Height::from(tail)),
                exit,
            )?;
            start = tail;
        }
        let base_len = self.spending_txin_index.base_len();
        for (blocks, with_changes) in undo_chunks(start..end) {
            let txout_end = if blocks.end == end {
                indexer.vecs().outputs.value.len()
            } else {
                first_txout(blocks.end)
            };
            // Staged in memory only: written stamped once all spends in the chunk are collected
            // (immediately for bulk chunks, or in `write_published_state` for the tip).
            let len = self.spending_txin_index.len();
            self.spending_txin_index
                .extend_tail(repeat_n(Index40::new(TxInIndex::UNSPENT), txout_end - len));

            let txin_start = first_txin(blocks.start);
            let txin_end = if blocks.end == end {
                txin_index_to_txout_index.len()
            } else {
                first_txin(blocks.end)
            };

            // Appended tail outputs are still in memory; stored tail updates need sorting, and
            // spends targeting frozen `base` outputs append to `late_spends`.
            let mut stored_tail_updates = Vec::new();
            let mut late_updates = Vec::new();
            let tail_stored_len = self.spending_txin_index.tail_stored_len();
            let tail_pushed = self.spending_txin_index.tail_pushed_mut();
            let mut j = txin_start;
            txin_index_to_txout_index.for_each_range_at(
                txin_start,
                txin_end,
                |txout_index: TxOutIndex| {
                    if !txout_index.is_coinbase() {
                        let txin_index = Index40::new(TxInIndex::from(j));
                        let index = txout_index.to_usize();
                        if index < base_len {
                            late_updates.push(LateSpend::new(txout_index, txin_index));
                        } else {
                            let local = index - base_len;
                            if local < tail_stored_len {
                                stored_tail_updates.push((TxOutIndex::from(local), txin_index));
                            } else {
                                tail_pushed[local - tail_stored_len] = txin_index;
                            }
                        }
                    }
                    j += 1;
                },
            );

            stored_tail_updates.sort_unstable_by_key(|(txout_index, _)| *txout_index);
            let stamp = Stamp::from(Height::from(blocks.end));

            // Tip writes (including post-reorg) defer the scattered in-place write until after
            // publish; `stage_tip_chunk` exposes both restored rollback slots and new spends to
            // read-only clones from RAM while the post-publish checkpoint runs.
            if blocks.end == end && with_changes {
                self.spending_txin_index
                    .stage_tip_chunk(&late_updates, stored_tail_updates)?;
                self.unpublished = Some(stamp);
                continue;
            }

            {
                let _lock = exit.lock();
                self.spending_txin_index.commit_chunk(
                    &late_updates,
                    stored_tail_updates,
                    stamp,
                    with_changes,
                )?;
            }
            exit.check()?;
            if !with_changes {
                info!(
                    "Indexing spent outputs: {:.0}%",
                    blocks.end as f64 / end as f64 * 100.0
                );
            }
        }
        Ok(())
    }

    /// Writes the tip spends staged during `compute`, after the update has published.
    pub(crate) fn write_published_state(&mut self) -> Result<()> {
        let Some(stamp) = self.unpublished.take() else {
            return Ok(());
        };
        let start = Instant::now();
        self.spending_txin_index.write_published(stamp)?;
        info!("Wrote spent outputs in {:.2?}", start.elapsed());
        Ok(())
    }
}
