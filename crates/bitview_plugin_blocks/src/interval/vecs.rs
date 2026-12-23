use derive_more::{Deref, DerefMut};

use bitview_plugin::Retired;
use bitview_primitives::{Index, Seconds};
use bitview_traversable::Traversable;
use vecdb::{Rw, StorageMode};

use bitview_vecs::PerBlockCumulativeAverage;

pub fn retired() -> Vec<Retired> {
    vec![Retired {
        name: "block_interval".to_owned(),
        what: "is by block only: over a longer period, the times between blocks add up to the period itself",
        instead: vec![
            ("the average time between blocks", "block_interval_avg_24h".to_owned(), Index::Day1),
            ("each block's own", "block_interval".to_owned(), Index::Height),
        ],
    }]
}

#[derive(Deref, DerefMut, Traversable)]
pub struct Vecs<M: StorageMode = Rw>(
    /// Nonnegative difference in seconds between this block's header timestamp
    /// and the previous block's. Genesis is zero, and a timestamp earlier than
    /// its predecessor is clamped to zero.
    #[traversable(lead = "Block interval: the time between one block and the next, in seconds.")]
    pub PerBlockCumulativeAverage<Seconds, M>,
);
