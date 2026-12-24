use bitview_plugin_mappings::Vecs as Mappings;
use bitview_primitives::{Cents, Height, Percent, Version};
use bitview_traversable::{RunningTotal, State, Traversable};
use bitview_vecs::{LazyFlow, LazyFlowRatio, Resolutions};
use vecdb::{BinaryTransform, ReadableBoxedVec, ReadableCloneableVec};

/// What all coins gained and lost when spent in a period, against the market cap at its end.
#[derive(Clone, Traversable)]
pub struct RealizedToMarketCap {
    /// The realized profit of a block, a day or any other period, divided by the market cap at its
    /// end, so that days years apart compare. A coin can be spent many times in a period, so a long
    /// one can pass 100%: the gains of 2011 came to 156% of the market cap at its end. Null before
    /// the first exchange price (block 74,641, August 2010).
    #[traversable(lead = "Realized profit to market cap: the gains on the coins spent in a period, against the market cap at its end.")]
    profit: LazyFlowRatio<Cents, Cents, Percent>,
    /// The realized loss of a block, a day or any other period, divided by the market cap at its
    /// end, so that days years apart compare. A coin can be spent many times in a period, so a long
    /// one can pass 100%: the losses of 2011 came to 99% of the market cap at its end. Null before
    /// the first exchange price (block 74,641, August 2010).
    #[traversable(lead = "Realized loss to market cap: the losses on the coins spent in a period, against the market cap at its end.")]
    loss: LazyFlowRatio<Cents, Cents, Percent>,
}

impl RealizedToMarketCap {
    /// Over the running totals of profit and loss.
    pub(crate) fn new(
        version: Version,
        profit: &impl ReadableCloneableVec<Height, Cents>,
        loss: &impl ReadableCloneableVec<Height, Cents>,
        market_cap: &ReadableBoxedVec<Height, Cents>,
        mappings: &Mappings,
    ) -> Self {
        let cap = Resolutions::<_, State>::from_source("market_cap_source", market_cap, version, mappings);
        let share = |name: &str, total: Resolutions<Cents, RunningTotal>| {
            LazyFlowRatio::over_level::<ShareOfCap, _>(name, version, &LazyFlow::new(name, version, &total), &cap)
        };
        Self {
            profit: share(
                "realized_profit_to_market_cap",
                Resolutions::from_source("realized_profit_source", profit, version, mappings),
            ),
            loss: share(
                "realized_loss_to_market_cap",
                Resolutions::from_source("realized_loss_source", loss, version, mappings),
            ),
        }
    }
}

struct ShareOfCap;

impl BinaryTransform<Cents, Cents, Percent> for ShareOfCap {
    #[inline(always)]
    fn apply(realized: Cents, cap: Cents) -> Percent {
        Percent::from(f64::from(realized) / f64::from(cap) * 100.0)
    }
}
