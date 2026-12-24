//! A holder group's layout, shared by the groups (holders) and their weighted coins (awake,
//! mobile): one tree, one set of names and descriptions, every series read from the stored
//! amounts.

use bitview_primitives::choices;
use bitview_primitives::leads;
use bitview_compute::NumericValue;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{PartsPerMillion32, PartsPerMillionSigned32, PartsPerMillionSigned64};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{
    LazyFiatPerBlock, LazyIndexedVec, LazyPercentPerBlock, LazyRatioPerBlock,
    LazyRollingDeltasAmountFromHeight, LazyRollingDeltasFiatFromHeight, LazySpotValuePerBlock,
    LazyWindowStartVec,
    ops::{Quotient, RemainderShare, SideShare},
    shapes::Windows,
};
use bitview_primitives::{Cents, CentsSigned, Height, Sats, SatsSigned, Version};
use vecdb::{BinaryTransform, ReadableCloneableVec};

use super::derived::{gross_pnl, net_pnl, remainder};

/// A share, in parts per million of its whole.
pub type Share = LazyPercentPerBlock<PartsPerMillion32, State>;

/// A part of a cohort quantity and its share of the cohort's whole.
#[derive(Clone, Traversable)]
#[traversable(choice = choices::SHOWN, opens = value)]
pub struct Part<T> {
    #[traversable(flatten)]
    #[traversable(choice = "amount")]
    pub value: T,
    /// Share of the cohort's total (for capital, of the in-profit and in-loss sides together,
    /// which keeps each within 100%); undefined (null) when that total is zero.
    #[traversable(lead = "Share in profit or in loss: the part of a group's bitcoin, or of what was paid for it, that is in profit or in loss, in percent.")]
    #[traversable(choice = "share")]
    pub share: Share,
}

impl<T> Part<T> {
    /// `value`, `name` its series name, and its share: what `F` makes of `a` and `b` (the part
    /// over its whole, the part's remainder over the whole, or one side over both).
    fn new<A: NumericValue, B: NumericValue, F>(
        name: &str,
        version: Version,
        value: T,
        a: &impl ReadableCloneableVec<Height, A>,
        b: &impl ReadableCloneableVec<Height, B>,
        mappings: &MappingsVecs,
    ) -> Self
    where
        F: BinaryTransform<A, B, PartsPerMillion32> + Send + Sync + 'static,
    {
        let share = Share::from_ratio::<A, B, F>(&format!("{name}_share"), version, a, b, mappings);
        Self { value, share }
    }
}

#[derive(Clone, Traversable)]
pub struct Supply {
    /// Total unspent supply.
    #[traversable(lead = leads::SUPPLY)]
    pub total: LazySpotValuePerBlock,
    // `client` here and on the loss side: their types keep the names they were first published
    // under, not one from the shapes around them.
    /// Supply in profit: creation price at or below the spot price. This is about coins,
    /// not addresses: Bitview doesn't count the addresses in profit.
    #[traversable(priced)]
    #[traversable(
        client = "SupplyInProfit",
        lead = leads::SUPPLY_IN_PROFIT
    )]
    in_profit: Part<LazySpotValuePerBlock>,
    /// Supply in loss: creation price above the spot price. Coins in loss are often called underwater. This is about coins, not addresses:
    /// Bitview doesn't count the addresses in loss.
    #[traversable(priced)]
    #[traversable(
        client = "AllSupplyInLoss",
        lead = leads::SUPPLY_IN_LOSS
    )]
    pub in_loss: Part<LazySpotValuePerBlock>,
    /// Change in the cohort's supply over a trailing window.
    #[traversable(
        lead = leads::SUPPLY_CHANGE,
        also("supply_delta_1m", "Other sites call the change in a group's bitcoin over 30 days its net position change.")
    )]
    delta: LazyRollingDeltasAmountFromHeight<Sats, SatsSigned, PartsPerMillionSigned64>,
}

/// The side of the supply's split into profit and loss that is stored; the other is read as what
/// it leaves.
#[derive(Clone, Copy)]
pub enum StoredSide {
    Profit,
    Loss,
}

impl Supply {
    /// `total` and its change, and its split: the `stored` side read from `side`, the other as
    /// what `side` leaves of `supply`. `name` gives each id from its metric.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: impl Fn(&str) -> String,
        version: Version,
        total: LazySpotValuePerBlock,
        supply: &impl ReadableCloneableVec<Height, Sats>,
        side: &impl ReadableCloneableVec<Height, Sats>,
        stored: StoredSide,
        mappings: &MappingsVecs,
        windows: &Windows<&LazyWindowStartVec>,
        spot: &impl ReadableCloneableVec<Height, Cents>,
    ) -> Self {
        let (side_metric, rest_metric) = match stored {
            StoredSide::Profit => ("supply_in_profit", "supply_in_loss"),
            StoredSide::Loss => ("supply_in_loss", "supply_in_profit"),
        };
        let (side_name, rest_name) = (name(side_metric), name(rest_metric));
        let side_part = Part::new::<Sats, Sats, Quotient<PartsPerMillion32>>(
            &side_name,
            version,
            LazySpotValuePerBlock::from_sats_source(&side_name, version, side, mappings, spot),
            side,
            supply,
            mappings,
        );
        let rest_part = Part::new::<Sats, Sats, RemainderShare<PartsPerMillion32>>(
            &rest_name,
            version,
            LazySpotValuePerBlock::from_combined(
                &rest_name,
                version,
                supply,
                side,
                remainder,
                mappings,
                spot,
            ),
            supply,
            side,
            mappings,
        );
        let (in_profit, in_loss) = match stored {
            StoredSide::Profit => (side_part, rest_part),
            StoredSide::Loss => (rest_part, side_part),
        };
        Self {
            total,
            in_profit,
            in_loss,
            delta: LazyRollingDeltasAmountFromHeight::new(
                &name("supply_delta"),
                version,
                supply,
                windows,
                mappings,
            ),
        }
    }
}

/// The mirror of the supply: its outputs valued at their creation price.
#[derive(Clone, Traversable)]
pub struct Capital {
    /// Total capital: the cohort's unspent outputs valued at Bitcoin's spot price when each was
    /// created.
    #[traversable(
        twin,
        lead = leads::CAPITAL
    )]
    pub total: LazyFiatPerBlock<Cents, State>,
    /// Realized cap: the sum of each unspent output's BTC value times the spot price when it was
    /// created.
    #[traversable(
        lead = leads::REALIZED_CAP
    )]
    realized_cap: LazyFiatPerBlock<Cents, State>,
    /// Capital in profit: creation-date USD value of the outputs whose creation price is at or
    /// below the current spot price.
    #[traversable(priced)]
    #[traversable(lead = leads::CAPITAL_IN_PROFIT)]
    in_profit: Part<LazyFiatPerBlock<Cents, State>>,
    /// Capital in loss: creation-date USD value of the outputs whose creation price is above the
    /// current spot price.
    #[traversable(priced)]
    #[traversable(lead = leads::CAPITAL_IN_LOSS)]
    pub in_loss: Part<LazyFiatPerBlock<Cents, State>>,
    /// Change in the cohort's capital over a trailing window. Realized cap is the capital of
    /// all coins; some sites call its change net capital flow.
    #[traversable(priced)]
    #[traversable(lead = leads::CAPITAL_CHANGE)]
    delta: LazyRollingDeltasFiatFromHeight<Cents, CentsSigned, PartsPerMillionSigned64>,
}

impl Capital {
    /// `cap` as the total and the realized cap, its change, and its sides, each with its share of
    /// both. `name` gives each id from its metric.
    #[allow(clippy::too_many_arguments)]
    pub fn new<V: ReadableCloneableVec<Height, Cents>>(
        name: impl Fn(&str) -> String,
        version: Version,
        cap: &V,
        in_profit: &V,
        in_loss: &V,
        mappings: &MappingsVecs,
        windows: &Windows<&LazyWindowStartVec>,
    ) -> Self {
        let fiat = |series: &str, source: &V| {
            LazyFiatPerBlock::from_cents_source(series, version, source, mappings)
        };
        let side = |metric: &str, part: &V, other: &V| {
            let series = name(metric);
            Part::new::<Cents, Cents, SideShare<PartsPerMillion32>>(
                &series,
                version,
                fiat(&series, part),
                part,
                other,
                mappings,
            )
        };
        Self {
            total: fiat(&name("capital"), cap),
            realized_cap: fiat(&name("realized_cap"), cap),
            in_profit: side("capital_in_profit", in_profit, in_loss),
            in_loss: side("capital_in_loss", in_loss, in_profit),
            delta: LazyRollingDeltasFiatFromHeight::new(
                &name("capital_delta"),
                version,
                cap,
                windows,
                mappings,
            ),
        }
    }
}

#[derive(Clone, Traversable)]
pub struct Unrealized {
    /// Unrealized profit of the cohort's unspent outputs: market value at the
    /// represented block minus creation-date value, summed where spot is above
    /// creation price.
    #[traversable(
        lead = leads::UNREALIZED_PROFIT
    )]
    pub profit: LazyFiatPerBlock<Cents, State>,
    /// Unrealized loss of the cohort's unspent outputs: creation-date value
    /// minus market value at the represented block, summed where spot is below
    /// creation price.
    #[traversable(
        lead = leads::UNREALIZED_LOSS
    )]
    pub loss: LazyFiatPerBlock<Cents, State>,
    /// Net unrealized profit and loss of the cohort: unrealized profit minus
    /// unrealized loss.
    #[traversable(lead = leads::NET_UNREALIZED_PNL)]
    pub net_pnl: LazyFiatPerBlock<CentsSigned, State>,
    /// Gross unrealized profit and loss: unrealized profit plus unrealized loss.
    #[traversable(lead = "Gross unrealized profit and loss: the gains plus the losses on all the bitcoin held, on paper. It is high when the price is far from what holders paid, above or below.")]
    pub gross_pnl: LazyFiatPerBlock<Cents, State>,
    /// Net unrealized profit/loss (NUPL): net unrealized profit and loss divided by the
    /// cohort's market cap: at most 1, with no lower bound (1 - 1/MVRV in exact arithmetic,
    /// though the two round and are undefined apart); undefined (null) when that market cap is
    /// zero.
    #[traversable(priced)]
    #[traversable(
        lead = "NUPL: holders' gains minus losses on paper (net unrealized profit and loss), as a share of what their bitcoin is worth. At 0.5, half of its worth is gain; below 0, holders are behind overall."
    )]
    pub nupl: LazyRatioPerBlock<PartsPerMillionSigned32, State>,
}

impl Unrealized {
    /// Views over stored `profit` and `loss`; net and gross are their difference and sum, and
    /// NUPL the net over `supply` valued at `spot`, all read, not stored. `name` gives each id
    /// from its metric.
    pub fn new(
        name: impl Fn(&str) -> String,
        version: Version,
        profit: &impl ReadableCloneableVec<Height, Cents>,
        loss: &impl ReadableCloneableVec<Height, Cents>,
        supply: &impl ReadableCloneableVec<Height, Sats>,
        spot: &impl ReadableCloneableVec<Height, Cents>,
        mappings: &MappingsVecs,
    ) -> Self {
        let fiat = |metric: &str, source: &dyn ReadableCloneableVec<Height, Cents>| {
            LazyFiatPerBlock::from_cents_source(&name(metric), version, source, mappings)
        };
        let net = LazyIndexedVec::new(
            &name("net_unrealized_pnl_cents_source"),
            version,
            profit,
            loss,
            net_pnl,
        );
        let gross = LazyIndexedVec::new(
            &name("gross_unrealized_pnl_cents_source"),
            version,
            profit,
            loss,
            gross_pnl,
        );
        let market_cap = LazyIndexedVec::new(
            &name("market_cap_cents_source"),
            version,
            supply,
            spot,
            |_, sats: Sats, spot: Cents| sats.value_at(spot),
        );
        let nupl = LazyIndexedVec::new(
            &name("nupl_ppm_source"),
            version,
            &net,
            &market_cap,
            |_, net, market_cap: Cents| Quotient::<PartsPerMillionSigned32>::apply(net, market_cap),
        );
        Self {
            profit: fiat("unrealized_profit", profit),
            loss: fiat("unrealized_loss", loss),
            net_pnl: LazyFiatPerBlock::from_cents_source(
                &name("net_unrealized_pnl"),
                version,
                &net,
                mappings,
            ),
            gross_pnl: LazyFiatPerBlock::from_cents_source(
                &name("gross_unrealized_pnl"),
                version,
                &gross,
                mappings,
            ),
            nupl: LazyRatioPerBlock::from_height_source(&name("nupl"), version, &nupl, mappings),
        }
    }
}
