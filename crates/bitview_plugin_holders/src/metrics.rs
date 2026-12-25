use std::borrow::Borrow;

use bitview_cohort::{AgeAggregateId, BuildMember, UpdateMember};
use bitview_distribution::metrics::{
    UtxoViews,
    holding::{Capital, Supply, Unrealized},
};
use bitview_traversable::Traversable;
use bitview_error::{Error, Result};
use vecdb::{Rw, StorageMode};

use crate::{
    activity::Activity,
    adjusted_sopr::AdjustedRealized,
    capital::SharedCapital,
    cost_basis::CostBasis,
    realized::Realized,
    section::{CohortCompute, Imports, Rest, Section, ViewSection},
    supply::SharedSupply,
};

/// The sections that differ by holder group: what [`Metrics`] holds as its supply, capital and
/// realized flows.
pub trait Kind {
    /// The client type name of its metrics, published so: all coins' own, the others' the creation
    /// cohort's they share a shape with.
    const CLIENT: &'static str;
    type Supply;
    type Capital;
    type Realized<M: StorageMode>;
}

/// All coins: no shares of all (100% throughout).
pub struct All;
/// The groups holding outputs under an hour old but not all (`sth`, `under_4m`, `under_6m`):
/// shares of all and aSOPR.
pub struct Young;
/// The groups holding no output under an hour old (`lth`, `over_4m`, `over_6m`): shares of all,
/// no aSOPR (it equals their SOPR).
pub struct Old;

impl Kind for All {
    const CLIENT: &'static str = "Metrics";
    type Supply = Supply;
    type Capital = Capital;
    type Realized<M: StorageMode> = AdjustedRealized<M>;
}
impl Kind for Young {
    const CLIENT: &'static str = "CreationCohort";
    type Supply = SharedSupply;
    type Capital = SharedCapital;
    type Realized<M: StorageMode> = AdjustedRealized<M>;
}
impl Kind for Old {
    const CLIENT: &'static str = "CreationCohort";
    type Supply = SharedSupply;
    type Capital = SharedCapital;
    type Realized<M: StorageMode> = Realized<M>;
}

/// A holder group's series, its sections by its [`Kind`].
#[derive(Traversable)]
#[traversable(client = K::CLIENT)]
pub struct Metrics<K: Kind, M: StorageMode = Rw> {
    #[traversable(group = Supply)]
    pub supply: K::Supply,
    #[traversable(group = Capital)]
    pub capital: K::Capital,
    #[traversable(group = Utxos)]
    utxos: UtxoViews,
    #[traversable(group = Activity)]
    pub activity: Activity<M>,
    #[traversable(group = Realized)]
    pub realized: K::Realized<M>,
    #[traversable(group = Unrealized)]
    unrealized: Unrealized,
    #[traversable(group = CostBasis)]
    pub cost_basis: CostBasis,
}

impl<K: Kind> BuildMember<Imports<'_>> for Metrics<K>
where
    K::Supply: ViewSection + Borrow<Supply>,
    K::Capital: ViewSection,
    K::Realized<Rw>: Section,
{
    type Error = Error;
    fn build(id: AgeAggregateId, cx: &Imports) -> Result<Self> {
        let Imports {
            db,
            v,
            mappings,
            windows,
            cost_basis,
            ..
        } = *cx;
        let c = id.select(cx.columns);
        let supply = K::Supply::build(id, cx);
        let cost_basis = CostBasis::new(
            id,
            v,
            c,
            &supply.borrow().total.usd.height,
            mappings,
            cost_basis,
        );
        Ok(Self {
            supply,
            capital: ViewSection::build(id, cx),
            utxos: UtxoViews::new(
                |metric| id.metric_name(metric),
                v,
                v,
                &c.count,
                &c.spent_count,
                mappings,
                windows,
            ),
            activity: Activity::import(db, id, v, c, mappings, windows)?,
            realized: Section::import(id, cx)?,
            unrealized: Unrealized::new(
                |metric| id.metric_name(metric),
                v,
                &c.unrealized_profit,
                &c.unrealized_loss,
                &c.supply,
                cx.spot,
                mappings,
            ),
            cost_basis,
        })
    }
}

impl<K: Kind> UpdateMember<Rest<'_>> for Metrics<K>
where
    K::Realized<Rw>: Section,
{
    type Error = Error;
    /// Derives the group's series from its columns after the block loop.
    fn update(&mut self, id: AgeAggregateId, rest: &Rest) -> Result<()> {
        let Rest {
            from,
            columns,
            exit,
        } = *rest;
        let Self {
            activity,
            realized,
            ..
        } = self;
        activity.compute(from, exit)?;
        let cx = CohortCompute {
            from,
            c: id.select(columns),
            activity,
            exit,
        };
        realized.compute(&cx)
    }
}
