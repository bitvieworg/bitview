use bitview_primitives::{PartsPerMillionSigned32, Ratio};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{PerBlock, PercentPerBlock};
use vecdb::{Rw, StorageMode};

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Cointime-adjusted supply inflation rate: the scheduled annual issuance
    /// over the circulating supply, multiplied by `liveliness / (1 - liveliness)`,
    /// the ratio of active to vaulted supply. Null without supply (block 0).
    #[traversable(lead = "Cointime-adjusted inflation: the inflation rate, scaled by liveliness against vaultedness.")]
    pub inflation_rate: PercentPerBlock<PartsPerMillionSigned32, State, M>,
    /// Cointime-adjusted transaction velocity: velocity divided by liveliness,
    /// the turnover of the active supply rather than of all supply. Null until
    /// the first coins are spent (liveliness zero).
    pub velocity: Velocity<M>,
}

#[derive(Traversable)]
pub struct Velocity<M: StorageMode = Rw> {
    /// Trailing 365-day transfer volume in BTC over the active supply.
    #[traversable(lead = "Cointime-adjusted velocity: the bitcoin spent over the past year, as a multiple of the supply in use. Change paid back to the spender counts too.")]
    pub btc: PerBlock<Ratio, State, M>,
    /// Trailing 365-day transfer volume in USD over the active capitalization.
    #[traversable(priced)]
    #[traversable(lead = "Cointime-adjusted velocity, in dollars: the past year's spending, at the price when each coin was spent, as a multiple of what the supply in use is worth that day. Change paid back to the spender counts too.")]
    pub usd: PerBlock<Ratio, State, M>,
}
