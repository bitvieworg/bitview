use bitview_primitives::NullableCount;
use bitview_traversable::Traversable;

use super::MeasureId;

/// How many slices split the coins above the rock.
const SLICES: usize = 10;

/// Where a version places each coin, by its creation block (rule 9): the 10 slices above the rock,
/// highest first, then the 7 rock bands, shallowest first, then the remainder. Every coin is in
/// exactly one.
#[derive(Clone, Copy, Default, Traversable)]
#[traversable(choice = "The price when it last moved", opens = cost_basis_above_p95_floor_above_p90)]
pub struct EntryLayers<T> {
    /// Created above the rock where at least 90% of the measure above it cost spot or less.
    #[traversable(lead = "above Bedrock's 95% floor, where 90% or more of what was bought above that floor cost no more than the price then.", choice = "above the floors, 90% or more in profit")]
    pub cost_basis_above_p95_floor_above_p90: T,
    /// Created above the rock where at least 80%, and under 90%, of the measure above
    /// it cost spot or less.
    #[traversable(lead = "above Bedrock's 95% floor, where 80% to 90% of what was bought above that floor cost no more than the price then.", choice = "above the floors, 80 to 90% in profit")]
    pub cost_basis_above_p95_floor_between_p80_and_p90: T,
    /// Created above the rock where at least 70%, and under 80%, of the measure above
    /// it cost spot or less.
    #[traversable(lead = "above Bedrock's 95% floor, where 70% to 80% of what was bought above that floor cost no more than the price then.", choice = "above the floors, 70 to 80% in profit")]
    pub cost_basis_above_p95_floor_between_p70_and_p80: T,
    /// Created above the rock where at least 60%, and under 70%, of the measure above
    /// it cost spot or less.
    #[traversable(lead = "above Bedrock's 95% floor, where 60% to 70% of what was bought above that floor cost no more than the price then.", choice = "above the floors, 60 to 70% in profit")]
    pub cost_basis_above_p95_floor_between_p60_and_p70: T,
    /// Created above the rock where at least 50%, and under 60%, of the measure above
    /// it cost spot or less.
    #[traversable(lead = "above Bedrock's 95% floor, where 50% to 60% of what was bought above that floor cost no more than the price then.", choice = "above the floors, 50 to 60% in profit")]
    pub cost_basis_above_p95_floor_between_median_and_p60: T,
    /// Created above the rock where at least 40%, and under 50%, of the measure above
    /// it cost spot or less.
    #[traversable(lead = "above Bedrock's 95% floor, where 40% to 50% of what was bought above that floor cost no more than the price then.", choice = "above the floors, 40 to 50% in profit")]
    pub cost_basis_above_p95_floor_between_p40_and_median: T,
    /// Created above the rock where at least 30%, and under 40%, of the measure above
    /// it cost spot or less.
    #[traversable(lead = "above Bedrock's 95% floor, where 30% to 40% of what was bought above that floor cost no more than the price then.", choice = "above the floors, 30 to 40% in profit")]
    pub cost_basis_above_p95_floor_between_p30_and_p40: T,
    /// Created above the rock where at least 20%, and under 30%, of the measure above
    /// it cost spot or less.
    #[traversable(lead = "above Bedrock's 95% floor, where 20% to 30% of what was bought above that floor cost no more than the price then.", choice = "above the floors, 20 to 30% in profit")]
    pub cost_basis_above_p95_floor_between_p20_and_p30: T,
    /// Created above the rock where at least 10%, and under 20%, of the measure above
    /// it cost spot or less.
    #[traversable(lead = "above Bedrock's 95% floor, where 10% to 20% of what was bought above that floor cost no more than the price then.", choice = "above the floors, 10 to 20% in profit")]
    pub cost_basis_above_p95_floor_between_p10_and_p20: T,
    /// Created above the rock where under 10% of the measure above it cost spot or less.
    #[traversable(lead = "above Bedrock's 95% floor, where under 10% of what was bought above that floor cost no more than the price then.", choice = "above the floors, under 10% in profit")]
    pub cost_basis_above_p95_floor_below_p10: T,
    /// Created at depth 1: the share in loss at or beyond the 95th-percentile threshold, short of
    /// the 98th.
    #[traversable(lead = "with the price between Bedrock's 95% floor and the lower 98% one.", choice = "between the 95% and 98% floors")]
    pub between_p95_and_p98_floors: T,
    /// Created at depth 2: the share in loss at or beyond the 98th-percentile threshold, short of
    /// the 99th.
    #[traversable(lead = "with the price between Bedrock's 98% floor and the lower 99% one.", choice = "between the 98% and 99% floors")]
    pub between_p98_and_p99_floors: T,
    /// Created at depth 3: the share in loss at or beyond the 99th-percentile threshold, short of
    /// the 99.5th.
    #[traversable(lead = "with the price between Bedrock's 99% floor and the lower 99.5% one.", choice = "between the 99% and 99.5% floors")]
    pub between_p99_and_p99_5_floors: T,
    /// Created at depth 4: the share in loss at or beyond the 99.5th-percentile threshold, short of
    /// the 99.9th.
    #[traversable(lead = "with the price between Bedrock's 99.5% floor and the lower 99.9% one.", choice = "between the 99.5% and 99.9% floors")]
    pub between_p99_5_and_p99_9_floors: T,
    /// Created at depth 5: the share in loss at or beyond the 99.9th-percentile threshold, short of
    /// the 99.99th.
    #[traversable(lead = "with the price between Bedrock's 99.9% floor and the lower 99.99% one.", choice = "between the 99.9% and 99.99% floors")]
    pub between_p99_9_and_p99_99_floors: T,
    /// Created at depth 6: the share in loss at or beyond the 99.99th-percentile threshold, short of
    /// the 99.999th.
    #[traversable(lead = "with the price between Bedrock's 99.99% floor and the lower 99.999% one.", choice = "between the 99.99% and 99.999% floors")]
    pub between_p99_99_and_p99_999_floors: T,
    /// Created at depth 7: the share in loss at or beyond the 99.999th-percentile threshold.
    #[traversable(lead = "with the price below Bedrock's 99.999% floor, the lowest of seven.", choice = "below the 99.999% floor")]
    pub below_p99_999_floor: T,
    /// The remainder: created where the version had no depth, before its floors existed (up to
    /// the first halving, block 210,000) or at a block without a share in loss.
    #[traversable(lead = "before Bedrock had floors (up to block 210,000, November 2012), or where the share in loss is unknown.", choice = "before there were floors")]
    pub before_floors: T,
}

collection!(EntryLayerId for EntryLayers {
    CostBasisAboveP95FloorAboveP90 => cost_basis_above_p95_floor_above_p90,
    CostBasisAboveP95FloorBetweenP80AndP90 => cost_basis_above_p95_floor_between_p80_and_p90,
    CostBasisAboveP95FloorBetweenP70AndP80 => cost_basis_above_p95_floor_between_p70_and_p80,
    CostBasisAboveP95FloorBetweenP60AndP70 => cost_basis_above_p95_floor_between_p60_and_p70,
    CostBasisAboveP95FloorBetweenMedianAndP60 => cost_basis_above_p95_floor_between_median_and_p60,
    CostBasisAboveP95FloorBetweenP40AndMedian => cost_basis_above_p95_floor_between_p40_and_median,
    CostBasisAboveP95FloorBetweenP30AndP40 => cost_basis_above_p95_floor_between_p30_and_p40,
    CostBasisAboveP95FloorBetweenP20AndP30 => cost_basis_above_p95_floor_between_p20_and_p30,
    CostBasisAboveP95FloorBetweenP10AndP20 => cost_basis_above_p95_floor_between_p10_and_p20,
    CostBasisAboveP95FloorBelowP10 => cost_basis_above_p95_floor_below_p10,
    BetweenP95AndP98Floors => between_p95_and_p98_floors,
    BetweenP98AndP99Floors => between_p98_and_p99_floors,
    BetweenP99AndP99_5Floors => between_p99_and_p99_5_floors,
    BetweenP99_5AndP99_9Floors => between_p99_5_and_p99_9_floors,
    BetweenP99_9AndP99_99Floors => between_p99_9_and_p99_99_floors,
    BetweenP99_99AndP99_999Floors => between_p99_99_and_p99_999_floors,
    BelowP99_999Floor => below_p99_999_floor,
    BeforeFloors => before_floors,
});

impl EntryLayerId {
    /// Where a coin created at a block goes: band `depth` in the rock, the slice of its `marks`
    /// above it (how many of the 10% … 90% marks the share at spot is at or beyond), the
    /// remainder without a depth or marks.
    pub fn place(depth: NullableCount, marks: NullableCount) -> Self {
        let layer = match (*depth, *marks) {
            (depth, _) if depth > 0 => SLICES - 1 + depth as usize,
            (0, marks) if marks >= 0 => SLICES - 1 - marks as usize,
            _ => return Self::BeforeFloors,
        };
        Self::ALL[layer]
    }

    /// The layer's name in a version's ids, its measure before its floor:
    /// `between_p95_and_p98_supply_floors`, `cost_basis_above_p95_supply_floor_above_p90`.
    pub fn name_in(self, measure: MeasureId) -> String {
        self.name()
            .replacen("_floor", &format!("_{}_floor", measure.name()), 1)
    }
}
