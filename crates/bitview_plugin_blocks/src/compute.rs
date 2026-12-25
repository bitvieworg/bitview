use bitview_compute::try_join;
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_primitives::{Count, HASHES_PER_DIFFICULTY, Work};
use bitview_error::Result;
use bitview_primitives::SigOps;

use super::Vecs;
use crate::Dependencies;

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let Dependencies { indexer, mappings } = dependencies;
        let exit = context.exit();
        let starting_height = indexer.compute_start().height;
        let window_starts = mappings.lookback.window_starts();
        let blocks = &indexer.vecs().blocks;

        // Interval, size, weight and sigop cost are independent.
        let Vecs {
            interval,
            size,
            weight,
            sigop_cost,
            empty_count,
            work,
            version_signals,
            coinbase_locktime,
            ..
        } = self;
        try_join(
            || {
                try_join(
                    || interval.compute(starting_height, mappings, exit),
                    || {
                        sigop_cost.compute_cumulative_sum_from_indexes(
                            starting_height,
                            &indexer.vecs().transactions.first_tx_index,
                            &mappings.height.tx_index_count,
                            &indexer.vecs().transactions.row,
                            |row| SigOps::from(row.total_sigop_cost),
                            exit,
                        )
                    },
                )
            },
            || {
                try_join(
                    || size.compute(starting_height, &window_starts, &*blocks.size, exit),
                    || weight.compute(starting_height, &window_starts, &*blocks.weight, exit),
                )
            },
        )?;

        empty_count.compute_cumulative_transformed(
            starting_height,
            &mappings.height.tx_index_count,
            |txs| Count::from(u64::from(txs) == 1),
            exit,
        )?;
        version_signals.compute(indexer, starting_height, exit)?;
        coinbase_locktime.compute(indexer, starting_height, exit)?;
        work.compute_cumulative_transformed(
            starting_height,
            &blocks.difficulty,
            |difficulty| Work::from(f64::from(difficulty) * HASHES_PER_DIFFICULTY),
            exit,
        )?;
        Ok(())
    }
}
