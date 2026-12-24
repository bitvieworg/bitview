#[cfg(feature = "storage")]
use bitview_traversable::Traversable;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::CohortName;

impl EntryPrice {
    #[inline]
    pub const fn from_is_discount(is_discount: bool) -> Self {
        if is_discount {
            Self::Discount
        } else {
            Self::Premium
        }
    }
}

pub const ENTRY_NAMES: ByEntry<CohortName> = ByEntry {
    discount: CohortName::new("discount", "Discount", "Bought at a Discount"),
    premium: CohortName::new("premium", "Premium", "Bought at a Premium"),
};

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "storage", derive(Traversable))]
#[cfg_attr(feature = "storage", traversable(choice = "Price they last moved at, against the average"))]
pub struct ByEntry<T> {
    /// Uses UTXOs created when spot price was at or below the previous block's
    /// all-chain capitalized price, the mean creation price of all unspent
    /// outputs weighted by each output's creation-date USD value. The first priced block (74,641),
    /// which has none before it, also selects this cohort. Membership is set at creation and kept
    /// until the output is spent. Outputs created before that block had no price: they are in
    /// neither the discount nor the premium cohort, which are together less than all coins.
    // (Neither is `priced`: before the first price the amounts of both are 0, not unknown. Their leads
    // say that the price tells the coins apart; what is made of prices has marks of its own.)
    #[cfg_attr(feature = "storage", traversable(lead = "Coins that last moved at a discount: the price then was at or below the capitalized price, the average of what holders had paid in which each dollar counts the same, not each coin. Which coins these are rests on Bitview's own price.", choice = "below"))]
    pub discount: T,
    /// Uses UTXOs created when spot price was above the previous block's all-chain
    /// capitalized price, the mean creation price of all unspent outputs
    /// weighted by each output's creation-date USD value. Membership is set at creation and kept
    /// until the output is spent. Outputs created before the first priced block (74,641) are in
    /// neither the discount nor the premium cohort, which are together less than all coins.
    #[cfg_attr(feature = "storage", traversable(lead = "Coins that last moved at a premium: the price then was above the capitalized price, the average of what holders had paid in which each dollar counts the same, not each coin. Which coins these are rests on Bitview's own price.", choice = "above"))]
    pub premium: T,
}

define_cohort_id!(
    EntryPrice for ByEntry {
        Discount => discount,
        Premium => premium,
    }
);

impl<T> ByEntry<T> {
    pub fn get_mut(&mut self, entry: EntryPrice) -> &mut T {
        entry.select_mut(self)
    }
}
