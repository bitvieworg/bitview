use bitview_primitives::leads;
use crate::{
    families::CumulativeFiat,
    metrics::{RealizedBlockData, derived::net_pnl},
};
use bitview_cohort::{CohortContext, CohortId};
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_traversable::Traversable;
use bitview_vecs::{
    LazyFiatPerBlockCumulativeWithSums, LazyIndexedVec, LazyWindowStartVec, shapes::Windows,
};
use bitview_error::Result;
use bitview_primitives::{CentsSigned, Version};
use vecdb::{Database, Rw, StorageMode};

#[derive(Traversable)]
pub struct CreationRealized<M: StorageMode = Rw> {
    /// Profit realized by the cohort's outputs: spending value minus
    /// creation-date value, counted only for profitable spends.
    #[traversable(lead = leads::REALIZED_PROFIT)]
    pub profit: CumulativeFiat<M>,
    /// Loss realized by the cohort's outputs: creation-date value minus
    /// spending value, counted only for losing spends.
    #[traversable(lead = leads::REALIZED_LOSS)]
    pub loss: CumulativeFiat<M>,
    /// Net realized profit and loss of the cohort's outputs when spent:
    /// realized profit minus realized loss.
    #[traversable(lead = leads::NET_REALIZED_PNL)]
    pub net_pnl: LazyFiatPerBlockCumulativeWithSums<CentsSigned>,
    /// Creation-date value destroyed by the cohort's spent outputs: the sum of
    /// each spent output's creation price multiplied by its BTC value.
    #[traversable(lead = leads::VALUE_DESTROYED)]
    pub value_destroyed: CumulativeFiat<M>,
}

impl CreationRealized {
    pub(super) fn import(
        db: &Database,
        cohort: CohortId,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        let name = |metric: &str| CohortContext::Utxo.metric_name(cohort, metric);
        let flow_version = version + Version::ONE;
        let flow = |metric: &str| {
            CumulativeFiat::import(db, &name(metric), flow_version, mappings, window_starts)
        };
        let profit = flow("realized_profit")?;
        let loss = flow("realized_loss")?;
        // Net is the running totals' difference: read, not stored.
        let net = LazyIndexedVec::new(
            &name("net_realized_pnl_cumulative_cents_source"),
            flow_version,
            profit.stored.cumulative_source(),
            loss.stored.cumulative_source(),
            net_pnl,
        );
        let net_pnl = LazyFiatPerBlockCumulativeWithSums::from_cumulative_cents_source(
            &name("net_realized_pnl"),
            flow_version,
            &net,
            mappings,
            window_starts,
        );
        Ok(Self {
            profit,
            loss,
            net_pnl,
            value_destroyed: flow("value_destroyed")?,
        })
    }

    #[inline(always)]
    pub(super) fn push(&mut self, values: &RealizedBlockData) {
        self.profit.push_block(values.profit);
        self.loss.push_block(values.loss);
        self.value_destroyed.push_block(values.value_destroyed);
    }
}
