#[cfg(feature = "storage")]
use bitview_traversable::Traversable;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The break-even edge's divisor: creation prices at spot are in profit, like the holders'.
pub const BREAK_EVEN_DIVISOR: u64 = 100;

cohort_table! {
    /// 25 profitability range buckets ordered from most profitable to most in loss.
    #[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
    #[cfg_attr(feature = "storage", derive(Traversable))]
    pub struct ProfitabilityRange<T> as ProfitabilityRangeId;
    names PROFITABILITY_RANGE_NAMES;
    /// The 24 band edges, ascending, as divisors of the spot price: a band's edge is the creation
    /// price `spot × 100 / divisor` at which the profit or loss reaches its bound (`100 + P` for P%
    /// profit, `100 - L` for L% loss). The break-even edge (divisor 100, spot itself) counts as profit.
    edges PROFITABILITY_EDGE_DIVISORS: u64;

    /// Uses UTXOs whose represented-block spot price is more than 1,000% above
    /// creation price.
    ProfitOver1000Percent => profit_over_1000_percent("+>1000%", "Over 1000% in Profit", "Coins up more than 1,000% since they last moved.") ..1100,
    /// Uses UTXOs whose represented-block spot price is more than 500% and no
    /// more than 1,000% above creation price.
    Profit500To1000Percent => profit_500_to_1000_percent("+500-1000%", "500-1000% in Profit", "Coins up 500 to 1,000% since they last moved.") ..600,
    /// Uses UTXOs whose represented-block spot price is more than 300% and no
    /// more than 500% above creation price.
    Profit300To500Percent => profit_300_to_500_percent("+300-500%", "300-500% in Profit", "Coins up 300 to 500% since they last moved.") ..400,
    /// Uses UTXOs whose represented-block spot price is more than 200% and no
    /// more than 300% above creation price.
    Profit200To300Percent => profit_200_to_300_percent("+200-300%", "200-300% in Profit", "Coins up 200 to 300% since they last moved.") ..300,
    /// Uses UTXOs whose represented-block spot price is more than 100% and no
    /// more than 200% above creation price.
    Profit100To200Percent => profit_100_to_200_percent("+100-200%", "100-200% in Profit", "Coins up 100 to 200% since they last moved.") ..200,
    /// Uses UTXOs whose represented-block spot price is more than 90% and no
    /// more than 100% above creation price.
    Profit90To100Percent => profit_90_to_100_percent("+90-100%", "90-100% in Profit", "Coins up 90 to 100% since they last moved.") ..190,
    /// Uses UTXOs whose represented-block spot price is more than 80% and no
    /// more than 90% above creation price.
    Profit80To90Percent => profit_80_to_90_percent("+80-90%", "80-90% in Profit", "Coins up 80 to 90% since they last moved.") ..180,
    /// Uses UTXOs whose represented-block spot price is more than 70% and no
    /// more than 80% above creation price.
    Profit70To80Percent => profit_70_to_80_percent("+70-80%", "70-80% in Profit", "Coins up 70 to 80% since they last moved.") ..170,
    /// Uses UTXOs whose represented-block spot price is more than 60% and no
    /// more than 70% above creation price.
    Profit60To70Percent => profit_60_to_70_percent("+60-70%", "60-70% in Profit", "Coins up 60 to 70% since they last moved.") ..160,
    /// Uses UTXOs whose represented-block spot price is more than 50% and no
    /// more than 60% above creation price.
    Profit50To60Percent => profit_50_to_60_percent("+50-60%", "50-60% in Profit", "Coins up 50 to 60% since they last moved.") ..150,
    /// Uses UTXOs whose represented-block spot price is more than 40% and no
    /// more than 50% above creation price.
    Profit40To50Percent => profit_40_to_50_percent("+40-50%", "40-50% in Profit", "Coins up 40 to 50% since they last moved.") ..140,
    /// Uses UTXOs whose represented-block spot price is more than 30% and no
    /// more than 40% above creation price.
    Profit30To40Percent => profit_30_to_40_percent("+30-40%", "30-40% in Profit", "Coins up 30 to 40% since they last moved.") ..130,
    /// Uses UTXOs whose represented-block spot price is more than 20% and no
    /// more than 30% above creation price.
    Profit20To30Percent => profit_20_to_30_percent("+20-30%", "20-30% in Profit", "Coins up 20 to 30% since they last moved.") ..120,
    /// Uses UTXOs whose represented-block spot price is more than 10% and no
    /// more than 20% above creation price.
    Profit10To20Percent => profit_10_to_20_percent("+10-20%", "10-20% in Profit", "Coins up 10 to 20% since they last moved.") ..110,
    /// Uses UTXOs whose represented-block spot price equals creation price or
    /// is above it by no more than 10%. Before the first exchange price (block
    /// 74,641, August 2010) every price reads as zero, so every coin of the
    /// group is in this band.
    Profit0To10Percent => profit_0_to_10_percent("+0-10%", "0-10% in Profit", "Coins up 0 to 10% since they last moved.") ..BREAK_EVEN_DIVISOR,
    /// Uses UTXOs whose represented-block spot price is less than 10% below
    /// creation price.
    Loss0To10Percent => loss_0_to_10_percent("-0-10%", "0-10% in Loss", "Coins down 0 to 10% since they last moved.") ..90,
    /// Uses UTXOs whose represented-block spot price is at least 10% and less
    /// than 20% below creation price.
    Loss10To20Percent => loss_10_to_20_percent("-10-20%", "10-20% in Loss", "Coins down 10 to 20% since they last moved.") ..80,
    /// Uses UTXOs whose represented-block spot price is at least 20% and less
    /// than 30% below creation price.
    Loss20To30Percent => loss_20_to_30_percent("-20-30%", "20-30% in Loss", "Coins down 20 to 30% since they last moved.") ..70,
    /// Uses UTXOs whose represented-block spot price is at least 30% and less
    /// than 40% below creation price.
    Loss30To40Percent => loss_30_to_40_percent("-30-40%", "30-40% in Loss", "Coins down 30 to 40% since they last moved.") ..60,
    /// Uses UTXOs whose represented-block spot price is at least 40% and less
    /// than 50% below creation price.
    Loss40To50Percent => loss_40_to_50_percent("-40-50%", "40-50% in Loss", "Coins down 40 to 50% since they last moved.") ..50,
    /// Uses UTXOs whose represented-block spot price is at least 50% and less
    /// than 60% below creation price.
    Loss50To60Percent => loss_50_to_60_percent("-50-60%", "50-60% in Loss", "Coins down 50 to 60% since they last moved.") ..40,
    /// Uses UTXOs whose represented-block spot price is at least 60% and less
    /// than 70% below creation price.
    Loss60To70Percent => loss_60_to_70_percent("-60-70%", "60-70% in Loss", "Coins down 60 to 70% since they last moved.") ..30,
    /// Uses UTXOs whose represented-block spot price is at least 70% and less
    /// than 80% below creation price.
    Loss70To80Percent => loss_70_to_80_percent("-70-80%", "70-80% in Loss", "Coins down 70 to 80% since they last moved.") ..20,
    /// Uses UTXOs whose represented-block spot price is at least 80% and less
    /// than 90% below creation price.
    Loss80To90Percent => loss_80_to_90_percent("-80-90%", "80-90% in Loss", "Coins down 80 to 90% since they last moved.") ..10,
    /// Uses UTXOs whose represented-block spot price is at least 90% below
    /// creation price.
    Loss90To100Percent => loss_90_to_100_percent("-90-100%", "90-100% in Loss", "Coins down 90% or more since they last moved."),
}

// The edges descend to a divisor above zero (their creation prices ascend), as the live cut's walk over them needs.
const _: () = {
    let edges = PROFITABILITY_EDGE_DIVISORS;
    let mut i = 0;
    while i < edges.len() {
        assert!(edges[i] > if i + 1 < edges.len() { edges[i + 1] } else { 0 });
        i += 1;
    }
};
