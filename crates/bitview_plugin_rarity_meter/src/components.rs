use bitview_primitives::{choices, leads};
use bitview_cohort::{AgeAggregate, AgeAggregateId};
use bitview_compute::NumericValue;
use bitview_plugin_coinflow::Vecs as CoinflowVecs;
use bitview_plugin_cointime::Vecs as CointimeVecs;
use bitview_plugin_holders::Vecs as HoldersVecs;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_plugin_price::Vecs as PriceVecs;
use bitview_primitives::Lengths;
use bitview_traversable::{State, Traversable};
use bitview_vecs::{CostBasisByCoin, CostBasisByDollar, LazyPerBlock, Price, PriceWithRatio};
use bitview_error::{Error, Result};
use bitview_exit::Exit;
use bitview_primitives::{Cents, Height, PriceRatio, Version};
use rayon::prelude::*;
use vecdb::{Database, ReadableCloneableVec, Rw, StorageMode};

use super::{Component, lazy_component::LazyComponent};

/// The reference prices whose spot ratios the meter ranks: every holder cohort's four creation
/// prices, of its coins, its awake coins and its mobile coins, and the cointime prices. Each
/// component's series follow its price's id: its bands `<price>_rarity_<percentile>`
/// (`sth_median_realized_price_rarity_p1`), their ratios `<price>_ratio_rarity_<percentile>`; a
/// price with no stored spot ratio (a median, CVDD, the balanced and delta prices) also publishes
/// its price and a lazy spot ratio (`sth_median_realized_price`, `..._ratio`).
#[derive(Traversable)]
pub struct Components<M: StorageMode = Rw> {
    #[traversable(flatten)]
    cohorts: AgeAggregate<BySupply<M>, AllComponents<M>>,
}

/// All coins' prices, and the cointime prices.
#[derive(Traversable)]
#[traversable(choice = "Which price")]
pub struct AllComponents<M: StorageMode = Rw> {
    #[traversable(flatten)]
    cohort: BySupply<M>,
    /// Cointime vaulted price: realized price divided by one minus liveliness,
    /// where liveliness is cumulative coinblocks destroyed divided by
    /// cumulative coinblocks created.
    #[traversable(choice, lead = leads::VAULTED_PRICE)]
    vaulted_price: Component<M>,
    /// Cointime True Market Mean: realized capitalization minus cumulative
    /// issuance-date subsidy value, divided by active supply; active supply is
    /// circulating supply multiplied by liveliness.
    #[traversable(choice, lead = leads::TRUE_MARKET_MEAN)]
    true_market_mean: Component<M>,
    /// Cointime price: cumulative cointime value destroyed divided by cumulative coinblocks
    /// stored, as a price per BTC.
    #[traversable(choice, lead = leads::COINTIME_PRICE)]
    cointime_price: Component<M>,
    /// Active price: realized price divided by liveliness, cumulative coinblocks destroyed over
    /// cumulative coinblocks created.
    #[traversable(choice, lead = leads::ACTIVE_PRICE)]
    active_price: Component<M>,
    /// CVDD: coin days destroyed valued at spot and summed, over the market's age in days and
    /// 6 million.
    #[traversable(choice, lead = leads::CVDD)]
    cvdd: LazyComponent<M>,
    /// Balanced price: the realized price less the transferred price.
    #[traversable(choice, lead = leads::BALANCED_PRICE)]
    balanced_price: LazyComponent<M>,
    /// Delta price: realized capitalization less average capitalization, per coin.
    #[traversable(choice, lead = leads::DELTA_PRICE)]
    delta_price: LazyComponent<M>,
}

/// A cohort's prices: of its coins, and of its awake and mobile coins.
#[derive(Traversable)]
#[traversable(choice = choices::COINS)]
pub struct BySupply<M: StorageMode = Rw> {
    #[traversable(flatten)]
    raw: CohortComponents<M>,
    /// The cohort's awake supply: each age range weighted by its wakefulness.
    #[traversable(choice, lead = "Awake coins: those taking part in the economy at the time, from how much of each age's holding time has been spent.")]
    awake: CohortComponents<M>,
    /// The cohort's mobile supply: each age range weighted by its mobility.
    #[traversable(choice, lead = "Mobile coins: each counted by how big a part coins of its age play in the economy at the time.")]
    mobile: CohortComponents<M>,
}

/// A supply's means and medians.
#[derive(Traversable)]
#[traversable(choice = "Which price", opens = realized_price)]
pub struct CohortComponents<M: StorageMode = Rw> {
    #[traversable(choice, lead = leads::REALIZED_PRICE)]
    realized_price: Component<M>,
    /// Capitalized price: the mean creation price weighted by value at creation.
    #[traversable(choice, lead = leads::CAPITALIZED_PRICE)]
    capitalized_price: Component<M>,
    /// The median creation price, weighted by BTC supply.
    #[traversable(choice, lead = leads::MEDIAN_REALIZED_PRICE)]
    #[traversable(sheet = Holders, group = CostBasis)]
    median_realized_price: LazyComponent<M>,
    /// The median creation price, weighted by creation-date USD value.
    #[traversable(choice, lead = leads::MEDIAN_CAPITALIZED_PRICE)]
    #[traversable(sheet = Holders, group = CostBasis)]
    median_capitalized_price: LazyComponent<M>,
}

struct Imports<'a> {
    db: &'a Database,
    version: Version,
    mappings: &'a MappingsVecs,
    price: &'a PriceVecs,
}

impl Imports<'_> {
    /// The component of a price whose owner has its spot ratio.
    fn mean(
        &self,
        name: &str,
        price: &Price<LazyPerBlock<Cents, State>>,
        ratio: &impl ReadableCloneableVec<Height, PriceRatio>,
    ) -> Result<Component> {
        Component::import(
            self.db,
            name,
            self.version,
            self.mappings,
            &price.cents.height,
            ratio,
        )
    }

    /// The component of a price with no stored spot ratio, with a lazy one over `unrounded`, the
    /// price before it is rounded to the cent.
    fn lazy<D: NumericValue>(
        &self,
        name: &str,
        price: &Price<LazyPerBlock<Cents, State>>,
        unrounded: &impl ReadableCloneableVec<Height, D>,
    ) -> Result<LazyComponent> {
        LazyComponent::import(
            self.db,
            name,
            self.version,
            self.mappings,
            &price.cents.height,
            unrounded,
            &self.price.spot.cents.height,
        )
    }

    /// The component of a median: a coin's creation price, in whole cents already.
    fn median(
        &self,
        name: &str,
        price: &Price<LazyPerBlock<Cents, State>>,
    ) -> Result<LazyComponent> {
        self.lazy(name, price, &price.cents.height)
    }

    /// One cohort's components, its supply's prices from each owner's cost basis.
    fn by_supply(
        &self,
        id: AgeAggregateId,
        [raw, awake, mobile]: [(&CostBasisByCoin, &CostBasisByDollar); 3],
    ) -> Result<BySupply> {
        let cohort = |supply: &str, (by_coin, by_dollar): (&CostBasisByCoin, &CostBasisByDollar)| {
            let name = |basis: &str| id.metric_name(&format!("{supply}{basis}"));
            Ok::<_, Error>(CohortComponents {
                realized_price: self.mean(
                    &name("realized_price"),
                    &by_coin.avg,
                    &by_coin.avg.price_ratio,
                )?,
                capitalized_price: self.mean(
                    &name("capitalized_price"),
                    &by_dollar.avg,
                    &by_dollar.avg.relative.fixed.height,
                )?,
                median_realized_price: self
                    .median(&name("median_realized_price"), &by_coin.percentiles.median)?,
                median_capitalized_price: self
                    .median(&name("median_capitalized_price"), &by_dollar.percentiles.median)?,
            })
        };
        Ok(BySupply {
            raw: cohort("", raw)?,
            awake: cohort("awake_", awake)?,
            mobile: cohort("mobile_", mobile)?,
        })
    }
}

impl Components {
    pub(crate) fn import(
        db: &Database,
        version: Version,
        mappings: &MappingsVecs,
        holders: &HoldersVecs,
        cointime: &CointimeVecs,
        coinflow: &CoinflowVecs,
        price: &PriceVecs,
    ) -> Result<Self> {
        let imports = Imports {
            db,
            version,
            mappings,
            price,
        };
        let raw = &holders.cohorts;
        let awake = &cointime.aggregate.cohorts;
        let mobile = &coinflow.aggregate.cohorts;
        // Each cohort's raw, awake and mobile cost bases, one row per cohort.
        macro_rules! by_supply {
            ($id:ident, $cohort:ident) => {
                imports.by_supply(
                    AgeAggregateId::$id,
                    [
                        (&raw.$cohort.cost_basis.by_coin, &raw.$cohort.cost_basis.by_dollar),
                        (
                            &awake.$cohort.awake.cost_basis.by_coin,
                            &awake.$cohort.awake.cost_basis.by_dollar,
                        ),
                        (
                            &mobile.$cohort.mobile.cost_basis.by_coin,
                            &mobile.$cohort.mobile.cost_basis.by_dollar,
                        ),
                    ],
                )?
            };
        }
        let unrounded = &cointime.prices.unrounded;
        let from_cointime = |name: &str, price: &PriceWithRatio| {
            imports.mean(name, price, &price.relative.fixed.height)
        };
        Ok(Self {
            cohorts: AgeAggregate {
                all: AllComponents {
                    cohort: by_supply!(All, all),
                    vaulted_price: from_cointime("vaulted_price", &cointime.prices.vaulted)?,
                    true_market_mean: from_cointime(
                        "true_market_mean",
                        &cointime.prices.true_market_mean,
                    )?,
                    cointime_price: from_cointime("cointime_price", &cointime.prices.cointime)?,
                    active_price: from_cointime("active_price", &cointime.prices.active)?,
                    cvdd: imports.lazy("cvdd", &cointime.prices.cvdd, &unrounded.cvdd)?,
                    balanced_price: imports.lazy(
                        "balanced_price",
                        &cointime.prices.balanced,
                        &unrounded.balanced,
                    )?,
                    delta_price: imports.lazy(
                        "delta_price",
                        &cointime.prices.delta,
                        &unrounded.delta,
                    )?,
                },
                sth: by_supply!(Sth, sth),
                lth: by_supply!(Lth, lth),
                under_4m: by_supply!(Under4M, under_4m),
                under_6m: by_supply!(Under6M, under_6m),
                over_4m: by_supply!(Over4M, over_4m),
                over_6m: by_supply!(Over6M, over_6m),
            },
        })
    }

    /// Every component, each from where it resumes.
    pub(crate) fn compute(&mut self, starting_lengths: &Lengths, exit: &Exit) -> Result<()> {
        let components: Vec<_> = self.iter_mut().collect();
        components
            .into_par_iter()
            .try_for_each(|component| component.compute(starting_lengths, exit))
    }

    fn iter_mut(&mut self) -> impl Iterator<Item = &mut Component> {
        let AgeAggregate {
            all:
                AllComponents {
                    cohort: all,
                    vaulted_price,
                    true_market_mean,
                    cointime_price,
                    active_price,
                    cvdd,
                    balanced_price,
                    delta_price,
                },
            sth,
            lth,
            under_4m,
            under_6m,
            over_4m,
            over_6m,
        } = &mut self.cohorts;
        [all, sth, lth, under_4m, under_6m, over_4m, over_6m]
            .into_iter()
            .flat_map(|cohort| [&mut cohort.raw, &mut cohort.awake, &mut cohort.mobile])
            .flat_map(|supply| {
                [
                    &mut supply.realized_price,
                    &mut supply.capitalized_price,
                    &mut supply.median_realized_price.component,
                    &mut supply.median_capitalized_price.component,
                ]
            })
            .chain([
                vaulted_price,
                true_market_mean,
                cointime_price,
                active_price,
                &mut cvdd.component,
                &mut balanced_price.component,
                &mut delta_price.component,
            ])
    }

    /// The active price, whose 5% band the power law fits.
    pub(crate) fn active_price(&self) -> &Component {
        &self.cohorts.all.active_price
    }

    pub(crate) fn local(&self) -> [&Component; 6] {
        let sth = &self.cohorts.sth.raw;
        let under_6m = &self.cohorts.under_6m.raw;
        [
            &sth.realized_price,
            &sth.capitalized_price,
            &under_6m.realized_price,
            &under_6m.capitalized_price,
            &sth.median_realized_price.component,
            &sth.median_capitalized_price.component,
        ]
    }

    pub(crate) fn cycle(&self) -> [&Component; 10] {
        let AllComponents {
            cohort,
            vaulted_price,
            true_market_mean,
            ..
        } = &self.cohorts.all;
        [
            &cohort.raw.realized_price,
            &cohort.raw.capitalized_price,
            &cohort.raw.median_realized_price.component,
            &cohort.raw.median_capitalized_price.component,
            &cohort.mobile.median_realized_price.component,
            &cohort.mobile.median_capitalized_price.component,
            vaulted_price,
            true_market_mean,
            &cohort.awake.realized_price,
            &cohort.mobile.realized_price,
        ]
    }
}
