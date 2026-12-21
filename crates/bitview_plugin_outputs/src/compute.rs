use bitview_compute::{run_tail, try_join};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_plugin_mappings::HeightOfVec;
use bitview_primitives::{Count32, TxInIndex, TxOutIndex};
use bitview_vecs::{CachedSeries, PerBlockFullFromCumulative, ValuePerBlockCumulativeRolling};
use bitview_error::Result;
use bitview_primitives::Sats;
use statedb::Creations;
use vecdb::{AnyVec, Database};

use super::{Pubkeys, SpentVecs, TypesVecs, Vecs, value};
use crate::Dependencies;

/// The non-critical-path work of `outputs`, returned by [`Vecs::compute_creations`] so a
/// composition can unblock `utxo_set` while spent outputs, type counts, fiat values and counters
/// run in parallel.
pub struct Tail<'a> {
    db: &'a Database,
    spent: &'a mut SpentVecs,
    count: &'a mut PerBlockFullFromCumulative<Count32>,
    types: &'a mut TypesVecs,
    op_return_value: &'a mut ValuePerBlockCumulativeRolling,
    pubkeys: &'a mut Pubkeys,
}

impl<'a> Tail<'a> {
    pub const fn database(&self) -> &'a Database {
        self.db
    }

    /// Computes the remaining output series and returns the spent-output height lookup for
    /// downstream consumers (such as `patoshi`).
    pub fn compute(
        self,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<&'a HeightOfVec<TxOutIndex, TxInIndex>> {
        run_tail(
            self.db,
            context.exit(),
            || {
                Ok(self
                    .compute_inner(dependencies, context)?
                    .spending_txin_height())
            },
            |db| context.compact_database(db),
        )
    }

    fn compute_inner(
        self,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<&'a SpentVecs> {
        let Dependencies {
            indexer,
            mappings,
            price,
        } = dependencies;
        let exit = context.exit();
        let start = indexer.compute_start().height;
        let spot_cents = &price.spot.cents.height;

        // Each walk over every output in place (see `dispatch::spread`).
        self.spent.compute(indexer, mappings, exit)?;
        self.count
            .compute(start, &mappings.lookback.window_starts(), exit)?;
        try_join(
            || self.types.compute(indexer, exit),
            || self.op_return_value.compute_cents(start, spot_cents, exit),
        )?;
        for output in self.types.values.iter_mut() {
            output.value.compute_cents(start, spot_cents, exit)?;
        }
        self.pubkeys
            .compute(start, &indexer.vecs().transactions.counters, exit)?;
        Ok(self.spent)
    }
}

impl Vecs {
    /// Computes the creation journal and price-independent output sats/unspendable totals,
    /// returning them beside the plugin's remaining work ([`Tail`]).
    pub fn compute_creations<'a>(
        &'a mut self,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<(&'a Creations, &'a CachedSeries<Sats>, Tail<'a>)> {
        self.db.sync_bg_tasks()?;
        self.compute_creations_inner(dependencies, context)
    }

    fn compute_creations_inner<'a>(
        &'a mut self,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<(&'a Creations, &'a CachedSeries<Sats>, Tail<'a>)> {
        let indexer = dependencies.indexer;
        let start = indexer.compute_start().height;
        let end = indexer.vecs().outputs.first_txout_index.len();

        // Price-independent output facts; require neither Inputs nor transaction analysis.
        value::compute_sats(
            value::Targets {
                op_return: &mut self.op_return_value.cumulative.sats.height,
                unspendable_value: &mut self.unspendable_value,
                values: &mut self.types.values,
                coinbase: &mut self.coinbase,
            },
            &mut self.creations,
            usize::from(start)..end,
            indexer,
            context.exit(),
        )?;
        self.db.flush();
        Ok((
            &self.creations,
            &self.unspendable_value,
            Tail {
                db: &self.db,
                spent: &mut self.spent,
                count: &mut self.count,
                types: &mut self.types,
                op_return_value: &mut self.op_return_value,
                pubkeys: &mut self.pubkeys,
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
        let (_, _, tail) = self.compute_creations_inner(dependencies, context)?;
        tail.compute_inner(dependencies, context)?;
        Ok(())
    }
}
