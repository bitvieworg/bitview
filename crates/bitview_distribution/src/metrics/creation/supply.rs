use bitview_primitives::leads;
use bitview_cohort::{CohortContext, CohortId};
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_traversable::Traversable;
use bitview_vecs::{LazySpotValuePerBlock, LazyWindowStartVec, shapes::Windows};
use bitview_error::Result;
use bitview_primitives::{Cents, Height, Sats, Version};
use vecdb::{Database, ReadableBoxedVec, Rw, StorageMode};

use derive_more::{Deref, DerefMut};

use crate::{
    families::Supply,
    metrics::{CohortSupply, derived::remainder},
    state::UnrealizedState,
};

#[derive(Deref, DerefMut, Traversable)]
pub struct CreationSupply<M: StorageMode = Rw> {
    #[deref]
    #[deref_mut]
    #[traversable(flatten)]
    base: CohortSupply<M>,
    /// Unspent supply in profit: the cohort's outputs whose creation price is
    /// less than or equal to the represented block's spot price.
    #[traversable(priced)]
    #[traversable(
        lead = leads::SUPPLY_IN_PROFIT
    )]
    pub in_profit: Supply<M>,
    /// Unspent supply in loss: the cohort's outputs whose creation price is
    /// greater than the represented block's spot price.
    #[traversable(priced)]
    #[traversable(
        lead = leads::SUPPLY_IN_LOSS
    )]
    in_loss: LazySpotValuePerBlock,
}

impl CreationSupply {
    pub(super) fn import(
        db: &Database,
        cohort: CohortId,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        spot_price: &ReadableBoxedVec<Height, Cents>,
        all_supply: &ReadableBoxedVec<Height, Sats>,
    ) -> Result<Self> {
        let name = |metric: &str| CohortContext::Utxo.metric_name(cohort, metric);
        let base = CohortSupply::import(
            db,
            &name("supply"),
            version,
            mappings,
            window_starts,
            spot_price,
            all_supply,
        )?;
        let in_profit =
            Supply::import(db, &name("supply_in_profit"), version, mappings, spot_price)?;
        // Profit and loss split the cohort's coins: the loss side is what profit leaves.
        let in_loss = LazySpotValuePerBlock::from_combined(
            &name("supply_in_loss"),
            version,
            &base.total.stored,
            &in_profit.stored,
            remainder,
            mappings,
            spot_price,
        );
        Ok(Self {
            base,
            in_profit,
            in_loss,
        })
    }

    #[inline(always)]
    pub(super) fn push(&mut self, total: Sats, profitability: &UnrealizedState) {
        debug_assert_eq!(
            profitability.supply_in_profit + profitability.supply_in_loss,
            total,
            "the in-loss supply is read as what profit leaves"
        );
        self.base.total.push(total);
        self.in_profit.push(profitability.supply_in_profit);
    }
}
