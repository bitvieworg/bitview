use bitview_traversable::{State, Traversable};
use bitview_primitives::Cents;
use vecdb::{Rw, StorageMode};

use bitview_vecs::{PerBlock, Price};

#[derive(Traversable)]
pub struct PriceMinMaxVecs<M: StorageMode = Rw> {
    /// Uses a trailing 7-day monotonic-time window.
    #[traversable(window = Days(7))]
    pub _1w: Price<PerBlock<Cents, State, M>>,
    /// Uses a trailing 30-day monotonic-time window.
    #[traversable(window = Days(30))]
    pub _1m: Price<PerBlock<Cents, State, M>>,
    /// Uses a trailing 365-day monotonic-time window.
    #[traversable(window = Days(365))]
    pub _1y: Price<PerBlock<Cents, State, M>>,
}
