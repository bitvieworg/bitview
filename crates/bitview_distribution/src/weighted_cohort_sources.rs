use bitview_cohort::{AgeAggregate, AgeAggregateId};
use bitview_compute::WeightedCohortState;
use bitview_traversable::Traversable;
use bitview_vecs::{BY_DOLLAR_RATIO_VERSION, CachedSeries, IndexSources, import_cached, import_windowed};
use bitview_error::Result;
use bitview_primitives::{Cents, PriceRatio, Sats, Version};
use vecdb::{Database, PcoVecValue, Rw, StorageMode, WritableVec};

use crate::metrics::{SplitColumns, holding::StoredSide};

/// Height-indexed sources of every aggregate cohort's weighted side (awake, mobile). The other side
/// (dormant, immobile) is the rest of the cohort's supply. The model owns the weights; the public
/// views are [`crate::metrics::WeightedCohort`]'s.
#[derive(Traversable)]
pub struct WeightedCohortSources<M: StorageMode = Rw> {
    pub weighted_supply: AgeAggregate<CachedSeries<Sats, M>>,
    pub weighted_supply_in_loss: AgeAggregate<CachedSeries<Sats, M>>,
    pub weighted_realized_cap: AgeAggregate<CachedSeries<Cents, M>>,
    pub weighted_realized_price: AgeAggregate<CachedSeries<Cents, M>>,
    pub weighted_capitalized_price: AgeAggregate<CachedSeries<Cents, M>>,
    pub(crate) weighted_capitalized_ratio: AgeAggregate<CachedSeries<PriceRatio, M>>,
    pub weighted_capital_in_profit: AgeAggregate<CachedSeries<Cents, M>>,
    pub weighted_capital_in_loss: AgeAggregate<CachedSeries<Cents, M>>,
    pub weighted_unrealized_profit: AgeAggregate<CachedSeries<Cents, M>>,
    pub weighted_unrealized_loss: AgeAggregate<CachedSeries<Cents, M>>,
}

impl<M: StorageMode> WeightedCohortSources<M> {
    /// The weighted side's split of one group.
    pub fn split(&self, id: AgeAggregateId) -> SplitColumns<'_, M> {
        SplitColumns {
            supplies: [
                id.select(&self.weighted_supply),
                id.select(&self.weighted_supply_in_loss),
            ],
            stored: StoredSide::Loss,
            capitals: [
                id.select(&self.weighted_capital_in_profit),
                id.select(&self.weighted_capital_in_loss),
            ],
            unrealized: [
                id.select(&self.weighted_unrealized_profit),
                id.select(&self.weighted_unrealized_loss),
            ],
        }
    }
}

impl WeightedCohortSources {
    /// `weighted` names the side: `awake` gives `sth_awake_supply_sats`.
    pub fn import(
        db: &Database,
        weighted: &str,
        version: Version,
        indexes: &IndexSources,
    ) -> Result<Self> {
        let side = |metric: &str| format!("{weighted}_{metric}");
        Ok(Self {
            weighted_supply: import_windowed_aggregate(
                db,
                &side("supply_sats"),
                version,
                indexes,
            )?,
            weighted_supply_in_loss: import_aggregate(
                db,
                &side("supply_in_loss_sats"),
                version,
                indexes,
            )?,
            weighted_realized_cap: import_windowed_aggregate(
                db,
                &side("realized_cap_cents"),
                version,
                indexes,
            )?,
            weighted_realized_price: import_aggregate(
                db,
                &side("realized_price_cents"),
                version,
                indexes,
            )?,
            weighted_capitalized_price: import_aggregate(
                db,
                &side("capitalized_price_cents"),
                version,
                indexes,
            )?,
            weighted_capitalized_ratio: import_aggregate(
                db,
                &side("cost_basis_by_dollar_avg_ratio_ppm"),
                version + BY_DOLLAR_RATIO_VERSION,
                indexes,
            )?,
            weighted_capital_in_profit: import_aggregate(
                db,
                &side("capital_in_profit_cents"),
                version,
                indexes,
            )?,
            weighted_capital_in_loss: import_aggregate(
                db,
                &side("capital_in_loss_cents"),
                version,
                indexes,
            )?,
            weighted_unrealized_profit: import_aggregate(
                db,
                &side("unrealized_profit_cents"),
                version,
                indexes,
            )?,
            weighted_unrealized_loss: import_aggregate(
                db,
                &side("unrealized_loss_cents"),
                version,
                indexes,
            )?,
        })
    }

    pub fn push(&mut self, states: &AgeAggregate<WeightedCohortState>, spot: Cents) {
        for &id in AgeAggregateId::ALL {
            let state = id.select(states);
            id.select_mut(&mut self.weighted_supply)
                .push(state.weighted_supply());
            id.select_mut(&mut self.weighted_supply_in_loss)
                .push(state.supply_in_loss());
            id.select_mut(&mut self.weighted_realized_cap)
                .push(state.realized_cap());
            id.select_mut(&mut self.weighted_realized_price)
                .push(state.realized_price());
            id.select_mut(&mut self.weighted_capitalized_price)
                .push(state.capitalized_price());
            id.select_mut(&mut self.weighted_capitalized_ratio)
                .push(state.capitalized_ratio(spot));
            id.select_mut(&mut self.weighted_capital_in_profit)
                .push(state.capital_in_profit());
            id.select_mut(&mut self.weighted_capital_in_loss)
                .push(state.capital_in_loss());
            id.select_mut(&mut self.weighted_unrealized_profit)
                .push(state.unrealized_profit());
            id.select_mut(&mut self.weighted_unrealized_loss)
                .push(state.unrealized_loss());
        }
    }
}

fn import_aggregate<T: PcoVecValue>(
    db: &Database,
    metric: &str,
    version: Version,
    indexes: &IndexSources,
) -> Result<AgeAggregate<CachedSeries<T>>> {
    AgeAggregate::try_from_fn(|id| import_cached(db, &id.metric_name(metric), version, indexes))
}

/// [`import_aggregate`] for a metric trailing windows are made from.
fn import_windowed_aggregate<T: PcoVecValue>(
    db: &Database,
    metric: &str,
    version: Version,
    indexes: &IndexSources,
) -> Result<AgeAggregate<CachedSeries<T>>> {
    AgeAggregate::try_from_fn(|id| import_windowed(db, &id.metric_name(metric), version, indexes))
}
