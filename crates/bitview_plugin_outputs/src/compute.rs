use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_plugin_mappings::HeightOfVec;
use bitview_primitives::{Count32, TxInIndex, TxOutIndex};
use bitview_vecs::{CachedSeries, PerBlockFullFromCumulative, ValuePerBlockCumulativeRolling};
use brk_error::Result;
use brk_types::Sats;
use rayon::join;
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
        context.exit().park_if_shutting_down();
        let db = self.db;
        let spent = self.compute_inner(dependencies, context)?;
        context.compact_database(db);
        Ok(spent.spending_txin_height())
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
        let Self {
            spent,
            count,
            types,
            op_return_value,
            pubkeys,
            ..
        } = self;
        let exit = context.exit();
        let start = indexer.compute_start().height;

        // Each walk over every output in place (see `dispatch::spread`).
        spent.compute(indexer, mappings, exit)?;
        count.compute(start, &mappings.lookback.window_starts(), exit)?;
        let (counts, fiat) = join(
            || types.compute(indexer, exit),
            || op_return_value.compute_cents(start, &price.spot.cents.height, exit),
        );
        counts?;
        fiat?;
        for output in types.values.iter_mut() {
            output
                .value
                .compute_cents(start, &price.spot.cents.height, exit)?;
        }
        pubkeys.compute(start, &indexer.vecs().transactions.counters, exit)?;
        Ok(spent)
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
        let Dependencies { indexer, .. } = dependencies;
        let Vecs {
            db,
            creations,
            spent,
            count,
            types,
            op_return_value,
            unspendable_value,
            coinbase,
            pubkeys,
            ..
        } = self;
        let exit = context.exit();
        let start = indexer.compute_start().height;
        let outputs = &indexer.vecs().outputs;

        // Price-independent output facts; require neither Inputs nor transaction analysis.
        value::compute_sats(
            value::Targets {
                op_return: &mut op_return_value.cumulative.sats.height,
                unspendable_value,
                values: &mut types.values,
                coinbase,
            },
            creations,
            usize::from(start)..outputs.first_txout_index.len(),
            indexer,
            exit,
        )?;
        db.flush();
        Ok((
            creations,
            unspendable_value,
            Tail {
                db,
                spent,
                count,
                types,
                op_return_value,
                pubkeys,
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
