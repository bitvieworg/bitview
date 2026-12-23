//! What a cohort's coins hold in profit and in loss, read at one block from the columns its series
//! are views of.

use bitview_compute::WeightedCohortState;
use bitview_primitives::{BoundedRatio, Cents, Height, Sats, Version};
use bitview_vecs::CachedSeries;
use vecdb::{AnyVec, ReadableVec, StorageMode};

use super::holding::StoredSide;

/// The stored columns of a cohort's split at each block's exact price.
pub struct SplitColumns<'a, M: StorageMode> {
    /// All its coins, then those on the `stored` side; the other side is what they leave.
    pub supplies: [&'a CachedSeries<Sats, M>; 2],
    pub stored: StoredSide,
    /// Capital in profit, then in loss.
    pub capitals: [&'a CachedSeries<Cents, M>; 2],
    /// Unrealized profit, then loss.
    pub unrealized: [&'a CachedSeries<Cents, M>; 2],
}

/// A cohort's coins on one side of a block's price.
#[derive(Clone, Copy)]
pub struct SplitSide {
    pub supply: Sats,
    pub capital: Cents,
    pub unrealized: Cents,
}

#[derive(Clone, Copy)]
pub struct Split {
    pub in_profit: SplitSide,
    pub in_loss: SplitSide,
}

impl<M: StorageMode> SplitColumns<'_, M> {
    pub fn version(&self) -> Version {
        let supplies = self.supplies.iter().map(|column| column.version());
        let cents = self.capitals.iter().chain(&self.unrealized);
        supplies.chain(cents.map(|column| column.version())).sum()
    }

    /// The split at `height`; None past the stored blocks.
    pub fn at(&self, height: Height) -> Option<Split> {
        let [total, stored] = self.supplies;
        let stored = stored.collect_one(height)?;
        let rest = total.collect_one(height)? - stored;
        let supplies = match self.stored {
            StoredSide::Profit => [stored, rest],
            StoredSide::Loss => [rest, stored],
        };
        let side = |side: usize| {
            Some(SplitSide {
                supply: supplies[side],
                capital: self.capitals[side].collect_one(height)?,
                unrealized: self.unrealized[side].collect_one(height)?,
            })
        };
        Some(Split { in_profit: side(0)?, in_loss: side(1)? })
    }
}

impl Split {
    /// An age range's split under its weight, each amount rounded once. As in a group's, the supply
    /// in profit is what the supply in loss leaves of the weighted supply.
    pub fn weighted(self, weight: BoundedRatio) -> Self {
        let Self { in_profit, in_loss } = self;
        let supply = |sats| WeightedCohortState::split_supply(sats, weight).0;
        let total = supply(in_profit.supply + in_loss.supply);
        let loss = supply(in_loss.supply);
        let side = |supply, side: SplitSide| SplitSide {
            supply,
            capital: WeightedCohortState::weighted_cents(side.capital, weight),
            unrealized: WeightedCohortState::weighted_cents(side.unrealized, weight),
        };
        Self {
            in_profit: side(total - loss, in_profit),
            in_loss: side(loss, in_loss),
        }
    }
}
