use bitview_primitives::HalvingEpoch;
#[cfg(feature = "storage")]
use bitview_traversable::Traversable;
use bitview_primitives::Height;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::CohortId;

cohort_table! {
    #[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
    #[cfg_attr(feature = "storage", derive(Traversable))]
    pub struct ByHalvingEpoch<T> as HalvingEpochId;
    choice "Halvings before they last moved";
    names HALVING_EPOCH_NAMES;

    /// Uses UTXOs created during subsidy-halving epoch 0.
    _0 => _0 = "halving_epoch_0" ("0", "Halving epoch 0", "Coins last moved before the first halving (2009 to November 2012)."),
    /// Uses UTXOs created during subsidy-halving epoch 1.
    _1 => _1 = "halving_epoch_1" ("1", "Halving epoch 1", "Coins last moved between the first and second halvings (November 2012 to July 2016)."),
    /// Uses UTXOs created during subsidy-halving epoch 2.
    _2 => _2 = "halving_epoch_2" ("2", "Halving epoch 2", "Coins last moved between the second and third halvings (July 2016 to May 2020)."),
    /// Uses UTXOs created during subsidy-halving epoch 3.
    _3 => _3 = "halving_epoch_3" ("3", "Halving epoch 3", "Coins last moved between the third and fourth halvings (May 2020 to April 2024)."),
    /// Uses UTXOs created during subsidy-halving epoch 4.
    _4 => _4 = "halving_epoch_4" ("4", "Halving epoch 4", "Coins last moved between the fourth and fifth halvings (from April 2024)."),
    /// Uses UTXOs created during subsidy-halving epoch 5.
    _5 => _5 = "halving_epoch_5" ("5", "Halving epoch 5", "Coins last moved between the fifth and sixth halvings."),
}

impl<T> ByHalvingEpoch<T> {
    pub fn get_mut(&mut self, height: Height) -> Option<&mut T> {
        HalvingEpochId::ALL
            .get(usize::from(HalvingEpoch::from(height)))
            .map(|id| id.select_mut(self))
    }
}

impl HalvingEpochId {
    pub const fn cohort(self) -> CohortId {
        CohortId::HalvingEpoch(self)
    }
}

/// What the creation-period cohorts (vintages, halving epochs) need for a block at `height` and
/// `timestamp`, if anything. They're listed one period ahead: a block in the last listed year or
/// epoch means the next must be added to the tree before it begins; past it, coins of the period
/// go to no cohort of the kind.
pub fn creation_cohorts_ahead(height: Height, timestamp: bitview_primitives::Timestamp) -> Option<String> {
    let year = bitview_primitives::Date::from(timestamp).year();
    let epoch = usize::from(HalvingEpoch::from(height));
    let last_epoch = HalvingEpochId::ALL.len() - 1;
    // The first period the list lacks: the next one, or one already reached.
    let next_year = crate::VintageId::LAST_YEAR + 1;
    let next_epoch = last_epoch + 1;
    let mut missing = Vec::new();
    if year + 1 >= next_year {
        let when = if year >= next_year {
            "now: its coins are in none"
        } else {
            "before it begins"
        };
        missing.push(format!("vintage_{next_year} ({when})"));
    }
    if epoch + 1 >= next_epoch {
        let when = if epoch >= next_epoch {
            "now: its coins are in none"
        } else {
            "before it begins"
        };
        missing.push(format!(
            "halving_epoch_{next_epoch} (from height {}, {when})",
            next_epoch * bitview_primitives::chain().halving_interval as usize
        ));
    }
    (!missing.is_empty()).then(|| format!("Creation-period cohorts to add: {}", missing.join("; ")))
}
