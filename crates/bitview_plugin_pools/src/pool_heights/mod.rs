use std::{marker::PhantomData, sync::Arc};

use arc_swap::{ArcSwap, Guard};
use bitview_primitives::PoolSlug;
use bitview_primitives::Height;
use rangeindex::Pages;
use rustc_hash::FxHashMap;
use vecdb::{
    AnyVec, ReadOnlyClone, ReadableVec, TypedVec, VecIndex, VecReader, VecValue, Version,
    ZeroCopyStrategy, ZeroCopyVec,
};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

/// A chain-wide per-block series split by pool, by its slot in [`Totals`].
/// Stored in this order ([`Running`]): a change of order or meaning raises the plugin's `STORAGE`
/// version.
#[derive(Clone, Copy, Debug)]
pub enum Column {
    CoinbaseSats,
    CoinbaseCents,
    FeeSats,
    FeeCents,
    EmptyBlocks,
    Bip54LocktimeBlocks,
    NonzeroLocktimeBlocks,
    Under0p1SatVbTxs,
}

impl Column {
    pub(crate) const ALL: [Self; TOTALS] = [
        Self::CoinbaseSats,
        Self::CoinbaseCents,
        Self::FeeSats,
        Self::FeeCents,
        Self::EmptyBlocks,
        Self::Bip54LocktimeBlocks,
        Self::NonzeroLocktimeBlocks,
        Self::Under0p1SatVbTxs,
    ];
}

/// One block's value of each [`Column`].
pub type Totals = [u64; TOTALS];

pub(crate) const TOTALS: usize = Column::Under0p1SatVbTxs as usize + 1;
/// The amounts lead the columns; the rest are counts.
const AMOUNTS: usize = Column::FeeCents as usize + 1;

/// A pool's running totals through one of its blocks, as stored. Its counts of blocks or
/// transactions stay far below 2^32, so they are kept in 32 bits.
#[derive(Clone, Copy, Debug, Default, FromBytes, IntoBytes, Immutable, KnownLayout)]
#[repr(C)]
pub(crate) struct Running {
    amounts: [u64; AMOUNTS],
    counts: [u32; TOTALS - AMOUNTS],
}

impl Running {
    fn get(&self, slot: usize) -> u64 {
        match slot.checked_sub(AMOUNTS) {
            None => self.amounts[slot],
            Some(count) => u64::from(self.counts[count]),
        }
    }

    pub(crate) fn add(&mut self, block: Totals) {
        let (amounts, counts) = block.split_at(AMOUNTS);
        for (total, value) in self.amounts.iter_mut().zip(amounts) {
            *total += value;
        }
        for (total, value) in self.counts.iter_mut().zip(counts) {
            *total = u32::try_from(u64::from(*total) + value)
                .expect("a pool's running count fits 32 bits");
        }
    }
}

static NO_HEIGHTS: Pages<Height> = Pages::new();

/// One published state of every pool's blocks. A clone shares every pool's pages; the
/// compute stages one, updates it, and publishes it whole.
#[derive(Clone, Default)]
pub(crate) struct PoolSnapshot {
    by_pool: FxHashMap<PoolSlug, Arc<Pages<Height>>>,
    len: usize,
    version: Version,
}

type StoredTotals = <ZeroCopyVec<Height, Running> as ReadOnlyClone>::ReadOnly;
type TotalsReader = VecReader<Height, Running, ZeroCopyStrategy<Running>>;

struct Shared {
    snapshot: ArcSwap<PoolSnapshot>,
    totals: StoredTotals,
}

/// Every pool's blocks, in memory, and their running totals, in one stored column by block; all
/// per-pool series read them. Each read loads one immutable snapshot, so readers never wait for
/// the compute. Empty until the first compute of a run, which reads every block's pool.
#[derive(Clone)]
pub struct PoolHeights(Arc<Shared>);

impl PoolHeights {
    pub(crate) fn new(totals: &ZeroCopyVec<Height, Running>) -> Self {
        Self(Arc::new(Shared {
            snapshot: ArcSwap::default(),
            totals: totals.read_only_clone(),
        }))
    }

    /// The published snapshot, to update privately and then [`Self::publish`].
    pub(crate) fn stage(&self) -> PoolSnapshot {
        PoolSnapshot::clone(&self.0.snapshot.load())
    }

    /// A snapshot's blocks have their stored totals: a longer one is published after its rows are
    /// written, a cut one before its rows go (see [`PoolRead`]).
    pub(crate) fn publish(&self, snapshot: PoolSnapshot) {
        self.0.snapshot.store(Arc::new(snapshot));
    }

    /// Each block's number among its pool's, for the blocks from `first_height` mined by `slugs`.
    pub fn block_numbers(&self, slugs: &[PoolSlug], first_height: Height) -> Vec<u64> {
        let snapshot = self.0.snapshot.load();
        let first = first_height.to_usize();
        slugs
            .iter()
            .enumerate()
            .map(|(offset, slug)| {
                Self::cumulative_count(snapshot.heights(*slug), first + offset) as u64
            })
            .collect()
    }

    pub fn latest_heights(
        &self,
        slug: PoolSlug,
        through_height: Height,
        limit: usize,
    ) -> Vec<Height> {
        let snapshot = self.0.snapshot.load();
        let heights = snapshot.heights(slug);
        let end = Self::cumulative_count(heights, through_height.to_usize());
        let start = end.saturating_sub(limit);
        (start..end).rev().map(|i| heights[i]).collect()
    }

    fn cumulative_count(heights: &Pages<Height>, through_height: usize) -> usize {
        heights.partition_point(|height| height.to_usize() <= through_height)
    }
}

impl PoolSnapshot {
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    fn heights(&self, slug: PoolSlug) -> &Pages<Height> {
        self.by_pool.get(&slug).map_or(&NO_HEIGHTS, Arc::as_ref)
    }

    /// The pool's last block below `end`.
    pub(crate) fn last_before(&self, slug: PoolSlug, end: usize) -> Option<Height> {
        let heights = self.heights(slug);
        let position = heights.partition_point(|height| height.to_usize() < end);
        position.checked_sub(1).map(|last| heights[last])
    }

    /// Drops the blocks from `to` on, every block of another `version`, and says if there were any.
    pub(crate) fn cut(&mut self, version: Version, to: usize) -> bool {
        let to = if self.version == version { to } else { 0 };
        self.version = version;
        let cut = to < self.len;
        // Only a rewind sweeps every pool; an append touches the new blocks' pools alone.
        if cut {
            for heights in self.by_pool.values_mut() {
                let kept = heights.partition_point(|height| height.to_usize() < to);
                if kept < heights.len() {
                    Arc::make_mut(heights).truncate(kept);
                }
            }
            self.len = to;
        }
        cut
    }

    /// Adds the next block to its pool's.
    pub(crate) fn push(&mut self, slug: PoolSlug) {
        Arc::make_mut(self.by_pool.entry(slug).or_default()).push(Height::from(self.len));
        self.len += 1;
    }
}

/// One read's view: the totals' rows are taken first, which holds them in place, then the snapshot.
/// So the rows are those of the snapshot's blocks, but for blocks added between the two, which
/// `len` leaves out.
struct PoolRead {
    totals: Option<(usize, TotalsReader)>,
    snapshot: Guard<Arc<PoolSnapshot>>,
    slug: PoolSlug,
    len: usize,
}

impl PoolRead {
    fn heights(&self) -> &Pages<Height> {
        self.snapshot.heights(self.slug)
    }

    /// Asks for the rows behind these [`Self::total`]s together: a pool's lie among everyone's, so
    /// one by one each would wait for the disk after a start.
    fn prefetch(&self, positions: impl IntoIterator<Item = usize>) {
        if let Some((_, totals)) = &self.totals {
            let heights = self.heights();
            let lasts = positions.into_iter().filter_map(|position| position.checked_sub(1));
            totals.prefetch(lasts.map(|last| heights[last]));
        }
    }

    /// The total through the first `position` of the pool's blocks, or `position` without a column.
    fn total(&self, position: usize) -> u64 {
        match (&self.totals, position.checked_sub(1)) {
            (None, _) => position as u64,
            (Some(_), None) => 0,
            (Some((slot, totals)), Some(last)) => totals.get(self.heights()[last]).get(*slot),
        }
    }
}

/// A pool's running total of one column, or its number of blocks without one, lazily read from
/// `PoolHeights`.
#[derive(Clone)]
pub(crate) struct PoolCumulativeVec<T> {
    name: Arc<str>,
    slug: PoolSlug,
    column: Option<Column>,
    pool_heights: PoolHeights,
    value: PhantomData<fn() -> T>,
}

impl<T: VecValue + From<u64>> PoolCumulativeVec<T> {
    pub(crate) fn new(slug: PoolSlug, column: Option<Column>, pool_heights: &PoolHeights) -> Self {
        Self {
            name: format!("pool_{slug}_{column:?}_source").into(),
            slug,
            column,
            pool_heights: pool_heights.clone(),
            value: PhantomData,
        }
    }

    fn read(&self) -> PoolRead {
        let shared = &*self.pool_heights.0;
        let totals = self
            .column
            .map(|column| (column as usize, shared.totals.reader()));
        let snapshot = shared.snapshot.load();
        let len = totals
            .as_ref()
            .map_or(snapshot.len, |(_, totals)| snapshot.len.min(totals.stored_len()));
        PoolRead {
            totals,
            snapshot,
            slug: self.slug,
            len,
        }
    }

    fn for_each_value(&self, from: usize, to: usize, mut each: impl FnMut(T)) {
        let Ok(()) = self.try_for_each_value(from, to, |value| {
            each(value);
            Ok::<_, !>(())
        });
    }

    fn try_for_each_value<E>(
        &self,
        from: usize,
        to: usize,
        mut each: impl FnMut(T) -> Result<(), E>,
    ) -> Result<(), E> {
        let read = self.read();
        let to = to.min(read.len);
        if from >= to {
            return Ok(());
        }
        let heights = read.heights();
        let mut position = heights.partition_point(|height| height.to_usize() < from);
        let end = heights.partition_point(|height| height.to_usize() < to);
        read.prefetch(position..=end);
        let mut upcoming = heights.iter(position..end).peekable();
        let mut total = read.total(position);
        for height in from..to {
            // A pool has at most one block per height.
            if upcoming
                .next_if(|pool_height| pool_height.to_usize() == height)
                .is_some()
            {
                position += 1;
                total = read.total(position);
            }
            each(T::from(total))?;
        }
        Ok(())
    }
}

impl<T: VecValue + From<u64>> AnyVec for PoolCumulativeVec<T> {
    fn version(&self) -> Version {
        self.pool_heights.0.snapshot.load().version
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn len(&self) -> usize {
        self.pool_heights.0.snapshot.load().len
    }

    /// Each block's pool is fixed once mined: rows only change by a rollback.
    fn is_mutable(&self) -> bool {
        false
    }

    vecdb::any_vec_type_methods!(Height, T);
}

impl<T: VecValue + From<u64>> TypedVec for PoolCumulativeVec<T> {
    type I = Height;
    type T = T;
}

impl<T: VecValue + From<u64>> ReadableVec<Height, T> for PoolCumulativeVec<T> {
    vecdb::visitor_read_methods!(T, for_each_value, try_for_each_value);

    fn collect_one_at(&self, index: usize) -> Option<T> {
        let read = self.read();
        (index < read.len).then(|| {
            T::from(read.total(PoolHeights::cumulative_count(read.heights(), index)))
        })
    }

    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<T>) {
        let Some(&first) = indices.first() else {
            return;
        };
        let read = self.read();
        let heights = read.heights();
        let mut position = heights.partition_point(|height| height.to_usize() < first);
        // Lowest height not yet counted; a pool has at most one block per height, so at most
        // `index + 1 - next` of the following entries can be counted for `index`.
        let mut next = first;
        let mut positions = Vec::with_capacity(indices.len());
        for &index in indices {
            if index >= read.len {
                break;
            }
            let window = (index + 1)
                .saturating_sub(next)
                .min(heights.len() - position);
            position = heights.partition_point_in(position..position + window, |height| {
                height.to_usize() <= index
            });
            next = next.max(index + 1);
            positions.push(position);
        }
        read.prefetch(positions.iter().copied());
        out.extend(positions.into_iter().map(|position| T::from(read.total(position))));
    }
}

impl<T: VecValue + From<u64>> ReadOnlyClone for PoolCumulativeVec<T> {
    type ReadOnly = Self;

    fn read_only_clone(&self) -> Self {
        self.clone()
    }
}
