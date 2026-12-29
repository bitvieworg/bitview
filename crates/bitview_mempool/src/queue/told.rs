//! What a step leaves behind it, for the queue and for the piles alike: the next version, and how the people look.

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, OnceLock},
    time::Instant,
};

use bitview_api::MempoolQueueStep;
use bitview_primitives::{AddressBytes, BlockHash, Height, OutputType, VSize};
use tracing::warn;

use super::{
    Chain, Payments, Queue, json,
    signed::{Address, Signer},
    table::{BLOCKS, Table},
};
use crate::{state::Pool, stores::AddrTracker};

/// Five minutes of steps: who comes later gets the whole.
const KEPT: usize = 60;
/// The tables a payment can still be asked of by its number: a tap fits though a step came in between.
const ASKED: usize = 3;
/// The age of keys without an address: a grown-up's.
const GROWN: u8 = 4;
/// The age where the chain couldn't say it.
const UNKNOWN: u8 = 7;

/// What the last step left, of the queue or of the piles behind it.
#[derive(Default)]
pub struct Told {
    pub last: Option<Arc<Queue>>,
    /// What the chain said of each address in use.
    pub said: HashMap<Address, Said>,
}

/// The age and the coins of an address at `tip`.
#[derive(Clone, Copy)]
pub struct Said {
    age: u8,
    coins: u32,
    tip: BlockHash,
}

impl Told {
    /// Makes `table` the last. Without a `step` to it from the one before, it starts anew.
    pub fn tell(
        &mut self,
        version: String,
        height: Height,
        rest: (u32, VSize),
        table: Table,
        payments: Payments,
        step: Option<MempoolQueueStep>,
    ) -> Arc<Queue> {
        let version: Arc<str> = version.into();
        let (mut steps, mut asked) = (VecDeque::new(), VecDeque::new());
        if let Some(last) = &self.last {
            asked.clone_from(&last.asked);
            if let Some(step) = step {
                let step = MempoolQueueStep { from: Some(last.version.to_string()), to: version.to_string(), rest, ..step };
                steps.clone_from(&last.steps);
                steps.push_back((last.version.clone(), json(&step)));
            }
        }
        asked.push_back((version.clone(), payments));
        steps.drain(..steps.len().saturating_sub(KEPT));
        asked.drain(..asked.len().saturating_sub(ASKED));
        let queue = Arc::new(Queue { version, height, steps, table, rest, whole: OnceLock::new(), asked });
        self.last = Some(queue.clone());
        queue
    }

    /// Tells the table how its people look: how old the oldest address is that they signed for at the payment they stand
    /// at, and how many coins theirs still hold once all that waits is through. What the chain said at an earlier tip will
    /// do, as asking takes seconds after a block: [`Self::ask`] makes up for it.
    pub fn look(&mut self, table: &mut Table, tip: &BlockHash, addrs: &AddrTracker, chain: &impl Chain) -> Option<()> {
        let mut newest: HashMap<Address, u32> = HashMap::new();
        for (n, who, signer, address) in signed(table) {
            let payment = |n: u32| &table.bags[n as usize].payment;
            let at = newest.entry(address).or_insert(n);
            if payment(n).came() > payment(*at).came() {
                *at = n;
            }
            if table.people[who as usize].at == n && !self.said.contains_key(&address) {
                let (age, coins) = hear(chain, tip, &payment(n).address(signer))?;
                self.said.insert(address, Said { age, coins, tip: *tip });
            }
        }

        let mut in_use = HashMap::new();
        let mut looks = vec![(None, 0u32); table.people.len()];
        for (n, who, signer, address) in signed(table).filter(|&(n, who, ..)| table.people[who as usize].at == n) {
            let said = self.said[&address];
            in_use.insert(address, said);
            let look = &mut looks[who as usize];
            look.0 = look.0.max(Some(said.age));
            // An address counts once, for the first who stands at the newest payment it pays for.
            if newest.get(&address) == Some(&n) {
                newest.remove(&address);
                let waits = addrs.get(&table.bags[n as usize].payment.address(signer)).map(|entry| &entry.stats);
                let (comes, goes) = waits.map_or((0, 0), |stats| (stats.funded_txo_count, stats.spent_txo_count));
                look.1 = look.1.saturating_add((said.coins + comes).saturating_sub(goes));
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
        self.said = in_use;
        Some(())
    }

    /// Asks the chain, until `until`, about the addresses it last spoke of at another tip than `tip`. Whether there were any.
    pub fn ask(&mut self, tip: &BlockHash, chain: &impl Chain, until: Instant) -> bool {
        let Some(last) = &self.last else { return false };
        let mut any = false;
        for (n, _, signer, address) in signed(&last.table) {
            let Some(said) = self.said.get_mut(&address).filter(|said| said.tip != *tip) else { continue };
            any = true;
            let bytes = last.table.bags[n as usize].payment.address(signer);
            let Some((age, coins)) = (Instant::now() < until).then(|| hear(chain, tip, &bytes)).flatten() else { break };
            *said = Said { age, coins, tip: *tip };
        }
        any
    }
}

/// The age and the coins of an address. One that can't be read holds nobody up: the log says so, and its age is told as not
/// known until the chain is asked again, after the next block.
fn hear(chain: &impl Chain, tip: &BlockHash, address: &AddressBytes) -> Option<(u8, u32)> {
    chain.address(tip, address).unwrap_or_else(|error| {
        warn!(%error, kind = %OutputType::from(address), "mempool queue: an address can't be read");
        Some((UNKNOWN, 0))
    })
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
