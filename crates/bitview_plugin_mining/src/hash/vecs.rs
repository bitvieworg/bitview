use bitview_primitives::{HashPrice, HashValue};
use bitview_traversable::Traversable;
use vecdb::{Rw, StorageMode};

mod hash_price_value;
mod hash_rate_sma;
mod network_rate;
mod rate;

pub use hash_price_value::HashPriceValueVecs;
pub use hash_rate_sma::HashRateSmaVecs;
pub use network_rate::NetworkRate;
pub use rate::RateVecs;

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Network hash-rate estimates derived from block production. The base
    /// estimate divides the proof of work of the trailing 24 hours' blocks
    /// (`block_work`) by the 86,400 seconds of a day, so a window spanning a
    /// difficulty adjustment weighs each block by its own difficulty.
    #[traversable(lead = "Hash rate: the computing power securing Bitcoin, estimated from how fast blocks are found.")]
    #[traversable(sheet = Mining, group = First)]
    pub hashrate: RateVecs<M>,
    /// Hash price: estimated miner revenue over the trailing 24-hour window, with each
    /// coinbase output valued in USD at its block's spot price, divided by the
    /// represented block's estimated network hash rate. It estimates daily USD
    /// revenue per PH/s of mining hash rate, before costs. Null until the window
    /// is fully priced (it starts at or after the first exchange price, block 74,641).
    /// Whether mining is profitable depends on it, on what a miner pays for power and on how
    /// much power the machines use.
    #[traversable(priced)]
    #[traversable(lead = "Hash price: what a unit of hash rate earns miners in a day, in dollars.")]
    pub hash_price: HashPriceValueVecs<HashPrice, M>,
    /// Coinbase output value in satoshis over the trailing 24-hour window,
    /// divided by the represented block's estimated network hash rate. It
    /// estimates daily revenue in satoshis per PH/s of mining hash rate, before
    /// costs.
    #[traversable(lead = "Hash value: what a unit of hash rate earns miners in a day, in sats.")]
    pub hash_value: HashPriceValueVecs<HashValue, M>,
}
