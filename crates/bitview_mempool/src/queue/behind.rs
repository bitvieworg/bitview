//! Everybody behind the seventh block, told in piles: payments of one first signer, size, fee, kind of address, look and
//! kind are one row with how many there are.

use std::{
    collections::{HashMap, hash_map::Entry},
    sync::Arc,
};

use bitview_primitives::{Timestamp, Transaction, Txid};
use rustc_hash::FxHashMap;

use super::{
    BEHIND, Chain, Queue,
    asking::Asking,
    payment::Payment,
    table::{BLOCKS, Bag, Table, id},
    told::{Told, rest},
};
use crate::state::Pool;

#[derive(Default)]
pub struct Behind {
    told: Told,
    /// The payments that wait there and the pile each is in, so that each is read once, also
    /// where it isn't told yet.
    piled: FxHashMap<*const Transaction, Piled>,
    steps: u64,
}

struct Piled {
    /// Held, so that no other payment gets its place in memory, by which it's known.
    _tx: Arc<Transaction>,
    pile: Arc<Payment>,
    /// The last of [`Behind::steps`] it waited there.
    at: u64,
}

impl Behind {
    /// The payments behind the seventh block as `pool` has them, those that look alike in one pile. `front` is the queue
    /// made of the same `pool`. None if the chain stands at another tip before all are asked about.
    pub fn step(&mut self, pool: Arc<Pool>, front: &Queue, chain: &impl Chain) -> Option<Arc<Queue>> {
        struct Pile<'a> {
            bag: Bag,
            /// When the first of those in it came, and that one.
            came: (Timestamp, Txid),
            first: &'a Arc<Transaction>,
        }
        self.steps += 1;
        let last = self.told.last.clone();
        let nothing = Table { piles: true, ..Table::default() };
        let old = last.as_deref().map_or(&nothing, |last| &last.table);
        let mut known: HashMap<_, _> = self.piled.values().map(|piled| (piled.pile.alike(), piled.pile.clone())).collect();
        let mut piles = FxHashMap::<_, Pile>::default();
        for (index, _) in (BLOCKS..pool.graph.block_stats.len()).flat_map(|block| pool.graph.block(block)) {
            let record = pool.txs.record_at(index.as_usize());
            let piled = self.piled.entry(Arc::as_ptr(&record.tx)).or_insert_with(|| {
                let payment = Payment::read(&record.tx, record.entry.first_seen, front.height);
                let pile = known.entry(payment.alike()).or_insert_with(|| Arc::new(payment.pile())).clone();
                Piled { _tx: record.tx.clone(), pile, at: 0 }
            });
            piled.at = self.steps;
            let (came, first) = ((record.entry.first_seen, record.tx.txid), &record.tx);
            match piles.entry(Arc::as_ptr(&piled.pile)) {
                Entry::Vacant(pile) => {
                    let bag = Bag { payment: piled.pile.clone(), rate: 0, block: 0 };
                    pile.insert(Pile { bag, came, first });
                }
                Entry::Occupied(pile) => {
                    let pile = pile.into_mut();
                    pile.bag.rate += 1;
                    if came < pile.came {
                        (pile.came, pile.first) = (came, first);
                    }
                }
            }
        }
        self.piled.retain(|_, piled| piled.at == self.steps);
        let mut asking = Asking::new(chain, pool.tip);
        self.told.follow(&mut asking);
        piles.retain(|_, pile| self.told.knows(&pile.bag.payment, &mut asking));
        if asking.moved {
            return None;
        }
        let mut table = old.next([piles.values().map(|pile| pile.bag.clone()).collect()]);
        let payments = table.bags.iter().map(|bag| piles[&id(bag)].first.clone()).collect();
        self.told.look(&mut table, &pool.addrs);
        let step = last.is_some().then(|| old.step(&table, Vec::new(), |_| 0));
        let version = format!("{BEHIND}-{}", front.version);
        Some(self.told.tell(version, front.height, rest(&pool), table, payments, step))
    }
}
