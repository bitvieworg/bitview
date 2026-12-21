use bitview_compute::{run_tail, try_join};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_primitives::Count16;
use bitview_vecs::PerBlockFullFromCumulative;
use bitview_error::Result;
use bitview_primitives::Height;
use statedb::Spends;
use vecdb::{AnyVec, Database};

use super::{TypesVecs, Vecs};
use crate::{Dependencies, counts::CountsTail};

/// The non-critical-path work of `inputs`, returned by [`Vecs::compute_spends`] so a composition
/// can unblock `utxo_set` while input type counts and counters run in parallel.
pub struct Tail<'a> {
    db: &'a Database,
    count: &'a mut PerBlockFullFromCumulative<Count16>,
    types: &'a mut TypesVecs,
    counts: CountsTail<'a>,
}

impl<'a> Tail<'a> {
    pub const fn database(&self) -> &'a Database {
        self.db
    }

    pub fn compute(self, dependencies: Dependencies<'_>, context: UpdateContext<'_>) -> Result<()> {
        run_tail(
            self.db,
            context.exit(),
            || self.compute_inner(dependencies, context),
            |db| context.compact_database(db),
        )
    }

    fn compute_inner(
        self,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let indexer = dependencies.indexer;
        let exit = context.exit();
        let start = indexer.compute_start().height;
        // The walk over every input in place (see `dispatch::spread`), the per-block counts
        // beside it.
        try_join(
            || self.types.compute(indexer, exit),
            || {
                self.count
                    .compute(start, &dependencies.mappings.lookback.window_starts(), exit)?;
                self.counts.compute(indexer, start, exit)
            },
        )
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
        let indexer = dependencies.indexer;
        let (ages, counts) = self.counts.split();
        crate::spends::compute(
            &mut self.spends,
            indexer,
            dependencies.mappings,
            indexer.compute_start().height,
            Height::from(indexer.vecs().blocks.blockhash.len()),
            ages,
            context.exit(),
        )?;
        Ok((
            &self.spends,
            Tail {
                db: &self.db,
                count: &mut self.count,
                types: &mut self.types,
                counts,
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
