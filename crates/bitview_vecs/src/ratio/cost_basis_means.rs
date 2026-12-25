use bitview_primitives::choices;
use bitview_primitives::leads;
use bitview_primitives::{Multiple, PriceRatio};
use bitview_traversable::{State, Traversable};
use bitview_primitives::{Cents, Dollars, Height, Version};
use derive_more::Deref;
use vecdb::{BinaryTransform, Ident, ReadableBoxedVec, ReadableCloneableVec};

use crate::{
    IndexSources, LazyIndexedVec, LazyPerBlock, LazyRatioPerBlock, PercentilesVecs, Price,
    ops::Quotient, shapes::ByPercentile,
};

/// Of the stored spot ratios to the capitalized price: from the exact sums, not the price rounded
/// to the cent.
pub const BY_DOLLAR_RATIO_VERSION: Version = Version::new(4);

/// A cohort's creation prices: its means with their spot ratios, and the percentile views of
/// grid prices another owner stores and computes. Owners keep both as their own documented
/// `by_coin` and `by_dollar` fields.
pub struct CostBasisMeans {
    pub by_coin: CostBasisByCoin,
    pub by_dollar: CostBasisByDollar,
}

#[derive(Clone, Traversable)]
pub struct CostBasisByCoin {
    /// The price is undefined (null) while the cohort holds no supply.
    #[traversable(lead = leads::REALIZED_PRICE)]
    pub avg: RealizedPriceWithMvrv,
    /// The price is undefined (null) while the cohort holds no supply.
    #[traversable(lead = leads::REALIZED_PRICE)]
    realized_price: Price<LazyPerBlock<Cents, State>>,
    /// On the price grid: creation prices rounded to four significant digits of the price in cents
    /// (exact cents under $100, then steps of at most 0.1% up to $42,949,672.94, where higher
    /// prices cap). Undefined (null) without supply.
    #[traversable(flatten)]
    #[traversable(lead = "Cost basis percentile: the price that part of the bitcoin held was bought below. Here, that part is about")]
    pub percentiles: ByPercentile<Price<LazyPerBlock<Cents, State>>>,
    /// Median realized price: the weighted median, on the price grid: creation prices rounded to
    /// four significant digits of the price in cents (exact cents under $100, then steps of at
    /// most 0.1% up to $42,949,672.94, where higher prices cap). Undefined (null) without supply.
    #[traversable(lead = leads::MEDIAN_REALIZED_PRICE)]
    median_realized_price: Price<LazyPerBlock<Cents, State>>,
}

/// The realized price with its spot ratio, which is the MVRV: market cap over realized cap, not over
/// the cent-rounded price. It exists for those descriptions; clients see a `PriceWithMvrv`.
#[derive(Clone, Deref, Traversable)]
#[traversable(client = "PriceWithMvrv")]
#[traversable(choice = choices::SHOWN, opens = price)]
pub struct RealizedPriceWithMvrv {
    #[deref]
    #[traversable(flatten, rename = "value", twin)]
    #[traversable(choice = "the price")]
    price: Price<LazyPerBlock<Cents, State>>,
    /// Spot price divided by the price described above, taken before that price is rounded to the
    /// cent: the cohort's market cap divided by its realized cap, the same values as its MVRV.
    /// Undefined (null) while realized cap is zero.
    #[traversable(priced, twin)]
    #[traversable(lead = leads::PRICE_RATIO)]
    #[traversable(choice = "price divided by it")]
    ratio: LazyPerBlock<Multiple, State>,
    /// MVRV (market value to realized value) divides the cohort's market cap by its realized cap.
    /// It is undefined (null) while realized cap is zero.
    #[traversable(priced)]
    #[traversable(lead = "MVRV: the price divided by what holders paid on average (the ratio of market value to realized value). Above 1, holders are ahead overall; below 1, behind.")]
    mvrv: LazyPerBlock<Multiple, State>,
    /// The ratio as the Rarity Meter ranks it, which caps early blocks (see [`PriceRatio`]).
    #[traversable(skip)]
    pub price_ratio: ReadableBoxedVec<Height, PriceRatio>,
}

/// The capitalized price with its spot ratio, stored from the exact sums: clients see a
/// [`crate::PriceWithRatio`], under a description of its own.
#[derive(Clone, Deref, Traversable)]
#[traversable(client = "PriceWithRatio")]
#[traversable(choice = choices::SHOWN, opens = price)]
pub struct CapitalizedPriceWithRatio {
    #[deref]
    #[traversable(flatten, rename = "value", twin)]
    #[traversable(choice = "the price")]
    price: Price<LazyPerBlock<Cents, State>>,
    /// Spot price divided by the price described above, taken before that price is rounded to the
    /// cent; undefined (null) while the coins' creation value is zero.
    #[traversable(priced)]
    #[traversable(flatten, rename = "ratio")]
    #[traversable(lead = leads::PRICE_RATIO)]
    #[traversable(choice = "price divided by it")]
    pub relative: LazyRatioPerBlock<PriceRatio, State, Multiple>,
}

#[derive(Clone, Traversable)]
pub struct CostBasisByDollar {
    /// The weighted mean; undefined (null) while the cohort's USD value at creation is zero.
    #[traversable(lead = leads::CAPITALIZED_PRICE)]
    pub avg: CapitalizedPriceWithRatio,
    /// Capitalized price: the weighted mean; undefined (null) while the cohort's USD value at
    /// creation is zero.
    #[traversable(lead = leads::CAPITALIZED_PRICE)]
    capitalized_price: Price<LazyPerBlock<Cents, State>>,
    /// On the price grid: creation prices rounded to four significant digits of the price in cents
    /// (exact cents under $100, then steps of at most 0.1% up to $42,949,672.94, where higher
    /// prices cap). Undefined (null) while the cohort's capital is zero.
    #[traversable(flatten)]
    #[traversable(lead = "Cost basis percentile, by dollars: the price that part of the money paid for the bitcoin held was paid below. Here, that part is about")]
    pub percentiles: ByPercentile<Price<LazyPerBlock<Cents, State>>>,
    /// Median capitalized price: the weighted median, on the price grid: creation prices rounded to
    /// four significant digits of the price in cents (exact cents under $100, then steps of at most
    /// 0.1% up to $42,949,672.94, where higher prices cap). Undefined (null) while the cohort's
    /// capital is zero.
    #[traversable(lead = leads::MEDIAN_CAPITALIZED_PRICE)]
    median_capitalized_price: Price<LazyPerBlock<Cents, State>>,
}

impl CostBasisMeans {
    /// `name` gives each id from its metric (`cost_basis_by_coin_avg` ->
    /// `sth_cost_basis_by_coin_avg`). The means are lazy over `realized_price` and
    /// `capitalized_price`; the realized price's spot ratio and the MVRV over `market_cap` and
    /// `realized_cap`, and the capitalized price's ratio over `capitalized_ratio`. The median aliases
    /// take `percentile_version`, the version of the percentiles' owner.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: impl Fn(&str) -> String,
        version: Version,
        percentile_version: Version,
        realized_price: &impl ReadableCloneableVec<Height, Cents>,
        capitalized_price: &impl ReadableCloneableVec<Height, Cents>,
        capitalized_ratio: &impl ReadableCloneableVec<Height, PriceRatio>,
        market_cap: &impl ReadableCloneableVec<Height, Dollars>,
        realized_cap: &impl ReadableCloneableVec<Height, Cents>,
        by_coin: &PercentilesVecs,
        by_dollar: &PercentilesVecs,
        indexes: &IndexSources,
    ) -> Self {
        let mvrv_name = name("mvrv");
        let ratio_name = name("cost_basis_by_coin_avg_ratio");
        let mvrv_source = LazyIndexedVec::new(
            &format!("{mvrv_name}_source"),
            version,
            market_cap,
            realized_cap,
            over_realized_cap::<Multiple>,
        );
        let price_ratio = LazyIndexedVec::new(
            &format!("{ratio_name}_ppm"),
            version,
            market_cap,
            realized_cap,
            over_realized_cap::<PriceRatio>,
        )
        .read_only_boxed_clone();
        Self {
            by_coin: CostBasisByCoin {
                avg: RealizedPriceWithMvrv {
                    price: Price::from_height_source(
                        &name("cost_basis_by_coin_avg"),
                        version,
                        realized_price,
                        indexes,
                    ),
                    ratio: LazyPerBlock::from_height_source::<Ident>(
                        &ratio_name,
                        version,
                        &mvrv_source,
                        indexes,
                    ),
                    mvrv: LazyPerBlock::from_height_source::<Ident>(
                        &mvrv_name,
                        version,
                        &mvrv_source,
                        indexes,
                    ),
                    price_ratio,
                },
                realized_price: Price::from_height_source(
                    &name("realized_price"),
                    version,
                    realized_price,
                    indexes,
                ),
                percentiles: by_coin.prices.clone(),
                median_realized_price: Price::from_lazy_cents_source(
                    &name("median_realized_price"),
                    percentile_version,
                    &by_coin.median.cents,
                ),
            },
            by_dollar: CostBasisByDollar {
                avg: CapitalizedPriceWithRatio {
                    price: Price::from_height_source(
                        &name("cost_basis_by_dollar_avg"),
                        version,
                        capitalized_price,
                        indexes,
                    ),
                    relative: LazyRatioPerBlock::from_height_source(
                        &name("cost_basis_by_dollar_avg_ratio"),
                        version + BY_DOLLAR_RATIO_VERSION,
                        capitalized_ratio,
                        indexes,
                    ),
                },
                capitalized_price: Price::from_height_source(
                    &name("capitalized_price"),
                    version,
                    capitalized_price,
                    indexes,
                ),
                percentiles: by_dollar.prices.clone(),
                median_capitalized_price: Price::from_lazy_cents_source(
                    &name("median_capitalized_price"),
                    percentile_version,
                    &by_dollar.median.cents,
                ),
            },
        }
    }
}

/// Market cap over realized cap: spot over the realized price, that price not rounded.
fn over_realized_cap<P: From<f64>>(_: Height, market: Dollars, realized: Cents) -> P {
    Quotient::<P>::apply(market, Dollars::from(realized))
}
