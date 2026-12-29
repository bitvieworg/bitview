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
use bitview_primitives::{AddressBytes, BlockHash, Height, Transaction, VSize};

use crate::{ReadOnlyMempool, state::Pool};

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
    /// The age of an address ([`bitview_api::MempoolQueueBlock::age`]) and how many coins it holds, at `tip`.
    fn address(&self, tip: &BlockHash, address: &AddressBytes) -> Result<Option<(u8, u32)>, impl Display>;
}

/// Payments by their number in a table.
type Payments = Arc<[Arc<Transaction>]>;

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
    /// The payments of the last tables by version; of a pile the one that came first of those in it.
    asked: VecDeque<(Arc<str>, Payments)>,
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

    /// The payment of `version` with that number or ID; none if it isn't there, or `version` is none of the last three.
    pub fn payment(&self, version: &str, payment: NumberOrTxid) -> Option<MempoolQueuePayment> {
        let (_, payments) = self.asked.iter().find(|(known, _)| **known == *version)?;
        let number = match payment {
            NumberOrTxid::Number(number) => number,
            NumberOrTxid::Txid(txid) => payments.iter().position(|tx| tx.txid == txid)? as u32,
        };
        Some(MempoolQueuePayment { number, txid: payments.get(number as usize)?.txid })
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
        // On a thread of its own: after a block the chain is asked of some thousand people more, and the queue never waits
        // for it. While it's busy it takes no other step.
        let (to_behind, steps) = sync_channel::<(Arc<Pool>, Arc<Queue>)>(0);
        thread::scope(|scope| {
            scope.spawn(move || {
                let mut behind = Behind::default();
                for (pool, front) in steps {
                    if let Some(told) = behind.step(pool, &front, chain) {
                        self.queue_behind.store(Some(told));
                    }
                }
            });
            let mut front = Front::new();
            loop {
                let started = Instant::now();
                let pool = self.load().pool.clone();
                let told = pool.and_then(|pool| Some((front.step(&pool, chain)?, pool)));
                let Some((queue, pool)) = told else {
                    thread::sleep(AGAIN);
                    continue;
                };
                self.queue.store(Some(queue.clone()));
                let _ = to_behind.try_send((pool, queue));
                front.ask(chain, started + EVERY);
                thread::sleep(EVERY.saturating_sub(started.elapsed()));
            }
        })
    }

    /// The queue that `version` is one of, or the piles behind it. None before its first step.
    pub fn queue(&self, version: &str) -> Option<Arc<Queue>> {
        if version.starts_with(BEHIND) { &self.queue_behind } else { &self.queue }.load_full()
    }
}
