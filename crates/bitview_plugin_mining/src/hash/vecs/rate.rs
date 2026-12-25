use bitview_primitives::{Hashrate, PartsPerMillionSigned32};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{PerBlock, PercentPerBlock};
use vecdb::{Rw, StorageMode};

use super::{HashRateSmaVecs, NetworkRate};

#[derive(Traversable)]
pub struct RateVecs<M: StorageMode = Rw> {
    /// Network hash-rate estimate for the represented block, in hashes per
    /// second.
    #[traversable(window = Days(1))]
    pub value: NetworkRate<M>,
    /// Average hash rate over a trailing duration: the proof of work of its
    /// blocks (`block_work`) divided by its length in seconds, so a day counts
    /// the same however many blocks it had. Null while the chain is younger
    /// than the duration.
    pub sma: HashRateSmaVecs<M>,
    /// Running all-time high of the 7-day average (hashrate_sma_1w), in hashes
    /// per second. The 24-hour estimate counts the blocks found in a day, which
    /// stray from the network's rate by 8% on a typical day (one standard
    /// deviation) and by 13% or more one day in ten, so its peaks mark luck.
    #[traversable(lead = "Hash rate record: the highest so far, the most computing power miners have had, on the 7-day average.")]
    pub ath: PerBlock<Hashrate, State, M>,
    /// The 7-day average (hashrate_sma_1w) divided by its running all-time high
    /// (hashrate_ath), minus one. Zero marks an all-time high; negative values
    /// measure the drawdown below it.
    #[traversable(lead = "Hash rate drawdown: how far miners' computing power, on the 7-day average, is below the record, in percent.")]
    pub drawdown: PercentPerBlock<PartsPerMillionSigned32, State, M>,
}
