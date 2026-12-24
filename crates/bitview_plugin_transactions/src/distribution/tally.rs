use std::{collections::BTreeMap, marker::PhantomData};

use bitview_compute::NumericValue;
use vecdb::Pco;

use super::{Kind, no_values};

/// Values below this are counted in place: 0.01 BTC of fee, a block's vbytes, 1,048 sat/vB. Of
/// all of mainnet's, few are above.
const DENSE: usize = 1 << 20;
/// Counts a group adds up, so a rank is found within one group of each level.
const GROUP: usize = 1 << 10;

/// How much there is of each value in a run of blocks, exactly: its transactions, or their vbytes.
pub struct Tally<T, K: Kind> {
    counts: Vec<K::Tallied>,
    groups: Vec<u64>,
    above: BTreeMap<u64, u64>,
    total: u64,
    kind: PhantomData<fn() -> (T, K)>,
}

impl<T, K: Kind> Default for Tally<T, K> {
    fn default() -> Self {
        Self {
            counts: vec![K::Tallied::default(); DENSE],
            groups: vec![0; DENSE / GROUP],
            above: BTreeMap::new(),
            total: 0,
            kind: PhantomData,
        }
    }
}

impl<T, K> Tally<T, K>
where
    T: NumericValue + Pco<NumberType = u64>,
    K: Kind,
{
    #[inline]
    pub fn add(&mut self, value: T, weight: u64) {
        let value = value.to_number();
        match self.counts.get_mut(value as usize) {
            Some(count) => {
                *count += K::Tallied::try_from(weight).expect("a transaction's own count");
                self.groups[value as usize / GROUP] += weight;
            }
            None => *self.above.entry(value).or_default() += weight,
        }
        self.total += weight;
    }

    /// Adds all that `other` counted, passing over the groups it has nothing in.
    pub fn absorb(&mut self, other: &Self) {
        let groups = self.groups.iter_mut().zip(self.counts.chunks_mut(GROUP));
        for ((group, counts), (&more, added)) in groups.zip(other.groups.iter().zip(other.counts.chunks(GROUP))) {
            if more > 0 {
                *group += more;
                for (count, &more) in counts.iter_mut().zip(added) {
                    *count += more;
                }
            }
        }
        for (&value, more) in &other.above {
            *self.above.entry(value).or_default() += more;
        }
        self.total += other.total;
    }

    /// Back to nothing counted, keeping the memory.
    pub fn clear(&mut self) {
        for (group, counts) in self.groups.iter_mut().zip(self.counts.chunks_mut(GROUP)) {
            if std::mem::take(group) > 0 {
                counts.fill(K::Tallied::default());
            }
        }
        self.above.clear();
        self.total = 0;
    }

    /// The percentiles of all that `parts` counted, as if one had.
    pub fn percentiles(parts: &[&Self]) -> [T; 5] {
        let total = parts.iter().map(|part| part.total).sum();
        if total == 0 {
            return no_values();
        }
        [10, 25, 50, 75, 90].map(|percent| Self::at(parts, K::rank(total, percent)))
    }

    /// The first value at which `rank` of the total is reached.
    fn at(parts: &[&Self], rank: u64) -> T {
        let mut left = rank;
        // Passes a count, or stops at the one that reaches the rank.
        let mut passes = |count: u64| {
            let passes = count < left;
            left -= if passes { count } else { 0 };
            passes
        };
        let groups = DENSE / GROUP;
        let group = (0..groups)
            .take_while(|&at| passes(parts.iter().map(|part| part.groups[at]).sum()))
            .count();
        let value = if group < groups {
            let first = group * GROUP;
            let before = (first..first + GROUP)
                .take_while(|&at| passes(parts.iter().map(|part| Into::<u64>::into(part.counts[at])).sum()))
                .count();
            (first + before) as u64
        } else {
            let mut above = BTreeMap::<u64, u64>::new();
            for (&value, count) in parts.iter().flat_map(|part| &part.above) {
                *above.entry(value).or_default() += count;
            }
            above.into_iter().find(|&(_, count)| !passes(count)).expect("the total's rank").0
        };
        T::from_number(value).expect("a number a value gave")
    }
}
