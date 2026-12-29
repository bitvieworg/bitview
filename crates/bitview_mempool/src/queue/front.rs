//! The next seven blocks, payment by payment.

use std::{
    array,
    collections::{HashMap, HashSet},
    hash::{BuildHasher, RandomState},
    sync::{Arc, Weak},
    time::Instant,
};

use bitview_api::{MempoolQueueFound, MempoolQueueStep};
use bitview_primitives::{BlockHash, Height, VSize};
use rustc_hash::FxHashMap;

use super::{
    Chain, Queue,
    payment::Payment,
    table::{BLOCKS, Bag, Table, risen},
    told::{Told, rest},
};
use crate::{snapshot::TxIndex, state::Pool};

pub struct Front {
    /// The publication the last step was made of, let go: its graph alone is some 30 MB.
    pool: Weak<Pool>,
    told: Told,
    /// The last blocks of its chain, oldest first.
    blocks: Vec<BlockHash>,
    /// This process, in each version's name: a version of another run or server is none of ours.
    name: u32,
    count: u64,
}

impl Front {
    pub fn new() -> Self {
        Self {
            pool: Weak::new(),
            told: Told::default(),
            blocks: Vec::new(),
            name: RandomState::new().hash_one(0) as u32,
            count: 0,
        }
    }

    /// The queue as `pool` has it; none if nothing changed, or if the chain stands at another tip or is being written: the
    /// next step then tells it all.
    pub fn step(&mut self, pool: &Arc<Pool>, chain: &impl Chain) -> Option<Arc<Queue>> {
        if self.pool.as_ptr() == Arc::as_ptr(pool) {
            return None;
        }
        let (height, _) = chain.tip().filter(|(_, tip)| *tip == pool.tip)?;
        let blocks = pool.ancestry.blocks();
        let height_of = |at: usize, blocks: usize, tip: Height| Height::from(usize::from(tip) + 1 + at - blocks);
        // The newest block both hold: what came after it here was undone, there found. Without one (many blocks at once)
        // the queue starts anew.
        let common = blocks
            .iter()
            .enumerate()
            .rev()
            .find_map(|(at, block)| Some((self.blocks.iter().rposition(|hash| *hash == block.hash)?, at)));
        let last = self.told.last.clone();
        let last = last.as_deref();
        let nothing = Table::default();
        let old = last.filter(|_| common.is_some()).map_or(&nothing, |last| &last.table);

        let (mut found, mut undone) = (Vec::new(), Vec::new());
        let mut taken = HashMap::new();
        if let (Some((fork, common)), Some(last)) = (common, last) {
            undone = (fork + 1..self.blocks.len()).map(|at| height_of(at, self.blocks.len(), last.height)).collect();
            for (at, block) in blocks.iter().enumerate().skip(common + 1) {
                let height = height_of(at, blocks.len(), height);
                let took: HashSet<_> = block.txids.iter().collect();
                let (mut room, mut left) = (VSize::default(), VSize::default());
                for bag in old.bags.iter().filter(|bag| risen(bag.block, &found) == 0) {
                    let txid = &bag.payment.tx.txid;
                    if !taken.contains_key(txid) {
                        room += bag.payment.facts.vsize;
                        left += if took.contains(txid) { bag.payment.facts.vsize } else { VSize::default() };
                    }
                }
                // (The first is the miner's own.)
                let strangers = block.txids.iter().skip(1).filter(|txid| pool.graveyard.get(txid).is_none()).count();
                found.push(MempoolQueueFound(height, (left + left > room).into(), strangers as u32));
                taken.extend(took.into_iter().map(|txid| (*txid, height)));
            }
        }

        let known: FxHashMap<_, _> =
            last.iter().flat_map(|last| &*last.table.bags).map(|bag| (Arc::as_ptr(&bag.payment.tx), &bag.payment)).collect();
        let front: [_; BLOCKS] = array::from_fn(|block| {
            let bag = |(index, rate): (TxIndex, _)| {
                let record = pool.txs.record_at(index.as_usize());
                let known = known.get(&Arc::as_ptr(&record.tx)).map(|payment| Arc::clone(payment));
                let payment = known.unwrap_or_else(|| Arc::new(Payment::read(&record.tx, record.entry.first_seen, height)));
                Bag { rate: payment.rate(rate), block: block as u8, payment }
            };
            pool.graph.block(block).map(bag).collect()
        });
        let mut table = old.next(front);
        self.told.look(&mut table, &pool.tip, &pool.addrs, chain)?;

        let left = |payment: &Payment| match taken.get(&payment.tx.txid) {
            Some(height) => i64::from(**height),
            // Still there with this body: behind the seventh block.
            None => match pool.txs.record(&payment.tx.txid) {
                Some(record) if Arc::ptr_eq(&record.tx, &payment.tx) => -1,
                _ => 0,
            },
        };
        let step = common.map(|_| MempoolQueueStep { undone, ..old.step(&table, found, left) });
        self.count += 1;
        self.pool = Arc::downgrade(pool);
        self.blocks = blocks.iter().map(|block| block.hash).collect();
        let payments = table.bags.iter().map(|bag| bag.payment.tx.clone()).collect();
        Some(self.told.tell(format!("{:08x}-{}", self.name, self.count), height, rest(pool), table, payments, step))
    }

    /// Asks the chain again, until `until`, about those whom the last step told as they were before a block. There is a
    /// next step then, though nothing else changed.
    pub fn ask(&mut self, chain: &impl Chain, until: Instant) {
        if self.blocks.last().is_some_and(|tip| self.told.ask(tip, chain, until)) {
            self.pool = Weak::new();
        }
    }
}
