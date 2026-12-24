use bitview_primitives::{Date, FeeRate};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// When blocks have usually been cheaper to get into, by hour of the day and by day, in UTC. Each
/// rate is the median, over the blocks found then, of a block's low estimate
/// (`tx_effective_fee_rate_low_estimate`): about the least it took, in sat/vB, which ranks the
/// hours but isn't a rate to pay. Null where no block had a payment.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UsualFees {
    /// First day counted
    pub first_day: Date,
    /// Last day counted: the day before the tip's
    pub last_day: Date,
    /// By hour of the day: entry 0 is 00:00 to 00:59 UTC, entry 23 is 23:00 to 23:59
    pub hours: [Option<FeeRate>; 24],
    /// Sunday
    pub sunday: Option<FeeRate>,
    /// Monday to Saturday
    pub other_days: Option<FeeRate>,
}
