mod block_loop;
mod write;
use block_loop::BlockReplay;

use bitview_compute::undo_chunks;
use bitview_distribution::replay;
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_error::Result;
use bitview_primitives::Height;

use crate::{Dependencies, Vecs};

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(&mut self, deps: Dependencies<'_>, context: UpdateContext<'_>) -> Result<()> {
        let version = deps.version();
        let Dependencies {
            indexer,
            mappings,
            price,
        } = deps;
        let prices = price.by_height();
        let exit = context.exit();
        replay::run(
            self,
            version,
            indexer,
            prices,
            exit,
            |vecs, utxos, heights| {
                let output_heights = mappings.output_heights.load_full();
                let mut block_replay = BlockReplay::new(indexer, &output_heights, prices);
                let from = Height::from(heights.start);
                // An ordinary update is one chunk, the protected tail, written with its undo.
                for (blocks, tail) in undo_chunks(heights) {
                    block_replay.process_chunk(vecs, utxos, blocks, tail, exit)?;
                    exit.check()?;
                }
                vecs.amount_gini.compute(&vecs.cohorts.amounts, from, exit)
            },
        )
    }
}
