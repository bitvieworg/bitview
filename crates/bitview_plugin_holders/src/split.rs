use bitview_cohort::AgeAggregateId;
use bitview_distribution::metrics::{SplitColumns, holding::StoredSide};
use vecdb::StorageMode;

use crate::Vecs;

impl<M: StorageMode> Vecs<M> {
    pub fn split(&self, id: AgeAggregateId) -> SplitColumns<'_, M> {
        let c = id.select(&self.columns);
        SplitColumns {
            supplies: [&c.supply, &c.supply_profit],
            stored: StoredSide::Profit,
            capitals: [&c.cap_profit, &c.cap_loss],
            unrealized: [&c.unrealized_profit, &c.unrealized_loss],
        }
    }
}
