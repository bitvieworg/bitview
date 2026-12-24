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
            ("the longest wait between blocks", "block_interval_max".to_owned(), Index::Day1),
            ("each block's own", "block_interval".to_owned(), Index::Height),
        ],
    }]
}

#[derive(Deref, DerefMut, Traversable)]
pub struct Vecs<M: StorageMode = Rw>(
    /// Seconds from the latest header timestamp before this block to the block's own. Zero when
    /// the block's time is not later than the latest before it: miners' clocks differ, and the
    /// time is then counted from that latest one. So the intervals of a period add up to the time
    /// that passed. Genesis is zero.
    ///
    /// The highest of a day, a year or another period is its longest wait for a block. A wait counts
    /// whole in the period of the block that ends it, so it can be longer than the period, and a
    /// period without a block has none. Miners set the block times, up to about two hours off, so
    /// this is the longest wait by the blocks' own clocks; before 2011 they are too rough for it.
    #[traversable(lead = "Time between blocks: the time between one block and the next, in seconds.")]
    pub PerBlockCumulativeAverage<Seconds, M>,
);
