use bitview_cohort::AgeRange;
use bitview_primitives::{BoundedRatio, CoinDays, Multiple, Ratio, choices, leads};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{
    CachedSeries, LazyPerBlock, LazyPerBlockCumulativeRolling, PerBlockCumulativeRolling,
};
use bitview_primitives::Height;
use vecdb::{ReadableBoxedVec, ReadableCloneableVec, ReadableVec, Rw, StorageMode};

use super::SideVecs;

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(flatten)]
    pub ranges: AgeRange<RangeVecs<M>>,
}

#[derive(Traversable)]
#[traversable(choice = choices::COINS)]
pub struct RangeVecs<M: StorageMode = Rw> {
    /// Coin days created in the range: its supply held for the block's
    /// duration, supply crossing into an older range counted in each range for its time there.
    #[traversable(lead = leads::COIN_DAYS_CREATED)]
    pub coindays_created: LazyPerBlockCumulativeRolling<CoinDays>,
    /// Coin days destroyed by spent outputs, allocated across every age range
    /// the outputs traversed. The portion above a spent output's age-range
    /// lower bound remains in that range; each fully traversed younger range
    /// receives spent BTC multiplied by that range's duration. The allocation
    /// preserves total coin days destroyed. Unlike the age range's coin days
    /// destroyed, which credit a spent output's whole age to the range it was
    /// spent from, this takes coin days from the ranges where they were
    /// created, so consumption never exceeds creation in any range.
    #[traversable(lead = "Coin days consumed: holding time used up by spending, counted at the age when it was built up.")]
    pub coindays_consumed: PerBlockCumulativeRolling<CoinDays, M>,
    /// Wakefulness: how much the range's coins count in the economy at the time.
    /// Computed as cumulative coin days consumed from the range divided by
    /// cumulative coin days created in it. Higher values mean more of the
    /// holding time accumulated in the range has been consumed by spending.
    /// Undefined (null) while the range has no coin days created, its coins
    /// then counting as dormant.
    #[traversable(lead = "Awake weight: how much coins of an age count in the economy at the time (their wakefulness), from how much of the holding time built up at that age has been spent.")]
    pub wakefulness: LazyPerBlock<Ratio, State, BoundedRatio>,
    /// Awake supply divided by dormant supply, `wakefulness / (1 - wakefulness)`:
    /// above one, more of the range's holding time was consumed than stored.
    #[traversable(lead = "Awake against the rest: holding time spent, for each unit still stored.")]
    pub awake_to_dormant: LazyPerBlock<Multiple, State, BoundedRatio>,
    /// The range weighted by its wakefulness.
    #[traversable(choice, lead = "Awake coins: those taking part in the economy at the time, each counted by its age band's wakefulness.")]
    pub awake: SideVecs,
    /// The range weighted by one minus its wakefulness.
    #[traversable(choice, lead = "Dormant coins: the rest, which carry little weight at the time but can still move.")]
    pub dormant: SideVecs,
    #[traversable(hidden)]
    pub(crate) wakefulness_source: CachedSeries<BoundedRatio, M>,
}

impl<M: StorageMode> Vecs<M> {
    /// Wakefulness by height for each age range: the cointime URPD weight source.
    pub fn urpd_weight_sources(&self) -> AgeRange<&impl ReadableVec<Height, BoundedRatio>> {
        AgeRange::from_fn(|id| &id.select(&self.ranges).wakefulness_source)
    }

    pub(crate) fn wakefulness_sources(&self) -> AgeRange<&CachedSeries<BoundedRatio, M>> {
        AgeRange::from_fn(|id| &id.select(&self.ranges).wakefulness_source)
    }
}

impl Vecs {
    /// Owned read-only weight readers for sharing across concurrent walk consumers.
    pub fn urpd_weight_readers(&self) -> AgeRange<ReadableBoxedVec<Height, BoundedRatio>> {
        AgeRange::from_fn(|id| {
            id.select(&self.ranges)
                .wakefulness_source
                .read_only_boxed_clone()
        })
    }
}
