use bitview_primitives::leads;
use bitview_cohort::AgeAggregateId;
use bitview_plugin_mappings::Vecs as Mappings;
use bitview_plugin_profitability::CostBasisVecs;
use bitview_primitives::PartsPerMillion32;
use bitview_traversable::{State, Traversable};
use bitview_vecs::{
    CostBasisByCoin, CostBasisByDollar, CostBasisMeans, Density, LazyPerBlock, LazyPercentPerBlock,
    PerBlock, Price,
};
use bitview_primitives::{Cents, Dollars, Height, Version};
use vecdb::ReadableCloneableVec;

use crate::columns::Columns;

/// Creation-price statistics of the cohort's unspent outputs.
#[derive(Clone, Traversable)]
#[traversable(client = "HoldersCostBasis")]
pub struct CostBasis {
    /// Creation prices (spot when each output was created) of the cohort's unspent outputs,
    /// weighted by satoshis.
    #[traversable(also(
        "cost_basis_by_coin_p",
        "This is one of the cost basis quantiles: a point of the cost basis distribution, also called URPD (UTXO realized price distribution). `/api/urpd/{cohort}` gives the whole distribution (add `weight=wakefulness` for awake coins, `weight=mobility` for mobile ones), and Studio draws it through time as a heatmap. Some sites' cost basis heatmap is a different picture: it files each address under its average price."
    ))]
    pub by_coin: CostBasisByCoin,
    /// Creation prices (spot when each output was created) of the cohort's unspent outputs,
    /// weighted by each output's USD value at creation.
    pub by_dollar: CostBasisByDollar,
    /// The lowest price any of the cohort's unspent outputs was created at (its origin block's
    /// price), exactly, not on the price grid (a price over $42,949,672.94 held there). Undefined
    /// (null) without supply.
    #[traversable(lead = "Lowest cost basis: the lowest price paid for any coin held. One coin is enough to set it, however small.")]
    pub min: Price<LazyPerBlock<Cents, State>>,
    /// The highest price any of the cohort's unspent outputs was created at (its origin block's
    /// price), exactly, not on the price grid (a price over $42,949,672.94 held there). Undefined
    /// (null) without supply.
    #[traversable(lead = "Highest cost basis: the highest price paid for any coin held. One coin is enough to set it, however small.")]
    pub max: Price<LazyPerBlock<Cents, State>>,
    /// Share of the cohort's unspent supply with a creation price near spot; undefined (null)
    /// without supply or a positive spot price. Other sites call the whole share, in
    /// profit and in loss, realized supply density, and also count it within 10% or 15%.
    #[traversable(priced)]
    #[traversable(
        lead = leads::SUPPLY_NEAR_THE_PRICE
    )]
    pub supply_density: Density<LazyPercentPerBlock<PartsPerMillion32, State>>,
    /// Share of the cohort's capital (satoshis times creation price) with a creation
    /// price near spot; undefined (null) without capital or a positive spot price.
    #[traversable(priced)]
    #[traversable(
        lead = leads::CAPITAL_NEAR_THE_PRICE
    )]
    pub capital_density: Density<LazyPercentPerBlock<PartsPerMillion32, State>>,
}

impl CostBasis {
    /// The means are lazy over the cohort's columns, MVRV and the realized price's ratio over
    /// `market_cap` and the realized cap column, the rest over `sources`.
    pub(crate) fn new(
        id: AgeAggregateId,
        v: Version,
        c: &Columns,
        market_cap: &impl ReadableCloneableVec<Height, Dollars>,
        mappings: &Mappings,
        sources: &CostBasisVecs,
    ) -> Self {
        let name = |metric: &str| id.metric_name(metric);
        let sources_v = CostBasisVecs::version(v);
        let price = |metric, source: &Price<PerBlock<Cents, State>>| {
            Price::from_height_source(&name(metric), sources_v, &source.cents.height, mappings)
        };
        let CostBasisMeans { by_coin, by_dollar } = CostBasisMeans::new(
            name,
            v,
            v,
            &c.price,
            &c.capitalized_price,
            &c.capitalized_ratio,
            market_cap,
            &c.cap,
            id.select(&sources.by_coin),
            id.select(&sources.by_dollar),
            mappings,
        );
        Self {
            by_coin,
            by_dollar,
            min: price("cost_basis_min", id.select(&sources.min)),
            max: price("cost_basis_max", id.select(&sources.max)),
            supply_density: id.select(&sources.supply_density).series.clone(),
            capital_density: id.select(&sources.capital_density).series.clone(),
        }
    }
}
