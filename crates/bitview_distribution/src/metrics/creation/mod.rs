//! Metric bundles for age, halving-epoch, creation-year and entry-price cohorts. The owning plugin
//! classifies and replays.

mod activity;
mod capital;
mod realized;
mod supply;
mod unrealized;

pub use activity::CreationActivity;
pub use capital::CreationCapital;
pub use realized::CreationRealized;
pub use supply::CreationSupply;
pub use unrealized::CreationUnrealized;

use bitview_cohort::{CohortContext, CohortId};
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_traversable::Traversable;
use bitview_vecs::{LazyWindowStartVec, shapes::Windows};
use bitview_error::Result;
use bitview_primitives::{Cents, Height, Version};
use vecdb::{Database, ReadableBoxedVec, Rw, StorageMode};

use super::{CohortCostBasis, ShareTotals, SplitColumns, StoredUtxos, holding::StoredSide};
use crate::state::{SplitCohortState, RealizedOps};

#[derive(Traversable)]
pub struct CreationCohort<M: StorageMode = Rw> {
    #[traversable(group = Supply)]
    pub supply: CreationSupply<M>,
    #[traversable(group = Capital)]
    pub capital: CreationCapital<M>,
    #[traversable(group = Utxos)]
    pub utxos: StoredUtxos<M>,
    #[traversable(group = Activity)]
    pub activity: CreationActivity<M>,
    #[traversable(group = Realized)]
    pub realized: CreationRealized<M>,
    #[traversable(group = Unrealized)]
    pub unrealized: CreationUnrealized<M>,
    #[traversable(group = CostBasis)]
    cost_basis: CohortCostBasis<M>,
}

impl<M: StorageMode> CreationCohort<M> {
    pub fn split(&self) -> SplitColumns<'_, M> {
        SplitColumns {
            supplies: [&self.supply.total.stored, &self.supply.in_profit.stored],
            stored: StoredSide::Profit,
            capitals: [&self.capital.in_profit.stored, &self.capital.in_loss.stored],
            unrealized: [&self.unrealized.profit.stored, &self.unrealized.loss.stored],
        }
    }
}

impl CreationCohort {
    pub fn import(
        db: &Database,
        cohort: CohortId,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        spot_price: &ReadableBoxedVec<Height, Cents>,
        totals: ShareTotals<'_>,
    ) -> Result<Self> {
        let name = |metric: &str| CohortContext::Utxo.metric_name(cohort, metric);
        Ok(Self {
            supply: CreationSupply::import(
                db,
                cohort,
                version,
                mappings,
                window_starts,
                spot_price,
                totals.supply,
            )?,
            capital: CreationCapital::import(
                db,
                cohort,
                version,
                mappings,
                window_starts,
                totals.capital,
            )?,
            utxos: StoredUtxos::import(db, name, version, mappings, window_starts)?,
            activity: CreationActivity::import(db, cohort, version, mappings, window_starts)?,
            realized: CreationRealized::import(db, cohort, version, mappings, window_starts)?,
            unrealized: CreationUnrealized::import(db, cohort, version, mappings)?,
            cost_basis: CohortCostBasis::import(db, name, version, mappings)?,
        })
    }

    /// Appends the block's values at the block's spot `price`.
    #[inline(always)]
    pub fn push<R: RealizedOps>(&mut self, state: &mut SplitCohortState<R>, price: Cents) {
        let profitability = state.compute_unrealized_state(price);
        let realized = state.realized_block_data();
        self.supply.push(state.supply.value, &profitability);
        self.capital.push(realized.cap, &profitability);
        self.unrealized.push(&profitability);
        self.utxos.push(state.output_counts());
        self.activity
            .push(state.sent, state.coindays_destroyed(), price);
        self.realized.push(&realized);
        self.cost_basis.push(realized.price());
    }
}
