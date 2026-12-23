use bitview_primitives::Hashrate;
use bitview_traversable::{State, Traversable};
use bitview_vecs::PerBlock;
use vecdb::{Rw, StorageMode};

#[derive(Traversable)]
pub struct HashRateSmaVecs<M: StorageMode = Rw> {
    /// Uses a trailing 7-day duration.
    #[traversable(window = Days(7))]
    pub _1w: PerBlock<Hashrate, State, M>,
    /// Uses a trailing 30-day duration. With the 60-day average, it forms the Hash Ribbons: this
    /// one falling below the 60-day one is read as miner capitulation.
    #[traversable(window = Days(30))]
    pub _1m: PerBlock<Hashrate, State, M>,
    /// Uses a trailing 60-day duration. With the 30-day average, it forms the Hash Ribbons: the
    /// 30-day one falling below this one is read as miner capitulation.
    #[traversable(window = Days(60))]
    pub _2m: PerBlock<Hashrate, State, M>,
    /// Uses a trailing 365-day duration.
    #[traversable(window = Days(365))]
    pub _1y: PerBlock<Hashrate, State, M>,
}
