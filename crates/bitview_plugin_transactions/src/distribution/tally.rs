use std::{collections::BTreeMap, marker::PhantomData};

use bitview_compute::NumericValue;
use bitview_vecs::Gather;
use vecdb::{Pco, PcoVecValue};

use super::{Kind, no_values};

/// Values below this are counted in place: 0.01 BTC of fee, a block's vbytes, 1,048 sat/vB. Of
/// all of mainnet's, few are above.
const DENSE: usize = 1 << 20;
/// Counts a group adds up, so a rank is found within one group of each level.
const GROUP: usize = 1 << 10;

/// How much there is of each value a period holds, exactly: its transactions, or their vbytes.
pub struct Tally<T, K> {
    counts: Vec<u64>,
    groups: Vec<u64>,
    above: BTreeMap<u64, u64>,
    total: u64,
    kind: PhantomData<fn() -> (T, K)>,
}

impl<T, K> Default for Tally<T, K> {
    fn default() -> Self {
        Self {
            counts: vec![0; DENSE],
            groups: vec![0; DENSE / GROUP],
            above: BTreeMap::new(),
            total: 0,
            kind: PhantomData,
        }
    }
}

impl<T: PcoVecValue + Pco<NumberType = u64>, K> Tally<T, K> {
    #[inline]
    pub fn add(&mut self, value: T, weight: u64) {
        let value = value.to_number();
        match self.counts.get_mut(value as usize) {
            Some(count) => {
                *count += weight;
                self.groups[value as usize / GROUP] += weight;
            }
            None => *self.above.entry(value).or_default() += weight,
        }
        self.total += weight;
    }

    /// The first value at which `rank` of the total is reached.
    fn at(&self, rank: u64) -> T {
        let mut left = rank;
        // Passes a count, or stops at the one that reaches the rank.
        let mut passes = |&count: &u64| {
            let passes = count < left;
            left -= if passes { count } else { 0 };
            passes
        };
        let group = self.groups.iter().take_while(|count| passes(count)).count();
        let value = if group < self.groups.len() {
            let counts = &self.counts[group * GROUP..];
            (group * GROUP + counts.iter().take_while(|count| passes(count)).count()) as u64
        } else {
            *self.above.iter().find(|(_, count)| !passes(count)).unwrap().0
        };
        T::from_number(value).expect("a number a value gave")
    }
}

impl<T, K> Gather for Tally<T, K>
where
    T: NumericValue + Pco<NumberType = u64>,
    K: Kind,
{
    type Value = [T; 5];

    fn clear(&mut self) {
        for (group, counts) in self.groups.iter_mut().zip(self.counts.chunks_mut(GROUP)) {
            if std::mem::take(group) > 0 {
                counts.fill(0);
            }
        }
        self.above.clear();
        self.total = 0;
    }

    fn value(&self) -> [T; 5] {
        if self.total == 0 {
            return no_values();
        }
        [10, 25, 50, 75, 90].map(|percent| self.at(K::rank(self.total, percent)))
    }
}
