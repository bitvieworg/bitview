use bitview_cohort::AgeRange;
use bitview_primitives::{BoundedRatio, Float, PerDay, Ratio};
use bitview_traversable::Traversable;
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
    pub spending_rate: PerBlock<PerDay, M>,
    /// Estimated remaining-lifetime spending exposure, dimensionless. Integration starts at the
    /// midpoint of the currently occupied portion of a finite age range; for the open-ended
    /// over-15-year range, it starts at 15 years. It integrates observed spending hazards (zero
    /// where nothing moved) through subsequent complete, non-empty ranges, then an exponential
    /// tail fitted by duration-weighted regression of log hazard on age. Returns zero when a
    /// decreasing finite tail cannot be fitted. Larger exposure implies a greater eventual
    /// probability of spending.
    #[traversable(lead = "Spending exposure: how much spending these coins can expect over the rest of their life.")]
    pub spending_exposure: PerBlock<Float, M>,
    /// Mobility: how much the range's coins count in the economy at the time.
    /// Near one, they count almost in full; near zero, they carry little weight
    /// then, but can still move. Computed as the estimated probability that they
    /// are ever spent, one minus exp of negative spending exposure. Nonpositive
    /// exposure returns zero; positive results are capped below one, though one
    /// this close can read as one.
    #[traversable(lead = "Mobility: how much these coins count in the economy at the time, from how often coins of their age are spent.")]
    pub mobility: LazyPerBlock<Ratio, BoundedRatio>,
    /// The range weighted by its mobility.
    #[traversable(lead = "Mobile part: how many of these coins take part in the economy at the time, by their mobility.")]
    pub mobile: SideVecs,
    /// The range weighted by one minus its mobility.
    #[traversable(lead = "Immobile part: the rest of these coins, which carry little weight at the time but can still move.")]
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
