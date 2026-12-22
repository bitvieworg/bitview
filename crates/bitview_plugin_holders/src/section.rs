use bitview_cohort::{AgeAggregate, AgeAggregateId};
use bitview_compute::NumericValue;
use bitview_distribution::metrics::holding::Share;
use bitview_plugin_mappings::Vecs as Mappings;
use bitview_plugin_profitability::CostBasisVecs;
use bitview_primitives::PartsPerMillion32;
use bitview_vecs::{CachedSeries, LazyWindowStartVec, ops::Quotient, shapes::Windows};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Cents, Height, Sats, Version};
use vecdb::{Database, ReadableBoxedVec, ReadableCloneableVec};

use crate::{activity::Activity, columns::Columns};

/// What the holder groups import from.
pub(crate) struct Imports<'a> {
    pub db: &'a Database,
    pub v: Version,
    pub columns: &'a AgeAggregate<Columns>,
    pub mappings: &'a Mappings,
    pub windows: &'a Windows<&'a LazyWindowStartVec>,
    pub spot: &'a ReadableBoxedVec<Height, Cents>,
    /// All unspent supply, the whole of each group's supply share.
    pub all_supply: &'a ReadableBoxedVec<Height, Sats>,
    pub cost_basis: &'a CostBasisVecs,
    /// The under-an-hour band's cumulative transfer volume in cents, which aSOPR leaves out.
    pub under_1h_volume: &'a CachedSeries<Cents>,
    /// The under-an-hour band's cumulative value destroyed, which aSOPR leaves out.
    pub under_1h_value_destroyed: &'a CachedSeries<Cents>,
}

impl Imports<'_> {
    /// `id`'s share of `whole`, from its column `part`, named `metric` for `id`.
    pub fn share_of_all<T: NumericValue>(
        &self,
        id: AgeAggregateId,
        metric: &str,
        part: &impl ReadableCloneableVec<Height, T>,
        whole: &impl ReadableCloneableVec<Height, T>,
    ) -> Share {
        Share::from_ratio::<T, T, Quotient<PartsPerMillion32>>(
            &id.metric_name(metric),
            self.v,
            part,
            whole,
            self.mappings,
        )
    }
}

/// What the holder groups compute from after the block loop.
pub(crate) struct Rest<'a, S> {
    pub from: Height,
    pub columns: &'a AgeAggregate<Columns>,
    pub spot: &'a S,
    pub exit: &'a Exit,
}

/// What a group's sections compute from after the block loop.
pub(crate) struct CohortCompute<'a> {
    pub from: Height,
    pub c: &'a Columns,
    pub activity: &'a Activity,
    pub exit: &'a Exit,
}

/// A section of a group's series whose shape differs by group and that stores what it computes
/// after the block loop: its realized flows.
pub(crate) trait Section: Sized {
    fn import(id: AgeAggregateId, cx: &Imports) -> Result<Self>;
    fn compute(&mut self, cx: &CohortCompute) -> Result<()>;
}

/// A section of a group's series whose shape differs by group and that is read from the columns
/// alone, so it is built and never computed: its supply and capital.
pub(crate) trait ViewSection {
    fn build(id: AgeAggregateId, cx: &Imports) -> Self;
}
