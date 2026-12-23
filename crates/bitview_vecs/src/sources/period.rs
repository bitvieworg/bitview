use std::{
    any::Any,
    collections::BTreeMap,
    marker::PhantomData,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use bitview_primitives::Day1;
use bitview_traversable::PeriodWord;
use bitview_error::Result;
use bitview_primitives::Version;
use schemars::JsonSchema;
use vecdb::{
    AnyStoredVec, AnyVec, Database, Formattable, Header, ImportableVec, PcoVec, PcoVecValue,
    ReadSnapshot, ReadableBoxedVec, ReadableCloneableVec, ReadableVec, Region,
    Stamp, StoredVec, TypedVec, VecIndex, WritableVec, read_scope,
};

type Closed<I, T> = PcoVec<I, T>;

/// One [`PeriodVec`]'s open period as its last compute left it: `(period, value)`.
type Staged<T> = Mutex<Option<(usize, T)>>;

/// The open period of every [`PeriodVec`] of one composition, each staged by its compute and
/// published with the lengths ([`OpenPeriods::snapshot`]): a reader takes the open period of the
/// publication it pinned, whatever was computed since.
#[derive(Default)]
pub struct OpenPeriods(Mutex<Vec<Arc<dyn Stage>>>);

/// A staged open period, its value type erased: the series hold different types.
trait Stage: Send + Sync {
    fn open_period(&self) -> Option<Box<dyn Any + Send + Sync>>;
}

impl<T: PcoVecValue> Stage for Staged<T> {
    fn open_period(&self) -> Option<Box<dyn Any + Send + Sync>> {
        let open = *self.lock().unwrap_or_else(PoisonError::into_inner);
        open.map(|open| Box::new(open) as _)
    }
}

/// Each [`PeriodVec`]'s open period at one publication, by slot: a `(period, value)`, typed as its
/// [`Stage`].
struct Published(Box<[Option<Box<dyn Any + Send + Sync>>]>);

impl OpenPeriods {
    fn register<T: PcoVecValue>(&self) -> (usize, Arc<Staged<T>>) {
        let staged = Arc::new(Staged::<T>::default());
        let mut stages = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        stages.push(staged.clone());
        (stages.len() - 1, staged)
    }

    /// The open periods staged now, for the publication of what was computed.
    pub fn snapshot(&self) -> ReadSnapshot {
        let stages = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::new(Published(stages.iter().map(|stage| stage.open_period()).collect()))
    }
}

/// A series with one value a period, the last period open: `W` says what its value is of the
/// period's blocks, up to the published tip for the open one.
///
/// Disk holds the closed periods, written once and never rewritten by an update: a reader pinned to
/// an earlier publication reads them while later updates append. The open one changes with every
/// block, so it is never written: its compute stages it ([`Self::push_period`]), the commit
/// publishes it with the lengths, and each reader takes its own publication's
/// ([`PeriodVecReader`]).
pub struct PeriodVec<I: VecIndex, T: PcoVecValue, W> {
    closed: Closed<I, T>,
    open: Arc<Staged<T>>,
    slot: usize,
    word: PhantomData<W>,
}

/// A [`PeriodVec`] by day.
pub type DayVec<T, W> = PeriodVec<Day1, T, W>;

impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> PeriodVec<I, T, W> {
    pub fn import(db: &Database, name: &str, version: Version, book: &OpenPeriods) -> Result<Self> {
        let (slot, open) = book.register();
        Ok(Self {
            closed: PcoVec::import(db, name, version)?,
            open,
            slot,
            word: PhantomData,
        })
    }

    /// Pushes the next period's `value`: a closed period, or the `open` one, the tip's, staged for
    /// the next publication. The open period comes last, after every closed one pushed.
    pub fn push_period(&mut self, value: T, open: bool) {
        if open {
            *self.staged() = Some((self.closed.len(), value));
        } else {
            self.closed.push(value);
        }
    }

    fn staged(&self) -> std::sync::MutexGuard<'_, Option<(usize, T)>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Drops the open period where the closed ones end at or before it.
    fn drop_open_from(&self, period: usize) {
        let mut staged = self.staged();
        if staged.is_some_and(|(open, _)| open >= period) {
            *staged = None;
        }
    }
}

impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> AnyVec for PeriodVec<I, T, W> {
    fn version(&self) -> Version {
        self.closed.version()
    }

    fn name(&self) -> &str {
        self.closed.name()
    }

    fn len(&self) -> usize {
        self.closed.len()
    }

    fn is_mutable(&self) -> bool {
        self.closed.is_mutable()
    }

    fn region_names(&self) -> Vec<String> {
        self.closed.region_names()
    }

    vecdb::any_vec_type_methods!(I, T);
}

impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> TypedVec for PeriodVec<I, T, W> {
    type I = I;
    type T = T;
}

impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> AnyStoredVec for PeriodVec<I, T, W> {
    fn db_path(&self) -> PathBuf {
        self.closed.db_path()
    }

    fn region(&self) -> &Region {
        self.closed.region()
    }

    fn header(&self) -> &Header {
        self.closed.header()
    }

    fn mut_header(&mut self) -> &mut Header {
        self.closed.mut_header()
    }

    fn saved_stamped_changes(&self) -> u16 {
        self.closed.saved_stamped_changes()
    }

    fn write(&mut self) -> vecdb::Result<bool> {
        self.closed.write()
    }

    fn db(&self) -> Database {
        self.closed.db()
    }

    fn real_stored_len(&self) -> usize {
        self.closed.real_stored_len()
    }

    fn stored_len(&self) -> usize {
        self.closed.stored_len()
    }

    fn any_save_changes(&self, stamp: Stamp) -> vecdb::Result<()> {
        self.closed.any_save_changes(stamp)
    }

    fn any_write_checkpoint(&mut self, stamp: Stamp) -> vecdb::Result<()> {
        self.closed.any_write_checkpoint(stamp)
    }

    fn any_remove_changes_above(&self, stamp: Stamp) -> vecdb::Result<()> {
        self.closed.any_remove_changes_above(stamp)
    }

    fn serialize_changes(&self) -> vecdb::Result<Vec<u8>> {
        self.closed.serialize_changes()
    }

    fn remove(self) -> vecdb::Result<()> {
        self.closed.remove()
    }

    fn any_truncate_if_needed_at(&mut self, index: usize) -> vecdb::Result<()> {
        self.truncate_if_needed_at(index)
    }

    fn any_reset(&mut self) -> vecdb::Result<()> {
        self.reset()
    }
}

impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> WritableVec<I, T> for PeriodVec<I, T, W> {
    /// A closed period.
    #[inline]
    fn push(&mut self, value: T) {
        self.closed.push(value);
    }

    #[inline]
    fn pushed(&self) -> &[T] {
        self.closed.pushed()
    }

    fn truncate_if_needed_at(&mut self, index: usize) -> vecdb::Result<()> {
        self.drop_open_from(index);
        self.closed.truncate_if_needed_at(index)
    }

    fn reset(&mut self) -> vecdb::Result<()> {
        self.drop_open_from(0);
        self.closed.reset()
    }

    fn reset_unsaved(&mut self) {
        self.closed.reset_unsaved();
    }

    fn is_dirty(&self) -> bool {
        self.closed.is_dirty()
    }

    fn rollback(&mut self) -> vecdb::Result<()> {
        self.closed.rollback()
    }

    fn find_rollback_files(&self) -> vecdb::Result<BTreeMap<Stamp, PathBuf>> {
        self.closed.find_rollback_files()
    }

    fn save_rollback_state(&mut self) {
        self.closed.save_rollback_state();
    }
}

/// The writer reads the closed periods alone.
impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> ReadableVec<I, T> for PeriodVec<I, T, W> {
    #[inline]
    fn cursor_chunk_size(&self) -> usize {
        self.closed.cursor_chunk_size()
    }

    #[inline]
    fn read_into_at(&self, from: usize, to: usize, buf: &mut Vec<T>) {
        self.closed.read_into_at(from, to, buf);
    }

    fn for_each_chunk_at(&self, from: usize, to: usize, f: &mut dyn FnMut(usize, &[T])) {
        self.closed.for_each_chunk_at(from, to, f);
    }

    fn for_each_range_dyn_at(&self, from: usize, to: usize, f: &mut dyn FnMut(T)) {
        self.closed.for_each_range_dyn_at(from, to, f);
    }

    #[inline]
    fn try_fold_range_at<B, E, F: FnMut(B, T) -> std::result::Result<B, E>>(
        &self,
        from: usize,
        to: usize,
        init: B,
        f: F,
    ) -> std::result::Result<B, E> {
        self.closed.try_fold_range_at(from, to, init, f)
    }

    #[inline]
    fn collect_one_at(&self, index: usize) -> Option<T> {
        self.closed.collect_one_at(index)
    }

    #[inline]
    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<T>) {
        self.closed.read_sorted_into_at(indices, out);
    }
}

impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> ReadableCloneableVec<I, T> for PeriodVec<I, T, W> {
    fn read_only_boxed_clone(&self) -> ReadableBoxedVec<I, T> {
        StoredVec::read_only_clone(self).into_read_only_boxed()
    }
}

impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> StoredVec for PeriodVec<I, T, W> {
    type ReadOnly = PeriodVecReader<I, T, W>;

    fn read_only_clone(&self) -> PeriodVecReader<I, T, W> {
        PeriodVecReader {
            closed: StoredVec::read_only_clone(&self.closed),
            slot: self.slot,
            word: PhantomData,
        }
    }
}

/// Reads a [`PeriodVec`] as the publication this thread's [`vecdb::ReadScope`] pins: its closed
/// periods, then its open one. Outside a scope, the closed periods alone.
#[derive(Clone)]
pub struct PeriodVecReader<I: VecIndex, T: PcoVecValue, W> {
    closed: <Closed<I, T> as StoredVec>::ReadOnly,
    slot: usize,
    word: PhantomData<W>,
}

impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> PeriodVecReader<I, T, W> {
    /// What this read sees: the closed periods below the first value, then the open period's value
    /// where its publication has one. A lowered publication (a rollback rewriting the periods past
    /// its tip's) has none and shows the periods before its tip's.
    fn view(&self) -> (usize, Option<T>) {
        let closed = self.closed.len();
        // Copied out of the scope's borrow before any read.
        let (bound, open) = read_scope(self.index_type_name(), |bound, snapshot| {
            (bound, snapshot.map(|snapshot| self.open_period(snapshot, bound)))
        });
        match (bound, open) {
            (None, _) => (closed, None),
            (Some(0), _) => (0, None),
            (Some(bound), Some(Some((period, value)))) if period < bound => {
                debug_assert!(
                    period <= closed,
                    "{}: open period {period} past the closed ones",
                    self.name()
                );
                (period.min(closed), Some(value))
            }
            (Some(bound), _) => (closed.min(bound - 1), None),
        }
    }

    /// This vector's open period in a publication whose bound is `bound`: one for each available
    /// series (a bound above 0), its tip's period.
    fn open_period(&self, snapshot: &ReadSnapshot, bound: Option<usize>) -> Option<(usize, T)> {
        let open = snapshot
            .downcast_ref::<Published>()
            .and_then(|published| published.0.get(self.slot)?.as_ref())
            .and_then(|open| open.downcast_ref::<(usize, T)>())
            .copied();
        debug_assert!(
            bound.is_none_or(|bound| {
                bound == 0 || open.is_some_and(|(period, _)| period + 1 == bound)
            }),
            "{}: the publication's open period {:?} isn't its tip's, bound {bound:?}",
            self.name(),
            open.map(|(period, _)| period),
        );
        open
    }
}

impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> AnyVec for PeriodVecReader<I, T, W> {
    fn version(&self) -> Version {
        self.closed.version()
    }

    fn name(&self) -> &str {
        self.closed.name()
    }

    fn len(&self) -> usize {
        let (closed, open) = self.view();
        closed + usize::from(open.is_some())
    }

    /// Closed periods never change, and no settled range reaches the open one.
    fn is_mutable(&self) -> bool {
        self.closed.is_mutable()
    }

    fn region_names(&self) -> Vec<String> {
        self.closed.region_names()
    }

    vecdb::any_vec_type_methods!(I, T);
}

impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> TypedVec for PeriodVecReader<I, T, W> {
    type I = I;
    type T = T;
}

/// Each read takes `[from, to)` of the closed periods, then the open one where it reaches it.
/// `read_cached_into_at` keeps its default: a cache of the closed vector doesn't know a pin's open
/// period.
impl<I: VecIndex, T: PcoVecValue, W: PeriodWord> ReadableVec<I, T> for PeriodVecReader<I, T, W> {
    #[inline]
    fn cursor_chunk_size(&self) -> usize {
        self.closed.cursor_chunk_size()
    }

    fn read_into_at(&self, from: usize, to: usize, buf: &mut Vec<T>) {
        let (closed, open) = self.view();
        self.closed.read_into_at(from, to.min(closed), buf);
        if let Some(open) = open
            && from <= closed
            && to > closed
        {
            buf.push(open);
        }
    }

    fn for_each_chunk_at(&self, from: usize, to: usize, f: &mut dyn FnMut(usize, &[T])) {
        let (closed, open) = self.view();
        self.closed.for_each_chunk_at(from, to.min(closed), f);
        if let Some(open) = open
            && from <= closed
            && to > closed
        {
            f(closed, &[open]);
        }
    }

    fn for_each_range_dyn_at(&self, from: usize, to: usize, f: &mut dyn FnMut(T)) {
        let (closed, open) = self.view();
        self.closed.for_each_range_dyn_at(from, to.min(closed), f);
        if let Some(open) = open
            && from <= closed
            && to > closed
        {
            f(open);
        }
    }

    #[inline]
    fn try_fold_range_at<B, E, F: FnMut(B, T) -> std::result::Result<B, E>>(
        &self,
        from: usize,
        to: usize,
        init: B,
        mut f: F,
    ) -> std::result::Result<B, E> {
        let (closed, open) = self.view();
        let acc = self.closed.try_fold_range_at(from, to.min(closed), init, &mut f)?;
        match open {
            Some(open) if from <= closed && to > closed => f(acc, open),
            _ => Ok(acc),
        }
    }

    fn collect_one_at(&self, index: usize) -> Option<T> {
        let (closed, open) = self.view();
        if index < closed {
            self.closed.collect_one_at(index)
        } else {
            open.filter(|_| index == closed)
        }
    }

    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<T>) {
        let (closed, open) = self.view();
        let below = indices.partition_point(|&index| index < closed);
        self.closed.read_sorted_into_at(&indices[..below], out);
        // The output stops at the first index past the rows.
        if let Some(open) = open {
            out.extend(indices[below..].iter().map_while(|&index| (index == closed).then_some(open)));
        }
    }
}

bitview_traversable::leaf!(stored period W [I, T, W] PeriodVec<I, T, W> where
    I: VecIndex,
    T: PcoVecValue + Formattable + JsonSchema,
    W: PeriodWord,
);

bitview_traversable::leaf!(period W [I, T, W] PeriodVecReader<I, T, W> where
    I: VecIndex,
    T: PcoVecValue + Formattable + JsonSchema,
    W: PeriodWord,
);
