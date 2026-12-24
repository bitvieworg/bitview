use bitview_primitives::{BoundedRatio, NullableCount, choices};
use bitview_traversable::Traversable;

use super::{Measures, Percentiles};

/// The leads of the two weighted modes, said wherever one is chosen.
pub(crate) const AWAKE_LEAD: &str = "Awake mode: coins weighted by how much they count in the economy at the time, from how much of their age's holding time has been spent.";
pub(crate) const MOBILE_LEAD: &str = "Mobile mode: each coin counted by how big a part coins of its age play in the economy at the time.";

#[derive(Clone, Copy, Default, Traversable)]
#[traversable(choice = choices::COINS, opens = awake)]
pub struct Modes<T> {
    /// Bedrock's awake mode weights each UTXO age range by how much its coins
    /// take part in the economy at the time: its wakefulness, the share of its
    /// accumulated coin days that has been consumed. It calibrates against the
    /// resulting weighted shares in loss.
    #[traversable(choice, lead = AWAKE_LEAD)]
    pub awake: T,
    /// Bedrock's mobile mode weights each UTXO age range by how much its coins
    /// take part in the economy at the time: its mobility, the chance of being
    /// spent if coins of each age went on moving at their average rate so far. A
    /// weight for each moment, not a forecast: over all bitcoin, in most years so
    /// far, more was spent afterwards than it said. It calibrates against the
    /// resulting weighted shares in loss.
    #[traversable(choice, lead = MOBILE_LEAD)]
    pub mobile: T,
    /// Bedrock's unweighted mode gives every unspent satoshi equal weight and
    /// calibrates against the shares of all-chain supply and capital whose creation price
    /// exceeds spot.
    #[traversable(choice, lead = "Unweighted mode: every coin counts the same.")]
    pub unweighted: T,
}

collection!(
    /// A Bedrock mode: the distribution weighted by wakefulness (Cointime) or mobility
    /// (Coinflow), or, last, the unweighted one they improve on.
    ModeId for Modes {
        Awake => awake,
        Mobile => mobile,
        Unweighted => unweighted,
    }
);

pub const MODE_COUNT: usize = ModeId::ALL.len();

impl ModeId {
    /// The mode's name in its ids: `bedrock_awake`.
    pub fn id(self) -> String {
        format!("bedrock_{}", self.name())
    }
}

/// A version's calibration at a block, by its loss share against the earlier blocks' since the
/// first halving, "at or beyond" counting ties.
#[derive(Clone, Copy)]
pub struct Calibrated {
    /// The loss-share thresholds as published: all undefined (NaN) before an earlier block's share.
    pub thresholds: Percentiles<BoundedRatio>,
    /// The earlier blocks at or beyond each threshold; undefined where it is.
    pub block_counts: Percentiles<NullableCount>,
    /// How many thresholds the block's share is at or beyond, 0 to 7: in the rock from 1.
    /// Undefined without the 95th percentile's.
    pub depth: NullableCount,
}

impl Calibrated {
    pub fn undefined() -> Self {
        Self {
            thresholds: Percentiles::undefined(),
            block_counts: Percentiles::from_fn(|_| NullableCount::NAN),
            depth: NullableCount::NAN,
        }
    }
}

/// Each version's calibration at a block.
pub type Calibrations = Modes<Measures<Calibrated>>;
