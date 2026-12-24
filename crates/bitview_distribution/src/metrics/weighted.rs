use bitview_cohort::AgeAggregateId;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{BoundedRatio, PartsPerMillion32};
use bitview_traversable::Traversable;
use bitview_urpd::CostBasisVecs;
use bitview_vecs::{
    LazyIndexedVec, LazySpotValuePerBlock, LazyWindowStartVec,
    ops::{Quotient, SideShare},
    shapes::Windows,
};
use bitview_error::Result;
use bitview_primitives::{Cents, Height, Sats, Version};
use vecdb::{
    BinaryTransform, Database, ReadableBoxedVec, ReadableCloneableVec, Rw, StorageMode,
};

use super::holding::{Capital, Share, StoredSide, Supply, Unrealized};
use crate::{GroupTotals, WeightedCohortSources};

/// A holder group's weighted coins (awake, mobile) in the group's own layout: each age range's
/// stock amounts (supply, capital, unrealized profit and loss) weighted by its model weight,
/// summed and rounded once. Flows from spent coins carry no weight and have no place here.
#[derive(Traversable)]
pub struct WeightedCohort<M: StorageMode = Rw> {
    #[traversable(group = Supply)]
    pub supply: SharedSupply,
    #[traversable(group = Capital)]
    pub capital: SharedCapital,
    #[traversable(group = Unrealized)]
    pub unrealized: Unrealized,
    #[traversable(group = CostBasis)]
    pub cost_basis: CostBasisVecs<M>,
    /// The supply in loss's share, of its rounded satoshis, for models calibrating on it.
    #[traversable(skip)]
    pub supply_in_loss_share: ReadableBoxedVec<Height, BoundedRatio>,
    /// The capital in loss's share of both sides' capital (its served share's definition), for
    /// models calibrating on it.
    #[traversable(skip)]
    pub capital_in_loss_share: ReadableBoxedVec<Height, BoundedRatio>,
}

/// The weighted coins' supply, beside their share of their group's. Named as holders' supply beside its share of
/// all: one shape, so one type in the clients.
#[derive(Clone, Traversable)]
pub struct SharedSupply {
    #[traversable(flatten)]
    pub supply: Supply,
    /// Share of the holder group's unspent supply that the weighted coins are; undefined (null)
    /// without supply.
    #[traversable(lead = "Supply share: of the bitcoin a group holds, the part judged to take part in the economy at the time.")]
    pub share: Share,
}

/// The weighted coins' capital, beside their share of their group's (named as holders', as the supply).
#[derive(Clone, Traversable)]
pub struct SharedCapital {
    #[traversable(flatten)]
    pub capital: Capital,
    /// Share of the holder group's capital that the weighted coins' is; undefined (null)
    /// without capital.
    #[traversable(priced)]
    #[traversable(lead = "Capital share: of the money paid for the bitcoin a group holds, the part in coins judged to take part in the economy at the time.")]
    pub share: Share,
}

impl WeightedCohort {
    /// `model` names the weighted side (`awake`: `sth_awake_supply`); `group` is the holder
    /// group's own supply and realized cap, its shares' wholes.
    #[allow(clippy::too_many_arguments)]
    pub fn import(
        db: &Database,
        id: AgeAggregateId,
        model: &str,
        version: Version,
        sources: &WeightedCohortSources,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        spot: &ReadableBoxedVec<Height, Cents>,
        group: &GroupTotals,
    ) -> Result<Self> {
        let name = |metric: &str| id.metric_name(&format!("{model}_{metric}"));
        let supply_sats = id.select(&sources.weighted_supply);
        let loss_sats = id.select(&sources.weighted_supply_in_loss);
        let realized_cap = id.select(&sources.weighted_realized_cap);
        let capital_in_profit = id.select(&sources.weighted_capital_in_profit);
        let capital_in_loss = id.select(&sources.weighted_capital_in_loss);
        let profit = id.select(&sources.weighted_unrealized_profit);
        let loss = id.select(&sources.weighted_unrealized_loss);

        let total = LazySpotValuePerBlock::from_sats_source(
            &name("supply"),
            version,
            supply_sats,
            mappings,
            spot,
        );
        let supply_in_loss_share = LazyIndexedVec::new(
            &name("supply_in_loss_share_bounded"),
            version,
            loss_sats,
            supply_sats,
            |_, in_loss: Sats, supply: Sats| Quotient::<BoundedRatio>::apply(in_loss, supply),
        )
        .read_only_boxed_clone();
        // Each part's share of the supply, as a holder group's.
        let supply = SharedSupply {
            supply: Supply::new(
                name,
                version,
                total,
                supply_sats,
                loss_sats,
                StoredSide::Loss,
                mappings,
                window_starts,
                spot,
            ),
            share: Share::from_ratio::<Sats, Sats, Quotient<PartsPerMillion32>>(
                &name("supply_share"),
                version,
                supply_sats,
                &group.supply,
                mappings,
            ),
        };

        let capital_in_loss_share = LazyIndexedVec::new(
            &name("capital_in_loss_share_bounded"),
            version,
            capital_in_loss,
            capital_in_profit,
            |_, in_loss: Cents, in_profit: Cents| {
                SideShare::<BoundedRatio>::apply(in_loss, in_profit)
            },
        )
        .read_only_boxed_clone();
        let capital = SharedCapital {
            capital: Capital::new(
                name,
                version,
                realized_cap,
                capital_in_profit,
                capital_in_loss,
                mappings,
                window_starts,
            ),
            share: Share::from_ratio::<Cents, Cents, Quotient<PartsPerMillion32>>(
                &name("capital_share"),
                version,
                realized_cap,
                &group.realized_cap,
                mappings,
            ),
        };

        let unrealized = Unrealized::new(name, version, profit, loss, supply_sats, spot, mappings);

        let cost_basis = CostBasisVecs::import(
            db,
            &id.metric_name(model),
            version,
            mappings,
            id.select(&sources.weighted_realized_price),
            id.select(&sources.weighted_capitalized_price),
            id.select(&sources.weighted_capitalized_ratio),
            &supply.supply.total.usd.height,
            realized_cap,
        )?;

        Ok(Self {
            supply,
            capital,
            unrealized,
            cost_basis,
            supply_in_loss_share,
            capital_in_loss_share,
        })
    }
}
