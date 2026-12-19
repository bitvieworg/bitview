use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_primitives::{Count, Count16};
use bitview_vecs::{CumulativeRolling, PerBlockFullFromCumulative};
use brk_error::Result;
use brk_types::Height;
use rayon::join;
use statedb::Spends;
use vecdb::{AnyVec, Database};

use super::{TypesVecs, Vecs};
use crate::{
    Dependencies,
    counts::{Counts, Revealed, compute_coinbase_witness},
};

/// The non-critical-path work of `inputs`, returned by [`Vecs::compute_spends`] so a composition
/// can unblock `utxo_set` while input type counts and counters run in parallel.
pub struct Tail<'a> {
    db: &'a Database,
    count: &'a mut PerBlockFullFromCumulative<Count16>,
    types: &'a mut TypesVecs,
    revealed: &'a mut Revealed,
    coinbase_witness: &'a mut CumulativeRolling<Count>,
}

impl<'a> Tail<'a> {
    pub const fn database(&self) -> &'a Database {
        self.db
    }

    pub fn compute(self, dependencies: Dependencies<'_>, context: UpdateContext<'_>) -> Result<()> {
        context.exit().park_if_shutting_down();
        let db = self.db;
        self.compute_inner(dependencies, context)?;
        context.compact_database(db);
        Ok(())
    }

    fn compute_inner(
        self,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let Dependencies { indexer, mappings } = dependencies;
        let Self {
            count,
            types,
            revealed,
            coinbase_witness,
            ..
        } = self;
        let exit = context.exit();
        let start = indexer.compute_start().height;
        // The walk over every input in place (see `dispatch::spread`), the per-block counts
        // beside it.
        let (types_result, rest_result) = join(
            || types.compute(indexer, exit),
            || {
                count.compute(start, &mappings.lookback.window_starts(), exit)?;
                revealed.compute(start, &indexer.vecs().transactions.counters, exit)?;
                compute_coinbase_witness(coinbase_witness, indexer, start, exit)
            },
        );
        types_result?;
        rest_result
    }
}

impl Vecs {
    /// Computes the spend journal and spend ages, returning the completed journal beside the
    /// plugin's remaining work ([`Tail`]).
    pub fn compute_spends<'a>(
        &'a mut self,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<(&'a Spends, Tail<'a>)> {
        self.db.sync_bg_tasks()?;
        self.compute_spends_inner(dependencies, context)
    }

    fn compute_spends_inner<'a>(
        &'a mut self,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<(&'a Spends, Tail<'a>)> {
        let Dependencies { indexer, mappings } = dependencies;
        let exit = context.exit();

        let Vecs {
            db,
            spends,
            count,
            types,
            counts,
            ..
        } = self;
        let Counts {
            ages,
            revealed,
            coinbase_witness,
        } = counts;
        crate::spends::compute(
            spends,
            indexer,
            mappings,
            indexer.compute_start().height,
            Height::from(indexer.vecs().blocks.blockhash.len()),
            ages,
            exit,
        )?;
        Ok((
            spends,
            Tail {
                db,
                count,
                types,
                revealed,
                coinbase_witness,
            },
        ))
    }
}

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let (_, tail) = self.compute_spends_inner(dependencies, context)?;
        tail.compute_inner(dependencies, context)
    }
}
