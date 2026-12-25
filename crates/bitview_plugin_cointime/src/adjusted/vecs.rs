use bitview_primitives::choices;
use bitview_primitives::{PartsPerMillionSigned32, Ratio};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{PerBlock, PercentPerBlock};
use vecdb::{Rw, StorageMode};

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Cointime-adjusted supply inflation rate: the scheduled annual issuance
    /// over the circulating supply, multiplied by `liveliness / (1 - liveliness)`,
    /// the ratio of active to vaulted supply. Null without supply (block 0).
    #[traversable(lead = "Growth, against coins in use: the inflation rate, scaled by how much of the coins' holding time has been spent against what is still stored.")]
    pub inflation_rate: PercentPerBlock<PartsPerMillionSigned32, State, M>,
    /// Cointime-adjusted transaction velocity: velocity divided by liveliness,
    /// the turnover of the active supply rather than of all supply. Null until
    /// the first coins are spent (liveliness zero).
    #[traversable(lead = "Velocity of coins in use: how many times over the bitcoin in use was spent in a year, by the cointime model.")]
    pub velocity: Velocity<M>,
}

#[derive(Traversable)]
#[traversable(choice = choices::UNIT)]
pub struct Velocity<M: StorageMode = Rw> {
    /// Trailing 365-day transfer volume in BTC over the active supply.
    #[traversable(lead = "The bitcoin spent over the past year, as a multiple of the supply in use. Change paid back to the spender counts too.")]
    #[traversable(choice = "bitcoin")]
    pub btc: PerBlock<Ratio, State, M>,
    /// Trailing 365-day transfer volume in USD over the active capitalization.
    #[traversable(priced)]
    #[traversable(lead = "The past year's spending, at the price when each coin was spent, as a multiple of what the supply in use is worth that day. Change paid back to the spender counts too.")]
    #[traversable(choice = "dollars")]
    pub usd: PerBlock<Ratio, State, M>,
}
