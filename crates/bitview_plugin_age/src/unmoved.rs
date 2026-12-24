use bitview_cohort::{AgeRange, AgeRangeId};
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{Cents, Height, PartsPerMillion32, Sats, Version};
use bitview_traversable::{RunningTotal, State, Traversable};
use bitview_vecs::{
    LazyPercentPerBlock, LazySpotValuePerBlock, LazyValueBlock, Resolutions, ops::Quotient,
    sums_from_top,
};
use vecdb::{ReadableBoxedVec, ReadableCloneableVec};

use crate::RangeVecs;

/// The age bands added up from an age on, when read: the bands themselves hold each figure once.
#[derive(Clone, Traversable)]
pub struct Unmoved {
    /// Amount in the unspent outputs of that age. An unmoved coin may be held or lost: the chain
    /// can't tell. Other sites also call these coins dormant; `dormant_supply` is another figure here,
    /// an estimate of the bitcoin of any age that carries little weight at the time.
    #[traversable(lead = "Unmoved supply: the bitcoin unmoved for")]
    supply: OverYears<LazySpotValuePerBlock>,
    /// The unspent outputs of that age as a share of all unspent outputs. Undefined (null) while
    /// there are none.
    #[traversable(lead = "Share of the bitcoin supply unmoved for")]
    supply_share: OverYears<LazyPercentPerBlock<PartsPerMillion32, State>>,
    /// Value of the outputs spent in each block that were of that age, change included.
    #[traversable(lead = "Revived supply: the bitcoin that moved after lying unmoved for")]
    transfer_volume: OverYears<LazyValueBlock>,
}

/// One value per number of years; 15 years or more is an age band of its own (`over_15y`).
#[derive(Clone, Traversable)]
pub struct OverYears<T> {
    /// At least 365 days old.
    #[traversable(lead = "1 year or more.")]
    _1y: T,
    /// At least 730 days old.
    #[traversable(lead = "2 years or more.")]
    _2y: T,
    /// At least 1,095 days old.
    #[traversable(lead = "3 years or more.")]
    _3y: T,
    /// At least 1,460 days old.
    #[traversable(lead = "4 years or more.")]
    _4y: T,
    /// At least 1,825 days old.
    #[traversable(lead = "5 years or more.")]
    _5y: T,
    /// At least 2,190 days old.
    #[traversable(lead = "6 years or more.")]
    _6y: T,
    /// At least 2,555 days old.
    #[traversable(lead = "7 years or more.")]
    _7y: T,
    /// At least 2,920 days old.
    #[traversable(lead = "8 years or more.")]
    _8y: T,
    /// At least 3,650 days old.
    #[traversable(lead = "10 years or more.")]
    _10y: T,
    /// At least 4,380 days old.
    #[traversable(lead = "12 years or more.")]
    _12y: T,
}

impl<T> OverYears<T> {
    fn from_fn(f: impl Fn(usize) -> T) -> Self {
        Self {
            _1y: f(1),
            _2y: f(2),
            _3y: f(3),
            _4y: f(4),
            _5y: f(5),
            _6y: f(6),
            _7y: f(7),
            _8y: f(8),
            _10y: f(10),
            _12y: f(12),
        }
    }
}

impl Unmoved {
    pub(crate) fn new(
        version: Version,
        ranges: &AgeRange<RangeVecs>,
        all_supply: &ReadableBoxedVec<Height, Sats>,
        spot: &ReadableBoxedVec<Height, Cents>,
        mappings: &MappingsVecs,
    ) -> Self {
        let bands = ranges.as_array();
        let supply = sums_from_top(
            "unmoved_supply_sats_source",
            version,
            bands.map(|band| band.supply.total.value.sats.height.read_only_boxed_clone()),
        );
        let moved = bands.map(|band| &band.activity.transfer_volume);
        let moved_sats = sums_from_top(
            "revived_supply_cumulative_sats_source",
            version,
            moved.map(|volume| volume.sats.cumulative_source().read_only_boxed_clone()),
        );
        let moved_cents = sums_from_top(
            "revived_supply_cumulative_cents_source",
            version,
            moved.map(|volume| volume.cents.cumulative_source().read_only_boxed_clone()),
        );
        let first_band = |years: usize| {
            AgeRangeId::ALL
                .iter()
                .position(|id| id.bounds().start == years * 365 * 24)
                .expect("an age band starts at each of these years")
        };

        Self {
            supply: OverYears::from_fn(|years| LazySpotValuePerBlock {
                // (Its dollars are its market cap: one figure, one id.)
                market_cap: None,
                ..LazySpotValuePerBlock::from_sats_source(
                    &format!("age_over_{years}y_supply"),
                    version,
                    &supply[first_band(years)],
                    mappings,
                    spot,
                )
            }),
            supply_share: OverYears::from_fn(|years| {
                LazyPercentPerBlock::from_ratio::<_, _, Quotient<PartsPerMillion32>>(
                    &format!("age_over_{years}y_supply_share"),
                    version,
                    &supply[first_band(years)],
                    all_supply,
                    mappings,
                )
            }),
            transfer_volume: OverYears::from_fn(|years| {
                let name = format!("age_over_{years}y_transfer_volume");
                let band = first_band(years);
                LazyValueBlock::from_cumulative(
                    &name,
                    version,
                    &Resolutions::<_, RunningTotal>::from_source(
                        &format!("{name}_cumulative_sats"),
                        &moved_sats[band],
                        version,
                        mappings,
                    ),
                    &Resolutions::<_, RunningTotal>::from_source(
                        &format!("{name}_cumulative_cents"),
                        &moved_cents[band],
                        version,
                        mappings,
                    ),
                )
            }),
        }
    }
}
