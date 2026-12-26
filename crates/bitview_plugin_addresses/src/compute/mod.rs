mod block_loop;
mod bulk;
mod readers;
mod write;
pub use block_loop::{ReplayEnv, process_chunk};
pub use bulk::process_bulk_from_zero;
pub use readers::{AddrReaders, Workspace};
pub(crate) use write::UnpublishedState;

use bitview_compute::{WRITE_INTERVAL, undo_tail_start};
use bitview_distribution::replay::{self, Replay};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_error::Result;

use vecdb::AnyStoredVec;

use crate::{Dependencies, Vecs, room};

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(&mut self, deps: Dependencies<'_>, context: UpdateContext<'_>) -> Result<()> {
        debug_assert!(
            self.unpublished_state.is_none(),
            "every update writes the state it staged; one that fails ends the process"
        );
        let version = deps.version();
        let Dependencies {
            indexer,
            mappings,
            price,
        } = deps;
        let prices = price.by_height();
        let exit = context.exit();
        // (Another version of what it reads, the price for one, replaces it as its own does.)
        if self.checkpoint_len() > 0 && !self.state.p2pkh.any_is_computed_from(version) {
            room::ask(room::rows(indexer), self.db.path(), room::BEFORE_REPLACING, room::WHY)?;
        }
        replay::run(
            self,
            version,
            indexer,
            prices,
            exit,
            |vecs, addrs, heights| {
                let output_heights = mappings.output_heights.load_full();
                let mut workspace = Workspace::new(indexer, mappings, &output_heights);
                // The bulk, then the protected tail, written with its undo: an ordinary update is
                // the tail alone. From genesis, the 3-pass partition-major bulk engine radix-spools
                // events into partition-local slices on disk (room.rs), replays them through a
                // bounded sliding-window pipeline while flushing `vecs.state` and `vecs.types`, and
                // emits the remaining series in chronological time slices; incremental catch-ups
                // use the bounded cache and flush every `WRITE_INTERVAL` blocks.
                let env = ReplayEnv {
                    indexer,
                    mappings,
                    prices,
                    exit,
                    progress: context.progress(),
                };
                let tail = undo_tail_start(&heights);
                let bulk_start = if heights.start == 0 && tail > 0 {
                    process_bulk_from_zero(vecs, addrs, env, &mut workspace.columns, tail)?;
                    tail
                } else {
                    heights.start
                };
                let chunks = [
                    (bulk_start..tail, false),
                    (tail..heights.end, heights.end > 1),
                ];
                for (blocks, tail) in chunks {
                    let mut from = blocks.start;
                    while from < blocks.end {
                        from = process_chunk(
                            vecs,
                            addrs,
                            env,
                            &mut workspace,
                            from..blocks.end.min(from + WRITE_INTERVAL),
                            tail,
                        )?;
                        exit.check()?;
                    }
                }
                Ok(())
            },
        )?;
        self.compute_days(indexer, mappings, exit)
    }
}
