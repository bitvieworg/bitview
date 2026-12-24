use bitview_primitives::{FeeRate, VSize};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::LandingMinutes;

/// What a payment of 140 vbytes made now would get at each fee rate. A larger one waits a little
/// longer.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct FeesNow {
    /// A few dozen rates at most, the dearest first, closest together near the front of the queue. Between two,
    /// take the cheaper one's row: such a rate gets that or better. The last is the least the
    /// server's node takes.
    pub rates: Vec<RateNow>,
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
    /// server has followed the mempool for an hour without a gap of 5 minutes, and once its node
    /// hasn't answered for that long.
    pub minutes: Option<LandingMinutes>,
}
