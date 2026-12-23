use bitview_primitives::leads;
use std::ops::Deref;

use bitview_cohort::AgeAggregateId;
use bitview_distribution::metrics::holding::{Capital, Share};
use bitview_traversable::Traversable;

use crate::section::{Imports, ViewSection};

/// The capital of a cohort but all, beside its share of all capital (all's is 100%).
#[derive(Clone, Traversable)]
pub struct SharedCapital {
    #[traversable(flatten)]
    pub capital: Capital,
    /// Share of all capital.
    #[traversable(priced)]
    #[traversable(lead = leads::CAPITAL_SHARE)]
    pub share: Share,
}

impl ViewSection for Capital {
    fn build(id: AgeAggregateId, cx: &Imports) -> Self {
        let c = id.select(cx.columns);
        Capital::new(
            |metric: &str| id.metric_name(metric),
            cx.v,
            &c.cap,
            &c.cap_profit,
            &c.cap_loss,
            cx.mappings,
            cx.windows,
        )
    }
}

impl Deref for SharedCapital {
    type Target = Capital;
    fn deref(&self) -> &Capital {
        &self.capital
    }
}

impl ViewSection for SharedCapital {
    fn build(id: AgeAggregateId, cx: &Imports) -> Self {
        Self {
            capital: Capital::build(id, cx),
            share: cx.share_of_all(
                id,
                "capital_share",
                &id.select(cx.columns).cap,
                &cx.columns.all.cap,
            ),
        }
    }
}
