use bitview_primitives::leads;
use bitview_cohort::AgeAggregateId;
use bitview_primitives::{Multiple, PartsPerMillion32};
use bitview_traversable::Traversable;
use bitview_vecs::{
    LazyFiatPerBlockCumulativeWithSums, LazyIndexedVec, RatioRollingWindows, RollingWindows,
    ops::Quotient,
};
use bitview_error::Result;
use bitview_primitives::{Cents, CentsSigned, Height};
use vecdb::{ComputeVec, ReadableCloneableVec, Rw, StorageMode};

use crate::section::{CohortCompute, Imports, Section};

#[derive(Traversable)]
#[traversable(client = "HoldersRealized")]
pub struct Realized<M: StorageMode = Rw> {
    /// Profit realized by the cohort's outputs: spending value minus
    /// creation-date value, counted only for profitable spends.
    #[traversable(lead = leads::REALIZED_PROFIT)]
    pub profit: LazyFiatPerBlockCumulativeWithSums<Cents>,
    /// Loss realized by the cohort's outputs: creation-date value minus
    /// spending value, counted only for losing spends.
    #[traversable(lead = leads::REALIZED_LOSS)]
    pub loss: LazyFiatPerBlockCumulativeWithSums<Cents>,
    /// Net realized profit and loss of the cohort's outputs when spent:
    /// realized profit minus realized loss.
    #[traversable(lead = leads::NET_REALIZED_PNL)]
    pub net_pnl: LazyFiatPerBlockCumulativeWithSums<CentsSigned>,
    /// Gross realized profit and loss: realized profit plus realized loss.
    #[traversable(lead = "Gross realized profit and loss: the gains plus the losses on the coins spent. It is high when coins are spent far from the price paid for them, above or below.")]
    pub gross_pnl: LazyFiatPerBlockCumulativeWithSums<Cents>,
    /// Realized profit divided by realized loss over the window; undefined (null) when that
    /// realized loss is zero, or while the window reaches before the first exchange price (block
    /// 74,641, August 2010).
    #[traversable(
        lead = "Realized profit to loss: the gains on the coins spent, divided by the losses. At 3, three dollars were gained for each one lost."
    )]
    pub profit_to_loss: RollingWindows<Multiple, M>,
    /// Creation-time value of the outputs spent.
    #[traversable(lead = leads::VALUE_DESTROYED)]
    pub value_destroyed: LazyFiatPerBlockCumulativeWithSums<Cents>,
    /// Peak regret: how much more each spent output was worth at its highest spot price from
    /// its creation block through its spending block than when it was spent.
    #[traversable(
        lead = "Realized peak regret: how much more spent coins were worth at their highest price while held than when spent."
    )]
    pub peak_regret: LazyFiatPerBlockCumulativeWithSums<Cents>,
    /// Spent output profit ratio (SOPR): spend-time value in US dollars of the outputs spent
    /// over the window divided by their creation-time value (value destroyed); undefined (null)
    /// when that value is zero, or while the window reaches before the first exchange price (block
    /// 74,641, August 2010).
    #[traversable(
        lead = "SOPR (spent output profit ratio): what spent coins were worth when spent, divided by what was paid for them. Above 1, coins were spent at a gain overall; below 1, at a loss."
    )]
    pub sopr: RollingWindows<Multiple, M>,
    /// Gross realized profit and loss over the window divided by the realized cap; undefined
    /// (null) when the realized cap is zero or the window reaches before the first exchange price
    /// (block 74,641).
    #[traversable(
        lead = "Sell-side risk ratio: the gains plus the losses on spent coins, divided by what all coins held cost. Low when coins are spent near the price paid for them."
    )]
    pub sell_side_risk_ratio: RatioRollingWindows<PartsPerMillion32, M>,
}
impl Section for Realized {
    fn import(id: AgeAggregateId, cx: &Imports) -> Result<Self> {
        let Imports {
            db, v, mappings, ..
        } = *cx;
        let c = id.select(cx.columns);
        // Net and gross are the running totals' difference and sum: read, not stored.
        let net_pnl = LazyIndexedVec::new(
            &id.metric_name("net_realized_pnl_cumulative_cents_source"),
            v,
            &c.profit,
            &c.loss,
            |_, profit: Cents, loss: Cents| CentsSigned::from_difference(profit, loss),
        );
        let gross_pnl = LazyIndexedVec::new(
            &id.metric_name("gross_realized_pnl_cumulative_cents_source"),
            v,
            &c.profit,
            &c.loss,
            |_, profit: Cents, loss: Cents| profit + loss,
        );
        Ok(Self {
            profit: flow(cx, &id.metric_name("realized_profit"), &c.profit),
            loss: flow(cx, &id.metric_name("realized_loss"), &c.loss),
            net_pnl: LazyFiatPerBlockCumulativeWithSums::from_cumulative_cents_source(
                &id.metric_name("net_realized_pnl"),
                v,
                &net_pnl,
                mappings,
                cx.windows,
            ),
            gross_pnl: flow(cx, &id.metric_name("gross_realized_pnl"), &gross_pnl),
            profit_to_loss: RollingWindows::import(
                db,
                &id.metric_name("realized_profit_to_loss"),
                v,
                mappings,
            )?,
            value_destroyed: flow(cx, &id.metric_name("value_destroyed"), &c.value_destroyed),
            peak_regret: flow(cx, &id.metric_name("realized_peak_regret"), &c.peak_regret),
            sopr: RollingWindows::import(db, &id.metric_name("sopr"), v, mappings)?,
            sell_side_risk_ratio: RatioRollingWindows::import(
                db,
                &id.metric_name("sell_side_risk_ratio"),
                v,
                mappings,
            )?,
        })
    }
    fn compute(&mut self, cx: &CohortCompute) -> Result<()> {
        let CohortCompute {
            from,
            c,
            activity,
            exit,
            ..
        } = *cx;
        for ((target, profit), loss) in self
            .profit_to_loss
            .as_mut_array()
            .into_iter()
            .zip(self.profit.sum.as_array())
            .zip(self.loss.sum.as_array())
        {
            target.height.compute_binary::<_, _, Quotient<Multiple>>(
                from,
                &profit.cents.height,
                &loss.cents.height,
                exit,
            )?;
        }
        for ((target, created), destroyed) in self
            .sopr
            .as_mut_array()
            .into_iter()
            .zip(activity.transfer_volume.sum.0.as_array())
            .zip(self.value_destroyed.sum.as_array())
        {
            target.height.compute_binary::<_, _, Quotient<Multiple>>(
                from,
                &created.cents.height,
                &destroyed.cents.height,
                exit,
            )?;
        }
        for (target, pnl) in self
            .sell_side_risk_ratio
            .as_mut_array()
            .into_iter()
            .zip(self.gross_pnl.sum.as_array())
        {
            target
                .fixed
                .height
                .compute_binary::<_, _, Quotient<PartsPerMillion32>>(
                    from,
                    &pnl.cents.height,
                    &c.cap,
                    exit,
                )?;
        }
        Ok(())
    }
}

fn flow(
    cx: &Imports,
    name: &str,
    source: &impl ReadableCloneableVec<Height, Cents>,
) -> LazyFiatPerBlockCumulativeWithSums<Cents> {
    LazyFiatPerBlockCumulativeWithSums::from_cumulative_cents_source(
        name,
        cx.v,
        source,
        cx.mappings,
        cx.windows,
    )
}
