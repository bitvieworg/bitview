//! What a step leaves behind it, for the queue and for the piles alike: the next version, and how the people look.

use std::{
    collections::{HashMap, VecDeque, hash_map::Entry},
    sync::{Arc, OnceLock},
};

use bitview_api::MempoolQueueStep;
use bitview_primitives::{BlockHash, Height, VSize};
use rustc_hash::FxHashMap;
use tracing::warn;

use super::{
    Chain, Queue, Said, Txids,
    asking::Asking,
    json,
    payment::Payment,
    signed::{Address, Signer},
    table::{BLOCKS, Table},
};
use crate::{state::Pool, stores::AddrTracker};

/// Five minutes of steps: who comes later gets the whole.
const KEPT: usize = 60;
/// The tables a payment can still be asked of by its number: a tap fits though a step came in between.
const ASKED: usize = 3;
/// For so many of the last steps with a block the table just before is kept too: whoever the block took has no newer number,
/// and a page may show them leaving, and ask for them, for longer than three steps.
const TAKEN: usize = 2;
/// The age of keys without an address: a grown-up's.
const GROWN: u8 = 4;

/// What the last step left, of the queue or of the piles behind it.
#[derive(Default)]
pub struct Told {
    pub last: Option<Arc<Queue>>,
    /// What the chain said of each address in use.
    heard: HashMap<Address, Heard>,
    /// The tip the chain was last asked at.
    tip: BlockHash,
}

struct Heard {
    said: Said,
    /// The tip it is true at.
    tip: BlockHash,
    /// How many coins it still holds once all that waits is through, as of the last step that knew; none until it's told.
    left: Option<u32>,
}

impl Told {
    /// Makes `table` the last. Without a `step` to it from the one before, it starts anew.
    pub fn tell(
        &mut self,
        version: String,
        height: Height,
        rest: (u32, VSize),
        table: Table,
        txids: Txids,
        step: Option<MempoolQueueStep>,
    ) -> Arc<Queue> {
        let version: Arc<str> = version.into();
        let (mut steps, mut asked, mut taken) = (VecDeque::new(), VecDeque::new(), VecDeque::new());
        if let Some(last) = &self.last {
            asked.clone_from(&last.asked);
            taken.clone_from(&last.taken);
            if let Some(step) = step {
                if !step.found.is_empty() {
                    taken.extend(asked.back().cloned());
                }
                let step = MempoolQueueStep { from: Some(last.version.to_string()), to: version.to_string(), rest, ..step };
                steps.clone_from(&last.steps);
                steps.push_back((last.version.clone(), json(&step)));
            }
        }
        asked.push_back((version.clone(), txids));
        steps.drain(..steps.len().saturating_sub(KEPT));
        asked.drain(..asked.len().saturating_sub(ASKED));
        taken.drain(..taken.len().saturating_sub(TAKEN));
        let queue = Arc::new(Queue { version, height, steps, table, rest, whole: OnceLock::new(), asked, taken });
        self.last = Some(queue.clone());
        queue
    }

    /// Whether the chain said how each who signed `payment` looks; it's asked about the new and those a block may have
    /// changed ([`Self::follow`]). A payment is told once it did, so that nobody is taken for somebody else. Where the time
    /// is over, the new wait for a next step, and the others stay as they were told till then.
    pub fn knows(&mut self, payment: &Payment, asking: &mut Asking<impl Chain>) -> bool {
        payment.signers.iter().filter_map(|signer| Some((signer, signer.address?))).all(|(signer, address)| {
            let known = self.heard.get(&address);
            if known.is_some_and(|heard| heard.tip == asking.tip) {
                return true;
            }
            match asking.of(&payment.address(signer)) {
                Some(said) => {
                    let left = known.and_then(|heard| heard.left);
                    self.heard.insert(address, Heard { said, tip: asking.tip, left });
                    true
                }
                None => known.is_some_and(|heard| heard.left.is_some()),
            }
        })
    }

    /// Tells the table how its people look: how old the oldest address is that they signed for at the payment they stand
    /// at, and how many coins theirs still hold once all that waits is through.
    pub fn look(&mut self, table: &mut Table, addrs: &AddrTracker) {
        let mut newest: HashMap<Address, u32> = HashMap::new();
        for (n, _, signer, address) in signed(table) {
            let payment = |n: u32| &table.bags[n as usize].payment;
            match newest.entry(address) {
                Entry::Occupied(mut at) => {
                    if payment(n).came() > payment(*at.get()).came() {
                        at.insert(n);
                    }
                }
                Entry::Vacant(at) => {
                    at.insert(n);
                    let heard = self.heard.get_mut(&address).expect("known");
                    // What it held before a block and what waits after it don't add up.
                    if heard.tip == self.tip {
                        let waits = addrs.get(&payment(n).address(signer)).map(|entry| &entry.stats);
                        let (comes, goes) = waits.map_or((0, 0), |stats| (stats.funded_txo_count, stats.spent_txo_count));
                        heard.left = Some((heard.said.coins + comes).saturating_sub(goes));
                    }
                }
            }
        }
        self.heard.retain(|address, _| newest.contains_key(address));

        let mut looks = vec![(None, 0u32); table.people.len()];
        for (n, who, _, address) in signed(table).filter(|&(n, who, ..)| table.people[who as usize].at == n) {
            let heard = &self.heard[&address];
            let look = &mut looks[who as usize];
            look.0 = look.0.max(Some(heard.said.age));
            // An address counts once, for the first who stands at the newest payment it pays for.
            if newest.get(&address) == Some(&n) {
                newest.remove(&address);
                look.1 = look.1.saturating_add(heard.left.expect("told"));
            }
        }
        for (somebody, (age, coins)) in table.people.iter_mut().zip(looks) {
            somebody.age = age.unwrap_or(GROWN);
            somebody.coins = match coins {
                0 => 0,
                1..10 => 1,
                10..100 => 2,
                100.. => 3,
            };
        }
    }

    /// After a block: what the chain said before it still holds for all whom it left as they were. Who was in no block yet
    /// has no number the chain could name, and is asked about again.
    pub fn follow(&mut self, asking: &mut Asking<impl Chain>) {
        let since = self.tip;
        if since == asking.tip {
            return;
        }
        let known = self.heard.iter_mut().filter(|(_, heard)| heard.tip == since);
        let mut same: FxHashMap<_, _> =
            known.filter_map(|(&(kind, _), heard)| Some(((kind, heard.said.number?), &mut heard.tip))).collect();
        let changed = |kind, number| {
            same.remove(&(kind, number));
        };
        let followed = match asking.chain.changed(&since, &asking.tip, changed) {
            Ok(Some(followed)) => followed,
            Ok(None) => {
                asking.moved = true;
                return;
            }
            Err(error) => {
                warn!(%error, "mempool queue: who changed with a block can't be read, so everybody is asked about");
                false
            }
        };
        self.tip = asking.tip;
        if followed {
            same.into_values().for_each(|tip| *tip = asking.tip);
        }
    }
}

/// How many payments wait behind the seventh block, and their size.
pub fn rest(pool: &Pool) -> (u32, VSize) {
    let behind = pool.graph.block_stats.iter().skip(BLOCKS);
    behind.fold(Default::default(), |(count, size), block| (count + block.tx_count, size + VSize::from(block.total_weight)))
}

/// Each payment's number with each address somebody signed for there, and that somebody's number.
fn signed(table: &Table) -> impl Iterator<Item = (u32, u32, &Signer, Address)> {
    table.each().flat_map(|(n, bag, people)| {
        bag.payment.signers.iter().filter_map(move |signer| Some((n, people[signer.who as usize], signer, signer.address?)))
    })
}
