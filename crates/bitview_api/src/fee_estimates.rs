use std::collections::BTreeMap;

use bitview_primitives::FeeRate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::PreciseRecommendedFees;

/// Fee rates in sat/vB by the number of blocks a payment can wait: 1 to 25, 144, 504 and 1008 (`/api/fee-estimates`)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(with = "BTreeMap<String, FeeRate>")]
pub struct FeeEstimates(pub BTreeMap<u16, FeeRate>);

/// Esplora's targets, each with the fee mempool.space's own `/api/fee-estimates` gives it (December 2026, when it called that
/// route deprecated).
impl From<&PreciseRecommendedFees> for FeeEstimates {
    fn from(fees: &PreciseRecommendedFees) -> Self {
        let shared_out = [
            (1..=2, fees.fastest_fee),
            (3..=5, fees.half_hour_fee),
            (6..=25, fees.hour_fee),
            (144..=144, fees.economy_fee),
            (504..=504, fees.economy_fee),
            (1008..=1008, fees.minimum_fee),
        ];
        Self(shared_out.into_iter().flat_map(|(targets, fee)| targets.map(move |blocks| (blocks, fee))).collect())
    }
}
