use bitview_primitives::{FeeRate, VSize};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::LandingMinutes;

/// What to pay now, and what a payment of 140 vbytes made now would get at each fee rate. A larger
/// one waits a little longer.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct FeesNow {
    /// What to pay to be in a block within the hour: just over the rate in the
    /// middle of the next block's room, and never under what half of the last 48 blocks took. While
    /// less than half a block waits, those 48 alone say it.
    pub within_hour: FeePrice,
    /// What to pay when a day is soon enough: just over what one in four of the last 48 blocks
    /// took. Never more than `within_hour`.
    pub within_day: FeePrice,
    /// A few dozen rates at most, the dearest first, closest together near the front of the queue. Between two,
    /// take the cheaper one's row: such a rate gets that or better. The last is the least the
    /// server's node takes.
    pub rates: Vec<RateNow>,
}

/// A price for a place in a block in time, and how often it was enough lately. What a block took is
/// the rate its cheapest tenth paid at most (`tx_effective_fee_rate_p10`).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct FeePrice {
    /// sat/vB, rounded up to two digits, and never under the least the server's node takes
    #[schemars(example = 1.3)]
    pub rate: FeeRate,
    /// How often it was enough: of the minutes counted, the share at which a block took as little
    /// as this price said then, in time (0.937 is 93.7%, rounded down). Null while `minutes_counted`
    /// is under 1,440, a day's worth.
    #[schemars(example = 0.937)]
    pub in_time: Option<f64>,
    /// Number of minutes counted: those of the last four weeks whose hour, or day, is over. For
    /// `within_hour`, only those this server followed the mempool in. Minutes close together share
    /// the same blocks: over a single day the share swings by some ten points.
    #[schemars(example = 39_643)]
    pub minutes_counted: u32,
}

/// Where a fee rate stands now, behind every payment that pays as much or more.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RateNow {
    /// sat/vB
    #[schemars(example = 2.007)]
    pub rate: FeeRate,
    /// The projected block it would stand in, 0 the next one, counted as `position.block` of
    /// `/api/tx/{txid}/progress`
    #[schemars(example = 0)]
    pub block: u32,
    /// Room taken ahead of it, from the front of the line (vbytes)
    #[schemars(example = 278_913)]
    pub vsize_ahead: VSize,
    /// Number of transactions ahead of it
    #[schemars(example = 1_204)]
    pub count_ahead: u32,
    /// When it should be in a block, counted from now, in the next three blocks (`block` 0 to 2).
    /// Null further back, and when `early` and `late` would be over 6 hours apart: every cheaper
    /// rate's is null then too. Null from the first row on while no time can be told: until this
    /// server has followed the mempool for an hour without a gap of 5 minutes.
    pub minutes: Option<LandingMinutes>,
}
