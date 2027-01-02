//! The payments waiting in the next seven blocks and who signed them, told in small steps: `/api/mempool/queue`. And
//! those behind, in piles of what looks alike, in steps of the same kind.
//!
//! A thread of its own takes the published pool every 5 seconds and makes one step of what changed, for all readers
//! together. They take it without a lock.

use std::{
    collections::VecDeque,
    fmt::Display,
    sync::{Arc, OnceLock, mpsc::sync_channel},
    thread,
    time::{Duration, Instant},
};

use bitview_api::{MempoolQueuePayment, MempoolQueueStep, NumberOrTxid};
use bitview_primitives::{AddressBytes, BlockHash, Height, OutputType, Txid, TypeIndex, VSize};

use crate::{ReadOnlyMempool, state::Pool};

mod asking;
mod behind;
mod front;
mod payment;
mod signed;
mod table;
mod told;
mod tx_kind;

use behind::Behind;
use front::Front;
use table::Table;

const EVERY: Duration = Duration::from_secs(5);
/// How soon it looks again where there was nothing to tell yet.
const AGAIN: Duration = Duration::from_millis(100);
/// Begins each version of the piles behind the seventh block, and alone asks for them from nothing.
const BEHIND: &str = "behind";

/// What the chain knows, read beside its writer. Each answer is of the chain at one tip, or none while it stands at another
/// or is being written.
pub trait Chain {
    fn tip(&self) -> Option<(Height, BlockHash)>;
    fn address(&self, tip: &BlockHash, address: &AddressBytes) -> Result<Option<Said>, impl Display>;
    /// Names each address, by its kind and number, of which it says something else at `tip` than at `since`, and maybe more
    /// than once. Not those without a number at `since`. False if it can't tell, as `since` was replaced.
    fn changed(
        &self,
        since: &BlockHash,
        tip: &BlockHash,
        each: impl FnMut(OutputType, TypeIndex),
    ) -> Result<Option<bool>, impl Display>;
}

/// What the chain says of an address.
#[derive(Clone, Copy)]
pub struct Said {
    /// Its number among those of its kind; none before it's in a block.
    pub number: Option<TypeIndex>,
    /// [`bitview_api::MempoolQueueBlock::age`].
    pub age: u8,
    /// How many it holds.
    pub coins: u32,
}

impl Said {
    const UNKNOWN: Self = Self { number: None, age: 7, coins: 0 };
}

/// The IDs of a table's payments by their number; of a pile, that of the one that came first of those in it.
type Txids = Arc<[Txid]>;

/// The queue after its last step, for any number of readers.
pub struct Queue {
    version: Arc<str>,
    height: Height,
    /// The last steps, each with the version it follows.
    steps: VecDeque<(Arc<str>, Arc<[u8]>)>,
    table: Table,
    rest: (u32, VSize),
    /// Made for the first who asks.
    whole: OnceLock<Arc<[u8]>>,
    /// The IDs of the last tables, by version.
    asked: VecDeque<(Arc<str>, Txids)>,
    /// Those of the table just before each of the last blocks.
    taken: VecDeque<(Arc<str>, Txids)>,
}

/// What a reader lacks who holds some version of the queue.
pub struct QueueSince {
    queue: Arc<Queue>,
    /// The first of the steps they lack, or none for the whole.
    start: Option<usize>,
}

impl QueueSince {
    pub fn new(queue: Arc<Queue>, since: &str) -> Self {
        let start = if *since == *queue.version {
            Some(queue.steps.len())
        } else {
            queue.steps.iter().position(|(from, _)| *since == **from)
        };
        Self { queue, start }
    }

    /// What names the answer: how many steps it holds, or `whole`, and the version it leads to.
    pub fn tag(&self) -> String {
        let steps = self.start.map_or_else(|| "whole".into(), |start| (self.queue.steps.len() - start).to_string());
        format!("mempool-queue-{steps}-{}", self.queue.version)
    }

    /// The block the queue stands behind.
    pub fn height(&self) -> Height {
        self.queue.height
    }

    pub fn json(&self) -> Arc<[u8]> {
        match self.start {
            Some(start) => list(self.queue.steps.range(start..).map(|(_, step)| &**step)),
            None => self.queue.whole(),
        }
    }
}

impl Queue {
    fn whole(&self) -> Arc<[u8]> {
        let whole = self.whole.get_or_init(|| {
            let step = Table { piles: self.table.piles, ..Table::default() }.step(&self.table, Vec::new(), |_| 0);
            let step = json(&MempoolQueueStep { to: self.version.to_string(), rest: self.rest, ..step });
            list([&*step].into_iter())
        });
        whole.clone()
    }

    /// The payment of `version` with that number or ID; none if it isn't there, or `version` is neither one of the
    /// last three nor the one just before one of the last two blocks.
    pub fn payment(&self, version: &str, payment: NumberOrTxid) -> Option<MempoolQueuePayment> {
        let (_, txids) = self.asked.iter().chain(&self.taken).find(|(known, _)| **known == *version)?;
        let number = match payment {
            NumberOrTxid::Number(number) => number,
            NumberOrTxid::Txid(txid) => txids.iter().position(|known| *known == txid)? as u32,
        };
        Some(MempoolQueuePayment { number, txid: *txids.get(number as usize)? })
    }
}

fn list<'a>(steps: impl Iterator<Item = &'a [u8]>) -> Arc<[u8]> {
    let steps: Vec<_> = steps.collect();
    [b"[", &*steps.join(&b","[..]), b"]"].concat().into()
}

fn json(step: &MempoolQueueStep) -> Arc<[u8]> {
    serde_json::to_vec(step).expect("a step serializes").into()
}

impl ReadOnlyMempool {
    /// Keeps the queue for as long as the process lives.
    pub fn keep_queue(&self, chain: &(impl Chain + Sync)) -> ! {
        // On a thread of its own: with hundreds of thousands waiting a step takes seconds, and the queue never waits for it.
        // While it's busy it takes no other step.
        let (to_behind, steps) = sync_channel::<(Arc<Pool>, Arc<Queue>)>(0);
        thread::scope(|scope| {
            scope.spawn(move || {
                let mut behind = Behind::default();
                for (pool, front) in steps {
                    if let Some(queue) = behind.step(pool, &front, chain) {
                        self.queue_behind.store(Some(queue));
                    }
                }
            });
            let mut front = Front::new();
            loop {
                let started = Instant::now();
                let pool = self.load().pool.clone();
                let Some((queue, pool)) = pool.and_then(|pool| Some((front.step(&pool, chain)?, pool))) else {
                    thread::sleep(AGAIN);
                    continue;
                };
                self.queue.store(Some(queue.clone()));
                let _ = to_behind.try_send((pool, queue));
                thread::sleep(EVERY.saturating_sub(started.elapsed()));
            }
        })
    }

    /// The queue that `version` is one of, or the piles behind it. None before its first step.
    pub fn queue(&self, version: &str) -> Option<Arc<Queue>> {
        if version.starts_with(BEHIND) { &self.queue_behind } else { &self.queue }.load_full()
    }
}
