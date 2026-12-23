use bitview_primitives::leads;
use std::{borrow::Borrow, ops::Deref};

use bitview_cohort::AgeAggregateId;
use bitview_distribution::metrics::holding::{Share, StoredSide, Supply};
use bitview_traversable::Traversable;
use bitview_vecs::LazySpotValuePerBlock;

use crate::section::{Imports, ViewSection};

/// The supply of a cohort but all, beside its share of all unspent supply (all's is 100%).
#[derive(Clone, Traversable)]
pub struct SharedSupply {
    #[traversable(flatten)]
    pub supply: Supply,
    /// Share of all unspent supply.
    #[traversable(lead = leads::SUPPLY_SHARE)]
    pub share: Share,
}

impl ViewSection for Supply {
    fn build(id: AgeAggregateId, cx: &Imports) -> Self {
        let Imports {
            v,
            mappings,
            windows,
            spot,
            ..
        } = *cx;
        let c = id.select(cx.columns);
        let name = |metric: &str| id.metric_name(metric);
        // All unspent outputs are the circulating supply, and their value is the market cap.
        let total = if id == AgeAggregateId::All {
            LazySpotValuePerBlock::from_sats_source_named(
                "circulating_supply",
                "market_cap",
                v,
                &c.supply,
                mappings,
                spot,
            )
        } else {
            LazySpotValuePerBlock::from_sats_source(&name("supply"), v, &c.supply, mappings, spot)
        };
        Supply::new(
            name,
            v,
            total,
            &c.supply,
            &c.supply_profit,
            StoredSide::Profit,
            mappings,
            windows,
            spot,
        )
    }
}

impl Deref for SharedSupply {
    type Target = Supply;
    fn deref(&self) -> &Supply {
        &self.supply
    }
}

impl Borrow<Supply> for SharedSupply {
    fn borrow(&self) -> &Supply {
        &self.supply
    }
}

impl ViewSection for SharedSupply {
    fn build(id: AgeAggregateId, cx: &Imports) -> Self {
        Self {
            supply: Supply::build(id, cx),
            share: cx.share_of_all(
                id,
                "supply_share",
                &id.select(cx.columns).supply,
                cx.all_supply,
            ),
        }
    }
}
