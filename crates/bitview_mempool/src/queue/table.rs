//! The payments of the next seven blocks and who signed them, each known by its number, and the step from one such table
//! to the next. The whole is the step from an empty one, so there is one format.

use std::{collections::HashMap, fmt::Write, mem, sync::Arc};

use bitview_api::{MempoolQueueBlock, MempoolQueueChanges, MempoolQueueFound, MempoolQueueStep};
use rustc_hash::FxHashMap;

use super::{payment::Payment, signed::Person};

/// The blocks told payment by payment.
pub const BLOCKS: usize = 7;

/// A payment where it waits.
#[derive(Clone)]
pub struct Bag {
    pub payment: Arc<Payment>,
    /// [`Payment::rate`]; of a pile, how many more are in it.
    pub rate: u32,
    pub block: u8,
}

pub struct Somebody {
    pub person: Person,
    /// The payment they stand at, the newest they signed.
    pub at: u32,
    pub age: u8,
    pub coins: u8,
}

/// Block by block, and inside a block by the numbers of the table before, whichever block they stood in there, then the new.
#[derive(Default)]
pub struct Table {
    /// Whether each bag is a pile of payments that look alike, all in one block: those behind the seventh.
    pub piles: bool,
    pub bags: Vec<Bag>,
    /// By the first payment that names them.
    pub people: Vec<Somebody>,
    /// Who signed each bag, by number, one bag after another.
    pub signers: Vec<u32>,
}

impl Table {
    /// The table of `blocks`: in each, those already here in the order they stand, then the new by when they came, one
    /// person's together, as alike things take few bytes. How the people look isn't in it yet.
    pub fn next(&self, blocks: impl IntoIterator<Item = Vec<Bag>>) -> Self {
        let old = self.numbers();
        let mut bags = Vec::new();
        for block in blocks {
            let (mut kept, mut new): (Vec<_>, Vec<_>) = block.into_iter().partition(|bag| old.contains_key(&id(bag)));
            kept.sort_unstable_by_key(|bag| old[&id(bag)]);
            new.sort_unstable_by_key(|bag| bag.payment.came());
            bags.append(&mut kept);
            let first = |bag: &Bag| bag.payment.people.first().copied();
            let mut turns = HashMap::new();
            for bag in &new {
                let turn = turns.len();
                turns.entry(first(bag)).or_insert(turn);
            }
            new.sort_by_key(|bag| turns[&first(bag)]);
            bags.append(&mut new);
        }
        let mut table = Self { piles: self.piles, bags, ..Self::default() };
        let mut seats = HashMap::new();
        for (n, bag) in (0u32..).zip(table.bags.iter()) {
            for &person in &bag.payment.people {
                let seat = *seats.entry(person).or_insert_with(|| {
                    table.people.push(Somebody { person, at: n, age: 0, coins: 0 });
                    table.people.len() as u32 - 1
                });
                table.signers.push(seat);
                let at = &mut table.people[seat as usize].at;
                if bag.payment.came() > table.bags[*at as usize].payment.came() {
                    *at = n;
                }
            }
        }
        table
    }

    /// The step from this table to `new`. `left` says why a payment that isn't there any more left, as
    /// [`MempoolQueueStep::gone`] tells it.
    pub fn step(&self, new: &Self, found: Vec<MempoolQueueFound>, left: impl Fn(&Payment) -> i64) -> MempoolQueueStep {
        /// What a reader holds of somebody once they have read `blocks`.
        #[derive(Clone, Copy)]
        struct Held {
            /// From before the step; who is new comes behind all.
            number: u32,
            at: Option<u32>,
            age: u8,
            coins: u8,
        }
        let old = self.numbers();
        let before: Vec<Option<u32>> = new.bags.iter().map(|bag| old.get(&id(bag)).copied()).collect();
        let mut now = vec![None; self.bags.len()];
        for (n, before) in (0u32..).zip(&before) {
            if let Some(before) = before {
                now[*before as usize] = Some(n);
            }
        }
        let numbers: HashMap<_, _> = (0u32..).zip(&self.people).map(|(n, somebody)| (somebody.person, n)).collect();
        let mut held: Vec<Option<Held>> = new
            .people
            .iter()
            .map(|somebody| {
                let &number = numbers.get(&somebody.person)?;
                let &Somebody { at, age, coins, .. } = &self.people[number as usize];
                Some(Held { number, at: now[at as usize], age, coins })
            })
            .collect();

        let mut blocks = vec![MempoolQueueBlock::default(); if self.piles { 1 } else { BLOCKS }];
        let (mut last, mut next, mut minute) = (None, self.people.len() as u32, [0; BLOCKS]);
        for ((n, bag, people), _) in new.each().zip(&before).filter(|(_, before)| before.is_none()) {
            let (facts, block) = (&bag.payment.facts, usize::from(bag.block));
            let told = &mut blocks[block];
            told.vsize.push(facts.vsize);
            told.fee.push(facts.fee);
            (if self.piles { &mut told.more } else { &mut told.rate }).push(bag.rate);
            told.sent_least.push(facts.sent_least);
            told.all_to_one_address.push(facts.all_to_one_address.into());
            told.first_seen.push(i64::from(facts.minute) - i64::from(minute[block]));
            minute[block] = facts.minute;
            told.kind.push(facts.kind);
            told.tx_kind.push(facts.tx_kind as u8);
            told.taproot_key_only.push(facts.taproot_key_only.into());
            write!(told.look, "{:x}", facts.look).expect("a String takes all");
            told.signers.push(people.len() as u32);
            for &seat in people {
                let somebody = &new.people[seat as usize];
                let known = &mut held[seat as usize];
                told.who.push(match known {
                    None => 0,
                    Some(known) if last == Some(known.number) => 1,
                    Some(known) => known.number + 2,
                });
                let known = known.get_or_insert_with(|| {
                    write!(told.face, "{:04x}", face(&somebody.person)).expect("a String takes all");
                    told.age.push(somebody.age);
                    told.coins.push(somebody.coins);
                    next += 1;
                    Held { number: next - 1, at: None, age: somebody.age, coins: somebody.coins }
                });
                known.at = Some(n);
                last = Some(known.number);
            }
        }

        let bags = || (0..).zip(self.bags.iter());
        let kept = || before.iter().enumerate().filter_map(|(n, before)| Some((n as u32, &self.bags[(*before)? as usize])));
        let people = || (0..).zip(&new.people).zip(held.iter().map(|held| held.expect("somebody signed in one of the two")));
        let rate = changes(kept().filter_map(|(n, bag)| {
            let rate = new.bags[n as usize].rate;
            (rate != bag.rate).then_some((n, rate.into()))
        }));
        let (rate, more) = if self.piles { (Default::default(), rate) } else { (rate, Default::default()) };
        MempoolQueueStep {
            gone: changes(bags().filter(|(n, _)| now[*n as usize].is_none()).map(|(n, bag)| (n, left(&bag.payment)))),
            moved: changes(bags().filter_map(|(n, bag)| {
                let to = new.bags[now[n as usize]? as usize].block;
                (to != risen(bag.block, &found)).then_some((n, to.into()))
            })),
            rate,
            more,
            at: changes(people().filter(|((_, now), held)| held.at != Some(now.at)).map(|((n, now), _)| (n, now.at.into()))),
            age: changes(people().filter(|((_, now), held)| held.age != now.age).map(|((n, now), _)| (n, now.age.into()))),
            coins: changes(
                people().filter(|((_, now), held)| held.coins != now.coins).map(|((n, now), _)| (n, now.coins.into())),
            ),
            found,
            sum: new.sum(),
            blocks,
            ..MempoolQueueStep::default()
        }
    }

    /// Each payment's number, the payment, and the numbers of those who signed it.
    pub fn each(&self) -> impl Iterator<Item = (u32, &Bag, &[u32])> {
        let mut signers = &self.signers[..];
        (0..).zip(&*self.bags).map(move |(n, bag)| {
            let (people, rest) = signers.split_at(bag.payment.people.len());
            signers = rest;
            (n, bag, people)
        })
    }

    fn numbers(&self) -> FxHashMap<*const Payment, u32> {
        self.bags.iter().zip(0..).map(|(bag, n)| (id(bag), n)).collect()
    }

    /// [`MempoolQueueStep::sum`]. (Without `tx_kind`: who passes over it has the same.)
    fn sum(&self) -> u32 {
        let mut sum = 1u32;
        let mut add = |n: u32| {
            sum = (sum ^ n).wrapping_mul(0x9e37_79b1);
            sum ^= sum >> 15;
        };
        for (_, Bag { payment, rate, block }, people) in self.each() {
            let facts = &payment.facts;
            let (fee, sent) = (u64::from(facts.fee), u64::from(facts.sent_least));
            for n in [
                u32::from(*block),
                u64::from(facts.vsize) as u32,
                fee as u32,
                (fee >> 32) as u32,
                *rate,
                sent as u32,
                (sent >> 32) as u32,
                facts.all_to_one_address.into(),
                facts.minute,
                facts.kind.into(),
                facts.taproot_key_only.into(),
                facts.look.into(),
                people.len() as u32,
            ] {
                add(n);
            }
            people.iter().for_each(|&n| add(n));
        }
        for somebody in &self.people {
            let Somebody { person, at, age, coins } = somebody;
            [face(person).into(), (*age).into(), (*coins).into(), *at].into_iter().for_each(&mut add);
        }
        sum
    }
}

/// The block a payment stands in once those of `found` are gone: if one took more than half of block 1's room, all behind
/// it move up.
pub fn risen(block: u8, found: &[MempoolQueueFound]) -> u8 {
    block.saturating_sub(found.iter().map(|found| found.1).sum())
}

fn changes(changed: impl Iterator<Item = (u32, i64)>) -> MempoolQueueChanges {
    let mut before = 0;
    let (numbers, values) = changed.map(|(n, value)| (n - mem::replace(&mut before, n), value)).unzip();
    MempoolQueueChanges(numbers, values)
}

pub fn id(bag: &Bag) -> *const Payment {
    Arc::as_ptr(&bag.payment)
}

/// The last two bytes of what somebody's own address carries.
fn face(person: &Person) -> u16 {
    u16::from_be_bytes([person[30], person[31]])
}
