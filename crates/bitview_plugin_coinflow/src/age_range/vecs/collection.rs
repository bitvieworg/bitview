use bitview_cohort::AgeRange;
use bitview_primitives::{BoundedRatio, Float, PerDay, Ratio};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{CachedSeries, LazyPerBlock, PerBlock};
use bitview_primitives::Height;
use vecdb::{ReadableBoxedVec, ReadableCloneableVec, ReadableVec, Rw, StorageMode};

use super::SideVecs;

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(flatten)]
    pub ranges: AgeRange<RangeVecs<M>>,
}

#[derive(Traversable)]
pub struct RangeVecs<M: StorageMode = Rw> {
    /// Empirical daily spending hazard: cumulative transfer volume in BTC
    /// divided by cumulative coin days created in the range. It estimates the
    /// fraction of the range's supply spent per day; higher values indicate
    /// faster turnover. Undefined (null) when cumulative coin days created is zero.
    #[traversable(lead = "Spending rate: the part of the coins of an age that is spent per day, on average since the start.")]
    pub spending_rate: PerBlock<PerDay, State, M>,
    /// Estimated remaining-lifetime spending exposure, dimensionless. Integration starts at the
    /// midpoint of the currently occupied portion of a finite age range; for the open-ended
    /// over-15-year range, it starts at 15 years. It integrates observed spending hazards (zero
    /// where nothing moved) through subsequent complete, non-empty ranges, then an exponential
    /// tail fitted by duration-weighted regression of log hazard on age. The tail starts from the
    /// spending rate of the oldest complete range with any spending, or of coins over 15 years old
    /// once some have been spent. Returns zero when a decreasing finite tail cannot be fitted. A
    /// larger exposure gives a higher mobility.
    #[traversable(lead = "Spending exposure: the daily rate at which coins of each age are spent, added up day by day from one age through all older ages. Mobility is worked out from it.")]
    pub spending_exposure: PerBlock<Float, State, M>,
    /// Mobility: how much the range's coins count in the economy at the time.
    /// Near one, they count almost in full; near zero, they carry little weight
    /// then, but can still move. Undefined (null) until the first coin reaches
    /// the age. Nonpositive spending exposure returns zero; positive results are
    /// capped below one, though one this close can read as one.
    #[traversable(lead = "Mobility: how much of the bitcoin of one age takes part in the economy at the time, from 0 (none) to 1 (all), estimated from how often coins of each age had been spent.")]
    pub mobility: LazyPerBlock<Ratio, State, BoundedRatio>,
    /// The range weighted by its mobility.
    #[traversable(lead = "Mobile part: how much of the bitcoin of one age is estimated to take part in the economy at the time.")]
    pub mobile: SideVecs,
    /// The range weighted by one minus its mobility.
    #[traversable(lead = "Immobile part: what the mobile part leaves out of the bitcoin of one age, estimated to take little part in the economy at the time, though it can still move.")]
    pub immobile: SideVecs,
    #[traversable(hidden)]
    pub(crate) mobility_source: CachedSeries<BoundedRatio, M>,
}

impl<M: StorageMode> Vecs<M> {
    /// Mobility by height for each age range: the coinflow URPD weight source.
    pub fn urpd_weight_sources(&self) -> AgeRange<&impl ReadableVec<Height, BoundedRatio>> {
        AgeRange::from_fn(|id| &id.select(&self.ranges).mobility_source)
    }
}

impl Vecs {
    /// Owned read-only weight readers for sharing across concurrent walk consumers.
    pub fn urpd_weight_readers(&self) -> AgeRange<ReadableBoxedVec<Height, BoundedRatio>> {
        AgeRange::from_fn(|id| {
            id.select(&self.ranges)
                .mobility_source
                .read_only_boxed_clone()
        })
    }
}
