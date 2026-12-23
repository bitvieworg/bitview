use bitview_primitives::leads;
use crate::{families::Fiat, metrics::derived::net_pnl};
use bitview_cohort::{CohortContext, CohortId};
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_traversable::{State, Traversable};
use bitview_vecs::{LazyFiatPerBlock, LazyIndexedVec};
use bitview_error::Result;
use bitview_primitives::{CentsSigned, Version};
use vecdb::{Database, Rw, StorageMode};

use crate::state::UnrealizedState;

#[derive(Traversable)]
pub struct CreationUnrealized<M: StorageMode = Rw> {
    /// Unrealized profit of the cohort's unspent outputs: market value at the
    /// represented block minus creation-date value, summed where spot is above
    /// creation price.
    #[traversable(
        lead = leads::UNREALIZED_PROFIT
    )]
    pub profit: Fiat<M>,
    /// Unrealized loss of the cohort's unspent outputs: creation-date value
    /// minus market value at the represented block, summed where spot is below
    /// creation price.
    #[traversable(
        lead = leads::UNREALIZED_LOSS
    )]
    pub loss: Fiat<M>,
    /// Net unrealized profit and loss of the cohort: unrealized profit minus
    /// unrealized loss.
    #[traversable(lead = leads::NET_UNREALIZED_PNL)]
    net_pnl: LazyFiatPerBlock<CentsSigned, State>,
}

impl CreationUnrealized {
    pub(super) fn import(
        db: &Database,
        cohort: CohortId,
        version: Version,
        mappings: &MappingsVecs,
    ) -> Result<Self> {
        let name = |metric: &str| CohortContext::Utxo.metric_name(cohort, metric);
        let amount =
            |metric: &str| Fiat::import(db, &name(metric), version + Version::ONE, mappings);
        let profit = amount("unrealized_profit")?;
        let loss = amount("unrealized_loss")?;
        // Net is the stored sides' difference: read, not stored.
        let net = LazyIndexedVec::new(
            &name("net_unrealized_pnl_cents_source"),
            version,
            &profit.stored,
            &loss.stored,
            net_pnl,
        );
        let net_pnl = LazyFiatPerBlock::from_cents_source(
            &name("net_unrealized_pnl"),
            version,
            &net,
            mappings,
        );
        Ok(Self { profit, loss, net_pnl })
    }

    #[inline(always)]
    pub(super) fn push(&mut self, state: &UnrealizedState) {
        self.profit.push(state.unrealized_profit);
        self.loss.push(state.unrealized_loss);
    }
}
