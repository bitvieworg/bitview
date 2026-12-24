use std::ops::Range;

use bitview_primitives::CentsCompact;
use bitview_primitives::Cents;

use super::BucketedPrice;

/// Origins under one leaf: read one by one at a run's two ends, so the tree is this much smaller.
const GROUP: usize = 16;

/// A lowest and highest price, as `CentsCompact`'s.
type Extremes = (u32, u32);

/// No price: the lowest's past any (`CentsCompact`'s NaN, never an origin's), the highest's under any.
const NONE: Extremes = (u32::MAX, 0);

/// The lowest and highest price among the origin heights still holding coins, over any run of
/// heights (prices over `CentsCompact`'s ceiling, $42,949,672.94, held there, as the index's are).
/// A coin's cost basis is its origin block's price and an age cohort is one run of
/// origin heights (its youngest or its oldest), so a run's extremes are a cohort's, exactly. An
/// origin empties once at most (coins are created only at their own height): its updates over
/// all history are as many as the heights.
///
/// A segment tree over groups of [`GROUP`] origins: its leaves from `groups`, each node over its
/// two children. What each origin holds (`sats`) and its price stay the caller's.
#[derive(Default)]
pub struct HeldExtremes {
    nodes: Vec<Extremes>,
    groups: usize,
}

impl HeldExtremes {
    /// Room for `len` origins, those held kept.
    pub(crate) fn reserve(&mut self, len: usize) {
        let groups = len.div_ceil(GROUP);
        if groups <= self.groups {
            return;
        }
        let groups = groups.next_power_of_two();
        let mut nodes = vec![NONE; 2 * groups];
        nodes[groups..groups + self.groups].copy_from_slice(&self.nodes[self.groups..]);
        *self = Self { nodes, groups };
        self.build();
    }

    /// Every origin of `sats` holding coins, at its price.
    pub(crate) fn restore(&mut self, sats: &[u64], prices: &[BucketedPrice]) {
        self.nodes.fill(NONE);
        for group in 0..sats.len().div_ceil(GROUP) {
            self.nodes[self.groups + group] = read_group(group, sats, prices);
        }
        self.build();
    }

    /// Takes in that `origin` began or stopped holding coins, as `sats` now says.
    pub(crate) fn update(&mut self, origin: usize, sats: &[u64], prices: &[BucketedPrice]) {
        let group = origin / GROUP;
        let mut node = self.groups + group;
        let mut now = read_group(group, sats, prices);
        while self.nodes[node] != now {
            self.nodes[node] = now;
            node /= 2;
            if node == 0 {
                break;
            }
            now = self.children(node);
        }
    }

    /// The lowest and highest price of the origins held in `from..to`; NaN both where none is.
    pub(crate) fn range(
        &self,
        from: usize,
        to: usize,
        sats: &[u64],
        prices: &[BucketedPrice],
    ) -> (Cents, Cents) {
        let (first, last) = (from.div_ceil(GROUP), to / GROUP);
        let found = if first >= last {
            read(from..to, sats, prices)
        } else {
            let mut found = merge(
                read(from..first * GROUP, sats, prices),
                read(last * GROUP..to, sats, prices),
            );
            let (mut l, mut r) = (first + self.groups, last + self.groups);
            while l < r {
                if l & 1 == 1 {
                    found = merge(found, self.nodes[l]);
                    l += 1;
                }
                if r & 1 == 1 {
                    r -= 1;
                    found = merge(found, self.nodes[r]);
                }
                (l, r) = (l / 2, r / 2);
            }
            found
        };
        if found == NONE {
            return (Cents::NAN, Cents::NAN);
        }
        let cents = |value: u32| Cents::from(CentsCompact::from(value));
        (cents(found.0), cents(found.1))
    }

    fn build(&mut self) {
        for node in (1..self.groups).rev() {
            self.nodes[node] = self.children(node);
        }
    }

    #[inline]
    fn children(&self, node: usize) -> Extremes {
        merge(self.nodes[2 * node], self.nodes[2 * node + 1])
    }
}

fn read_group(group: usize, sats: &[u64], prices: &[BucketedPrice]) -> Extremes {
    let from = group * GROUP;
    read(from..sats.len().min(from + GROUP), sats, prices)
}

/// The extremes of a run's origins holding coins, one by one.
fn read(run: Range<usize>, sats: &[u64], prices: &[BucketedPrice]) -> Extremes {
    sats[run.clone()]
        .iter()
        .zip(&prices[run])
        .filter(|&(&sats, _)| sats != 0)
        .fold(NONE, |found, (_, price)| {
            let price = u32::from(price.price());
            merge(found, (price, price))
        })
}

#[inline]
fn merge(a: Extremes, b: Extremes) -> Extremes {
    (a.0.min(b.0), a.1.max(b.1))
}
