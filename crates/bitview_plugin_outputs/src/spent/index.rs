use std::{
    fs, io,
    iter::repeat_n,
    mem,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use arc_swap::ArcSwap;
use bitview_compute::undo_tail_start;
use bitview_plugin_indexer::Indexer;
use bitview_primitives::{Index40, TxInIndex, TxOutIndex};
use bitview_traversable::{Traversable, TreeNode};
use brk_error::{Error, Result};
use brk_exit::Exit;
use brk_types::Height;
use parking_lot::RwLock;
use rustc_hash::FxHashMap;
use tracing::info;
use vecdb::{
    AnyExportableVec, AnyStoredVec, AnyVec, Budgeted, Bytes, BytesVec, Database, ImportOptions,
    ImportableVec, MutableVec, PcoVec, PrintableIndex, READ_CHUNK_SIZE, ReadOnlyClone, ReadableVec,
    Ro, Rw, Stamp, StorageMode, TypedVec, VecIndex, Version, WritableVec, read_batches,
    visible_len,
};

pub(super) type BaseSpends = PcoVec<TxOutIndex, i64, Budgeted>;
pub(super) type TailSpends = MutableVec<BytesVec<TxOutIndex, Index40<TxInIndex>>>;
type LateSpendsVec = BytesVec<usize, LateSpend>;
type LateMap = Arc<RwLock<FxHashMap<u64, Index40<TxInIndex>>>>;

/// Sentinel in `base` for an output that was still unspent when `base` was frozen.
pub(super) const BASE_UNSPENT: i64 = i64::MIN;

/// Rows merged per chunk while linear-merging a new `base` generation (~8 MiB per buffer).
const REFREEZE_CHUNK: usize = 1 << 20;

/// Encodes a spend for `base` relative to the linear trend `7/8 * txout` so intra-chunk
/// same-block spends cluster tightly around a small constant offset for PCO binning.
pub(super) fn encode_base(txout: usize, txin: TxInIndex) -> i64 {
    if txin == TxInIndex::UNSPENT {
        BASE_UNSPENT
    } else {
        let expected = (txout - (txout >> 3)) as i64;
        txin.to_usize() as i64 - expected
    }
}

/// Decodes a non-sentinel `base` entry back to its exact `Index40<TxInIndex>`.
fn decode_base(txout: usize, raw: i64) -> Index40<TxInIndex> {
    debug_assert_ne!(raw, BASE_UNSPENT);
    let expected = (txout - (txout >> 3)) as i64;
    Index40::new(TxInIndex::new((raw + expected) as u64))
}

fn resolve_base(
    txout: usize,
    raw: i64,
    late: &FxHashMap<u64, Index40<TxInIndex>>,
) -> Index40<TxInIndex> {
    if raw != BASE_UNSPENT {
        decode_base(txout, raw)
    } else {
        late.get(&(txout as u64))
            .copied()
            .unwrap_or_else(|| Index40::new(TxInIndex::UNSPENT))
    }
}

fn publish_with_limit(stored: Index40<TxInIndex>, limit: usize) -> Option<TxInIndex> {
    let spend = stored.get();
    (spend.to_usize() < limit).then_some(spend)
}

fn visible_txin_limit() -> usize {
    visible_len(<TxInIndex as PrintableIndex>::to_string(), usize::MAX)
}

fn gen_dir_name(generation: u64) -> String {
    format!("gen_{generation}")
}

fn read_active_generation(spends_dir: &Path) -> Result<u64> {
    match fs::read_to_string(spends_dir.join("active")) {
        Ok(text) => text
            .trim()
            .parse::<u64>()
            .map_err(|_| Error::InvalidData("Invalid spending index active generation")),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(err) => Err(err.into()),
    }
}

fn write_active_generation(spends_dir: &Path, generation: u64) -> Result<()> {
    let tmp = spends_dir.join("active.tmp");
    let active = spends_dir.join("active");
    fs::write(&tmp, generation.to_string())?;
    fs::rename(&tmp, &active)?;
    Ok(())
}

fn sweep_stale_generations(spends_dir: &Path, active_name: &str) -> Result<()> {
    for entry in fs::read_dir(spends_dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if name == "active.tmp" {
            let _ = fs::remove_file(entry.path());
        } else if name.starts_with("gen_") && name != active_name {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
    Ok(())
}

/// Generation directory guard: when marked retired (or abandoned on error), removes the
/// directory once the last reader and writer handles pointing at it have dropped.
struct GenDir {
    path: PathBuf,
    remove_on_drop: AtomicBool,
}

impl GenDir {
    fn new(path: PathBuf, remove_on_drop: bool) -> Arc<Self> {
        Arc::new(Self {
            path,
            remove_on_drop: AtomicBool::new(remove_on_drop),
        })
    }

    fn set_remove_on_drop(&self, remove: bool) {
        self.remove_on_drop.store(remove, Ordering::Relaxed);
    }
}

impl Drop for GenDir {
    fn drop(&mut self) {
        if self.remove_on_drop.load(Ordering::Relaxed) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

/// Append-only record of a spend targeting an output inside the frozen PCO `base`:
/// 5-byte little-endian `TxOutIndex` followed by 5-byte little-endian `TxInIndex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Bytes)]
#[repr(transparent)]
pub(super) struct LateSpend([u8; 10]);

impl LateSpend {
    pub(super) fn new(txout: TxOutIndex, txin: Index40<TxInIndex>) -> Self {
        let [a0, a1, a2, a3, a4] = Index40::new(txout).to_bytes();
        let [b0, b1, b2, b3, b4] = txin.to_bytes();
        Self([a0, a1, a2, a3, a4, b0, b1, b2, b3, b4])
    }

    pub(super) fn txout(&self) -> TxOutIndex {
        Index40::<TxOutIndex>::from_bytes(&self.0[..5])
            .expect("LateSpend txout slice is 5 bytes")
            .get()
    }

    pub(super) fn txin(&self) -> Index40<TxInIndex> {
        Index40::<TxInIndex>::from_bytes(&self.0[5..])
            .expect("LateSpend txin slice is 5 bytes")
    }
}

/// Immutable read handle to one active generation of [`SpendingIndex`], swapped atomically on
/// refreeze so in-flight readers finish on their pinned generation without interruption.
struct SpendsSnapshot {
    base: <BaseSpends as ReadOnlyClone>::ReadOnly,
    tail: <TailSpends as ReadOnlyClone>::ReadOnly,
    late_map: LateMap,
    // Declared after `base`/`tail` and before `_gen_dir` so rawdb regions always have a live
    // database handle for cache-miss reads and drop before `GenDir` removes a retired directory.
    _db: Database,
    _gen_dir: Arc<GenDir>,
}

struct SpendingWriter {
    spends_dir: PathBuf,
    version: Version,
    generation: u64,
    base: BaseSpends,
    tail: TailSpends,
    late_spends: LateSpendsVec,
    late_map: LateMap,
    db: Database,
    // Declared last so vecs and database handles drop before `GenDir` removes a retired dir.
    gen_dir: Arc<GenDir>,
}

impl SpendingWriter {
    fn open(
        spends_dir: PathBuf,
        generation: u64,
        version: Version,
        remove_on_drop: bool,
        compact: bool,
    ) -> Result<Self> {
        let gen_path = spends_dir.join(gen_dir_name(generation));
        let gen_dir = GenDir::new(gen_path.clone(), remove_on_drop);
        let db = Database::open(&gen_path)?;
        let base = BaseSpends::import_with(ImportOptions::new(&db, "txin_index_base", version))?;
        let tail = TailSpends::import_with(
            ImportOptions::new(&db, "txin_index_tail", version).with_saved_stamped_changes(10),
        )?;
        let late_spends =
            LateSpendsVec::import_with(ImportOptions::new(&db, "txin_index_late", version))?;
        if compact {
            db.retain_accessed_regions()?;
            db.compact()?;
        }

        let mut map = FxHashMap::with_capacity_and_hasher(late_spends.len(), Default::default());
        late_spends.for_each_range_at(0, late_spends.len(), |entry| {
            map.insert(entry.txout().to_usize() as u64, entry.txin());
        });
        let late_map = Arc::new(RwLock::new(map));
        Ok(Self {
            spends_dir,
            version,
            generation,
            base,
            tail,
            late_spends,
            late_map,
            db,
            gen_dir,
        })
    }

    fn snapshot(&self) -> SpendsSnapshot {
        SpendsSnapshot {
            base: self.base.read_only_clone(),
            tail: self.tail.read_only_clone(),
            late_map: self.late_map.clone(),
            _db: self.db.clone(),
            _gen_dir: self.gen_dir.clone(),
        }
    }
}

/// Frozen PCO `base` prefix + mutable `tail` suffix + append-only `late_spends` overlay for
/// outputs in `base` spent after the bootstrap freeze point.
pub struct SpendingIndex<M: StorageMode = Rw> {
    shared: Arc<ArcSwap<SpendsSnapshot>>,
    writer: M::WriteOnly<SpendingWriter>,
    view: SpendingIndexView,
}

/// Cursor-backed reader for [`SpendingIndex`], decoding each 1,024-output `base` PCO page at
/// most once across sequential or clustered queries. Only acquires `late_map` on the ~4.5% of
/// outputs unspent at freeze time, and pins its generation snapshot for the reader's lifetime.
pub struct SpendsReader {
    snap: Arc<SpendsSnapshot>,
    base_len: usize,
    chunk_size: usize,
    buf_start: usize,
    buf: Vec<i64>,
}

impl SpendsReader {
    pub fn try_get_at(&mut self, index: usize) -> Option<Index40<TxInIndex>> {
        if index < self.base_len {
            let raw = self.base_at(index)?;
            if raw != BASE_UNSPENT {
                Some(decode_base(index, raw))
            } else {
                Some(
                    self.snap
                        .late_map
                        .read()
                        .get(&(index as u64))
                        .copied()
                        .unwrap_or_else(|| Index40::new(TxInIndex::UNSPENT)),
                )
            }
        } else {
            self.snap.tail.collect_one_at(index - self.base_len)
        }
    }

    fn base_at(&mut self, index: usize) -> Option<i64> {
        let buf_end = self.buf_start + self.buf.len();
        if index < self.buf_start || index >= buf_end {
            self.buf.clear();
            let aligned = (index / self.chunk_size) * self.chunk_size;
            let end = (aligned + self.chunk_size).min(self.base_len);
            self.buf_start = aligned;
            self.snap.base.read_into_at(aligned, end, &mut self.buf);
        }
        self.buf.get(index - self.buf_start).copied()
    }
}

impl SpendingIndex<Rw> {
    pub(super) fn import(db: &Database, version: Version) -> Result<Self> {
        // THREE: frozen PCO base + mutable tail + append-only late-spend overlay.
        let v = version + Version::new(3);
        let spends_dir = db.path().join("spends");
        fs::create_dir_all(&spends_dir)?;
        let generation = read_active_generation(&spends_dir)?;
        sweep_stale_generations(&spends_dir, &gen_dir_name(generation))?;

        let writer = SpendingWriter::open(spends_dir, generation, v, false, true)?;
        let shared = Arc::new(ArcSwap::from_pointee(writer.snapshot()));
        let view = SpendingIndexView {
            name: Arc::from("spending_txin_index"),
            shared: shared.clone(),
        };
        Ok(Self {
            shared,
            writer,
            view,
        })
    }

    pub(super) fn db_path(&self) -> PathBuf {
        self.writer.base.db_path()
    }

    pub(super) fn base_stamp(&self) -> Stamp {
        self.writer.base.stamp()
    }

    pub(super) fn stamp(&self) -> Stamp {
        self.writer.tail.stamp().max(self.writer.base.stamp())
    }

    pub(super) fn late_spends_len(&self) -> usize {
        self.writer.late_spends.len()
    }

    pub(super) fn is_bootstrap_incomplete(&self) -> bool {
        self.writer.base.stamp() == Stamp::default() && !self.writer.base.is_empty()
    }

    pub(super) fn validate_computed_version_or_reset(&mut self, dep_version: Version) -> Result<()> {
        self.writer
            .base
            .validate_computed_version_or_reset(dep_version)?;
        self.writer
            .tail
            .validate_computed_version_or_reset(dep_version)?;
        self.writer
            .late_spends
            .validate_computed_version_or_reset(dep_version)?;
        if self.writer.late_spends.is_empty() {
            self.writer.late_map.write().clear();
        }
        Ok(())
    }

    pub(super) fn reset(&mut self) -> Result<()> {
        self.writer.base.reset()?;
        self.writer.tail.reset()?;
        self.writer.late_spends.reset()?;
        self.writer.late_map.write().clear();
        Ok(())
    }

    pub(super) fn flush_base(&mut self) -> Result<()> {
        self.writer.base.flush()?;
        Ok(())
    }

    pub(super) fn extend_base(&mut self, values: impl IntoIterator<Item = i64>) {
        for v in values {
            self.writer.base.push(v);
        }
    }

    pub(super) fn finish_base(&mut self, stamp: Stamp) -> Result<()> {
        self.writer
            .base
            .stamped_write_maybe_with_changes(stamp, false)?;
        self.writer.base.flush()?;
        self.writer
            .tail
            .stamped_write_maybe_with_changes(stamp, false)?;
        self.writer.tail.flush()?;
        Ok(())
    }

    pub(super) fn tail_rollback_landing(&self, starting_stamp: Stamp) -> Result<Option<Stamp>> {
        Ok(self.writer.tail.rollback_landing(starting_stamp)?)
    }

    pub(super) fn rollback_before(
        &mut self,
        starting_stamp: Stamp,
        landing_txin: TxInIndex,
    ) -> Result<Stamp> {
        let landed = self.writer.tail.rollback_before(starting_stamp)?;
        self.writer.tail.flush()?;
        self.truncate_late_at(landing_txin)?;
        Ok(landed)
    }

    pub(super) fn truncate_tail_if_needed(&mut self, min_txout_index: usize) -> Result<()> {
        let base_len = self.writer.base.len();
        debug_assert!(min_txout_index >= base_len);
        self.writer
            .tail
            .truncate_if_needed(TxOutIndex::from(min_txout_index - base_len))?;
        Ok(())
    }

    pub(super) fn truncate_late_at(&mut self, limit_txin: TxInIndex) -> Result<()> {
        let len = self.writer.late_spends.len();
        if len == 0 {
            return Ok(());
        }
        let mut lo = 0;
        let mut hi = len;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self
                .writer
                .late_spends
                .collect_one_at(mid)
                .expect("mid in bounds")
                .txin()
                .get()
                < limit_txin
            {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo < len {
            let removed = self.writer.late_spends.collect_range_at(lo, len);
            let mut map = self.writer.late_map.write();
            for entry in removed {
                map.remove(&(entry.txout().to_usize() as u64));
            }
            drop(map);
            self.writer.late_spends.truncate_if_needed(lo)?;
            self.writer.late_spends.flush()?;
        }
        Ok(())
    }

    pub(super) fn extend_tail(&mut self, values: impl IntoIterator<Item = Index40<TxInIndex>>) {
        self.writer.tail.extend(values);
    }

    pub(super) fn tail_stored_len(&self) -> usize {
        self.writer.tail.stored_len()
    }

    pub(super) fn tail_pushed_mut(&mut self) -> &mut [Index40<TxInIndex>] {
        self.writer.tail.pushed_mut()
    }

    pub(super) fn commit_chunk(
        &mut self,
        late_updates: &[LateSpend],
        stored_tail_updates: Vec<(TxOutIndex, Index40<TxInIndex>)>,
        stamp: Stamp,
        with_changes: bool,
    ) -> Result<()> {
        if !late_updates.is_empty() {
            for &entry in late_updates {
                self.writer.late_spends.push(entry);
            }
            self.writer.late_spends.flush()?;
        }
        if with_changes {
            self.writer
                .tail
                .update_many_with_previous(stored_tail_updates, Index40::new(TxInIndex::UNSPENT))?;
        } else {
            self.writer.tail.update_many(stored_tail_updates)?;
        }
        self.writer
            .tail
            .stamped_write_maybe_with_changes(stamp, with_changes)?;
        self.writer.tail.flush()?;
        if !late_updates.is_empty() {
            let mut map = self.writer.late_map.write();
            for entry in late_updates {
                map.insert(entry.txout().to_usize() as u64, entry.txin());
            }
        }
        Ok(())
    }

    /// Stages tip spends into memory (`late_map` + `tail` pending overlay) so read-only clones
    /// see them immediately (bounded by publication until commit) and `write_published` persists
    /// them after publish.
    pub(super) fn stage_tip_chunk(
        &mut self,
        late_updates: &[LateSpend],
        stored_tail_updates: Vec<(TxOutIndex, Index40<TxInIndex>)>,
    ) -> Result<()> {
        if !late_updates.is_empty() {
            for &entry in late_updates {
                self.writer.late_spends.push(entry);
            }
            let mut map = self.writer.late_map.write();
            for entry in late_updates {
                map.insert(entry.txout().to_usize() as u64, entry.txin());
            }
        }
        self.writer
            .tail
            .update_many_with_previous(stored_tail_updates, Index40::new(TxInIndex::UNSPENT))?;
        self.writer.tail.publish_pending()?;
        Ok(())
    }

    /// Persists the tip spends staged by [`Self::stage_tip_chunk`], after the update has published.
    pub(super) fn write_published(&mut self, stamp: Stamp) -> Result<()> {
        self.writer.late_spends.flush()?;
        self.writer.tail.stamped_write_with_changes(stamp)?;
        self.writer.tail.flush()?;
        Ok(())
    }

    /// Rebuilds the frozen `base` + undo `tail` into a fresh generation beside the live one via
    /// one linear merge of `old_base + late_map + old_tail`, then swaps atomically under
    /// `exit.lock()`. Visible values never change, so live HTTP readers see zero 503s.
    pub(super) fn refreeze(
        &mut self,
        indexer: &Indexer,
        dep_version: Version,
        synced_height: usize,
        exit: &Exit,
    ) -> Result<()> {
        let old_base_len = self.writer.base.len();
        let total_len = old_base_len + self.writer.tail.len();
        let old_base_height = Height::from(self.writer.base.stamp()).to_usize();
        let freeze_height = undo_tail_start(&(0..synced_height)).max(old_base_height);

        let end = indexer.vecs().blocks.blockhash.len();
        let total_outputs = indexer.vecs().outputs.value.len();
        let first_txout_vec = &indexer.vecs().outputs.first_txout_index;
        let first_txin_vec = &indexer.vecs().inputs.first_txin_index;
        let inputs = &*indexer.vecs().inputs.txout_index;

        let txout_at = |h: usize| -> usize {
            if h == end {
                total_outputs
            } else {
                first_txout_vec
                    .collect_one_at(h)
                    .map(VecIndex::to_usize)
                    .unwrap_or(total_outputs)
            }
        };
        let txin_at = |h: usize| -> usize {
            if h == end {
                inputs.len()
            } else {
                first_txin_vec
                    .collect_one_at(h)
                    .map(VecIndex::to_usize)
                    .unwrap_or(inputs.len())
            }
        };

        let freeze_txout = txout_at(freeze_height);
        let freeze_txin = TxInIndex::from(txin_at(freeze_height));
        debug_assert!(
            freeze_txout >= old_base_len && freeze_txout <= total_len,
            "refreeze boundary {freeze_txout} outside [{old_base_len}, {total_len}]"
        );
        debug_assert_eq!(
            txout_at(synced_height),
            total_len,
            "synced_height {synced_height} disagrees with spending_txin_index length {total_len}"
        );

        info!(
            "Refreezing spent outputs ({} late spends exceed {})",
            self.writer.late_spends.len(),
            super::bootstrap::MAX_LATE_SPENDS
        );

        let next_gen = self.writer.generation + 1;
        let next_path = self.writer.spends_dir.join(gen_dir_name(next_gen));
        // Starts with `remove_on_drop = true`: any error before the atomic rename removes the
        // staging directory automatically while leaving the live generation untouched.
        let mut next = {
            let _lock = exit.lock();
            if next_path.exists() {
                fs::remove_dir_all(&next_path)?;
            }
            let mut next = SpendingWriter::open(
                self.writer.spends_dir.clone(),
                next_gen,
                self.writer.version,
                true,
                false,
            )?;
            next.base.validate_computed_version_or_reset(dep_version)?;
            next.tail.validate_computed_version_or_reset(dep_version)?;
            next.late_spends
                .validate_computed_version_or_reset(dep_version)?;
            next
        };

        let mut raw_base = Vec::with_capacity(REFREEZE_CHUNK);
        let mut raw_tail = Vec::with_capacity(REFREEZE_CHUNK);
        let mut encoded = Vec::with_capacity(REFREEZE_CHUNK);
        let mut flushed = 0usize;

        // Phase 1a: stream old `base` [0..old_base_len), folding in `late_map` spends < freeze_txin.
        let mut at = 0usize;
        while at < old_base_len {
            exit.park_if_shutting_down();
            let chunk_end = (at + REFREEZE_CHUNK).min(old_base_len);
            raw_base.clear();
            self.writer.base.read_into_at(at, chunk_end, &mut raw_base);
            encoded.clear();
            {
                let late = self.writer.late_map.read();
                for (offset, &raw) in raw_base.iter().enumerate() {
                    let txout = at + offset;
                    let val = if raw != BASE_UNSPENT {
                        raw
                    } else if let Some(txin) = late.get(&(txout as u64)).copied() {
                        let txin = txin.get();
                        if txin < freeze_txin {
                            encode_base(txout, txin)
                        } else {
                            BASE_UNSPENT
                        }
                    } else {
                        BASE_UNSPENT
                    };
                    encoded.push(val);
                }
            }
            for &v in &encoded {
                next.base.push(v);
            }
            at = chunk_end;
            if at - flushed >= super::bootstrap::RANGE_LEN {
                let _lock = exit.lock();
                next.base.flush()?;
                flushed = at;
            }
        }

        // Phase 1b: stream old `tail` [old_base_len..freeze_txout), baking spends < freeze_txin.
        while at < freeze_txout {
            exit.park_if_shutting_down();
            let chunk_end = (at + REFREEZE_CHUNK).min(freeze_txout);
            raw_tail.clear();
            self.writer
                .tail
                .read_into_at(at - old_base_len, chunk_end - old_base_len, &mut raw_tail);
            encoded.clear();
            for (offset, &stored) in raw_tail.iter().enumerate() {
                let txout = at + offset;
                let txin = stored.get();
                let val = if txin != TxInIndex::UNSPENT && txin < freeze_txin {
                    encode_base(txout, txin)
                } else {
                    BASE_UNSPENT
                };
                encoded.push(val);
            }
            for &v in &encoded {
                next.base.push(v);
            }
            at = chunk_end;
            if at - flushed >= super::bootstrap::RANGE_LEN {
                let _lock = exit.lock();
                next.base.flush()?;
                flushed = at;
            }
        }

        let freeze_stamp = Stamp::from(Height::from(freeze_height));
        {
            let _lock = exit.lock();
            next.base
                .stamped_write_maybe_with_changes(freeze_stamp, false)?;
            next.base.flush()?;
            next.tail
                .stamped_write_maybe_with_changes(freeze_stamp, false)?;
            next.tail.flush()?;
        }

        // Phase 2: replay the undo-tail blocks [freeze_height..synced_height) so all saved
        // stamped changes for reorg rollback stay intact in the new generation.
        let mut next_late_map = FxHashMap::default();
        let mut tail_len = 0usize;
        for h in freeze_height..synced_height {
            exit.park_if_shutting_down();
            let block_txout_end = txout_at(h + 1);
            let target_tail_len = block_txout_end - freeze_txout;
            next.tail.extend(repeat_n(
                Index40::new(TxInIndex::UNSPENT),
                target_tail_len - tail_len,
            ));
            tail_len = target_tail_len;

            let block_txin_start = txin_at(h);
            let block_txin_end = txin_at(h + 1);
            let tail_stored_len = next.tail.stored_len();
            let tail_pushed = next.tail.pushed_mut();
            let mut stored_tail_updates = Vec::new();
            let mut j = block_txin_start;
            inputs.for_each_range_at(block_txin_start, block_txin_end, |txout_index: TxOutIndex| {
                if !txout_index.is_coinbase() {
                    let txin_index = Index40::new(TxInIndex::from(j));
                    let index = txout_index.to_usize();
                    if index < freeze_txout {
                        next.late_spends.push(LateSpend::new(txout_index, txin_index));
                        next_late_map.insert(index as u64, txin_index);
                    } else {
                        let local = index - freeze_txout;
                        if local < tail_stored_len {
                            stored_tail_updates.push((TxOutIndex::from(local), txin_index));
                        } else {
                            tail_pushed[local - tail_stored_len] = txin_index;
                        }
                    }
                }
                j += 1;
            });
            stored_tail_updates.sort_unstable_by_key(|(txout_index, _)| *txout_index);
            let with_changes = h + 1 > 1;
            {
                let _lock = exit.lock();
                if with_changes {
                    next.tail.update_many_with_previous(
                        stored_tail_updates,
                        Index40::new(TxInIndex::UNSPENT),
                    )?;
                } else {
                    next.tail.update_many(stored_tail_updates)?;
                }
                next.tail.stamped_write_maybe_with_changes(
                    Stamp::from(Height::from(h + 1)),
                    with_changes,
                )?;
                next.tail.flush()?;
            }
        }
        {
            let _lock = exit.lock();
            next.late_spends.flush()?;
        }
        next.late_map = Arc::new(RwLock::new(next_late_map));
        let new_late_len = next.late_spends.len();

        // Phase 3: atomically switch the durable generation pointer and live reader snapshot.
        let old = {
            let _lock = exit.lock();
            write_active_generation(&self.writer.spends_dir, next_gen)?;
            next.gen_dir.set_remove_on_drop(false);
            let next_snap = Arc::new(next.snapshot());
            self.shared.store(next_snap);
            let old = mem::replace(&mut self.writer, next);
            old.gen_dir.set_remove_on_drop(true);
            old
        };
        drop(old);

        info!(
            "Refroze spent outputs to height {} ({} base, {} tail, {} late)",
            freeze_height, freeze_txout, tail_len, new_late_len
        );
        Ok(())
    }
}

impl<M: StorageMode> SpendingIndex<M> {
    pub fn base_len(&self) -> usize {
        self.shared.load().base.len()
    }

    pub fn len(&self) -> usize {
        let snap = self.shared.load();
        snap.base.len() + snap.tail.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn view(&self) -> &SpendingIndexView {
        &self.view
    }

    pub fn reader(&self) -> SpendsReader {
        let snap = self.shared.load_full();
        let base_len = snap.base.len();
        let chunk_size = snap.base.cursor_chunk_size().max(1);
        SpendsReader {
            snap,
            base_len,
            chunk_size,
            buf_start: 0,
            buf: Vec::new(),
        }
    }

    /// Collects raw stored `Index40<TxInIndex>` values across `[from, to)`.
    pub fn collect_range_at(&self, from: usize, to: usize) -> Vec<Index40<TxInIndex>> {
        let snap = self.shared.load();
        let base_len = snap.base.len();
        let end = to.min(base_len + snap.tail.len());
        if from >= end {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(end - from);
        if from < base_len {
            let mid = end.min(base_len);
            let mut raw = Vec::with_capacity(mid - from);
            snap.base.read_into_at(from, mid, &mut raw);
            let late = snap.late_map.read();
            for (offset, &val) in raw.iter().enumerate() {
                out.push(resolve_base(from + offset, val, &late));
            }
        }
        if end > base_len {
            let tail_from = from.saturating_sub(base_len);
            let tail_to = end - base_len;
            snap.tail.read_into_at(tail_from, tail_to, &mut out);
        }
        out
    }
}

impl Traversable for SpendingIndex<Rw> {
    fn to_tree_node(&self) -> TreeNode {
        self.view.to_tree_node()
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.view.iter_any_exportable()
    }

    fn iter_any_visible(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.view.iter_any_visible()
    }

    fn iter_any_stored_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStoredVec> {
        [
            &mut self.writer.base as &mut dyn AnyStoredVec,
            &mut self.writer.tail,
            &mut self.writer.late_spends,
        ]
        .into_iter()
    }
}

impl Traversable for SpendingIndex<Ro> {
    fn to_tree_node(&self) -> TreeNode {
        self.view.to_tree_node()
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.view.iter_any_exportable()
    }

    fn iter_any_visible(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.view.iter_any_visible()
    }
}

impl ReadOnlyClone for SpendingIndex<Rw> {
    type ReadOnly = SpendingIndex<Ro>;

    fn read_only_clone(&self) -> Self::ReadOnly {
        SpendingIndex {
            shared: self.shared.clone(),
            writer: (),
            view: self.view.clone(),
        }
    }
}

/// Published series view of [`SpendingIndex`], hiding spends past the current visible `TxInIndex`.
#[derive(Clone)]
pub struct SpendingIndexView {
    name: Arc<str>,
    shared: Arc<ArcSwap<SpendsSnapshot>>,
}

impl AnyVec for SpendingIndexView {
    fn version(&self) -> Version {
        let snap = self.shared.load();
        snap.base.version() + snap.tail.version()
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn len(&self) -> usize {
        let snap = self.shared.load();
        snap.base.len() + snap.tail.len()
    }

    fn is_mutable(&self) -> bool {
        true
    }

    vecdb::any_vec_type_methods!(TxOutIndex, Option<TxInIndex>);
}

impl TypedVec for SpendingIndexView {
    type I = TxOutIndex;
    type T = Option<TxInIndex>;
}

impl ReadableVec<TxOutIndex, Option<TxInIndex>> for SpendingIndexView {
    fn cursor_chunk_size(&self) -> usize {
        self.shared.load().base.cursor_chunk_size().max(1)
    }

    fn read_into_at(&self, from: usize, to: usize, buf: &mut Vec<Option<TxInIndex>>) {
        let snap = self.shared.load();
        let base_len = snap.base.len();
        let end = to.min(base_len + snap.tail.len());
        if from >= end {
            return;
        }
        let limit = visible_txin_limit();
        buf.reserve(end - from);
        if from < base_len {
            let mid = end.min(base_len);
            let mut raw = Vec::new();
            let chunk_size = snap.base.cursor_chunk_size().max(1);
            for (at, chunk_end) in read_batches(from, mid, chunk_size) {
                raw.clear();
                snap.base.read_into_at(at, chunk_end, &mut raw);
                let late = snap.late_map.read();
                buf.extend(raw.iter().enumerate().map(|(offset, &val)| {
                    publish_with_limit(resolve_base(at + offset, val, &late), limit)
                }));
            }
        }
        if end > base_len {
            let tail_from = from.saturating_sub(base_len);
            let tail_to = end - base_len;
            let mut raw = Vec::new();
            for (at, chunk_end) in read_batches(tail_from, tail_to, READ_CHUNK_SIZE) {
                raw.clear();
                snap.tail.read_into_at(at, chunk_end, &mut raw);
                buf.extend(raw.iter().map(|&val| publish_with_limit(val, limit)));
            }
        }
    }

    fn for_each_chunk_at(
        &self,
        from: usize,
        to: usize,
        f: &mut dyn FnMut(usize, &[Option<TxInIndex>]),
    ) {
        let snap = self.shared.load();
        let base_len = snap.base.len();
        let end = to.min(base_len + snap.tail.len());
        if from >= end {
            return;
        }
        let limit = visible_txin_limit();
        let chunk_size = snap.base.cursor_chunk_size().clamp(1, READ_CHUNK_SIZE);
        let mut out = Vec::new();
        if from < base_len {
            let mid = end.min(base_len);
            let mut raw = Vec::new();
            for (at, chunk_end) in read_batches(from, mid, chunk_size) {
                raw.clear();
                snap.base.read_into_at(at, chunk_end, &mut raw);
                out.clear();
                {
                    let late = snap.late_map.read();
                    out.extend(raw.iter().enumerate().map(|(offset, &val)| {
                        publish_with_limit(resolve_base(at + offset, val, &late), limit)
                    }));
                }
                f(at, &out);
            }
        }
        if end > base_len {
            let tail_from = from.saturating_sub(base_len);
            let tail_to = end - base_len;
            let mut raw = Vec::new();
            for (at, chunk_end) in read_batches(tail_from, tail_to, READ_CHUNK_SIZE) {
                raw.clear();
                snap.tail.read_into_at(at, chunk_end, &mut raw);
                out.clear();
                out.extend(raw.iter().map(|&val| publish_with_limit(val, limit)));
                f(base_len + at, &out);
            }
        }
    }

    fn for_each_range_dyn_at(&self, from: usize, to: usize, f: &mut dyn FnMut(Option<TxInIndex>)) {
        self.for_each_chunk_at(from, to, &mut |_, values| {
            for &v in values {
                f(v);
            }
        });
    }

    fn try_fold_range_at<B, E, G: FnMut(B, Option<TxInIndex>) -> std::result::Result<B, E>>(
        &self,
        from: usize,
        to: usize,
        init: B,
        mut fold: G,
    ) -> std::result::Result<B, E> {
        let snap = self.shared.load();
        let base_len = snap.base.len();
        let end = to.min(base_len + snap.tail.len());
        if from >= end {
            return Ok(init);
        }
        let limit = visible_txin_limit();
        let mut acc = init;
        let mut out = Vec::new();
        if from < base_len {
            let mid = end.min(base_len);
            let mut raw = Vec::new();
            let chunk_size = snap.base.cursor_chunk_size().max(1);
            for (at, chunk_end) in read_batches(from, mid, chunk_size) {
                raw.clear();
                snap.base.read_into_at(at, chunk_end, &mut raw);
                out.clear();
                {
                    let late = snap.late_map.read();
                    out.extend(raw.iter().enumerate().map(|(offset, &val)| {
                        publish_with_limit(resolve_base(at + offset, val, &late), limit)
                    }));
                }
                for published in out.drain(..) {
                    acc = fold(acc, published)?;
                }
            }
        }
        if end > base_len {
            let tail_from = from.saturating_sub(base_len);
            let tail_to = end - base_len;
            let mut raw = Vec::new();
            for (at, chunk_end) in read_batches(tail_from, tail_to, READ_CHUNK_SIZE) {
                raw.clear();
                snap.tail.read_into_at(at, chunk_end, &mut raw);
                for &val in &raw {
                    acc = fold(acc, publish_with_limit(val, limit))?;
                }
            }
        }
        Ok(acc)
    }

    fn collect_one_at(&self, index: usize) -> Option<Option<TxInIndex>> {
        let snap = self.shared.load();
        let base_len = snap.base.len();
        let stored = if index < base_len {
            let raw = snap.base.collect_one_at(index)?;
            if raw != BASE_UNSPENT {
                decode_base(index, raw)
            } else {
                let late = snap.late_map.read();
                resolve_base(index, raw, &late)
            }
        } else {
            snap.tail.collect_one_at(index - base_len)?
        };
        Some(publish_with_limit(stored, visible_txin_limit()))
    }

    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<Option<TxInIndex>>) {
        let snap = self.shared.load();
        let base_len = snap.base.len();
        let total_len = base_len + snap.tail.len();
        let indices = &indices[..indices.partition_point(|&i| i < total_len)];
        let split = indices.partition_point(|&i| i < base_len);
        let limit = visible_txin_limit();
        out.reserve(indices.len());
        if split > 0 {
            let base_indices = &indices[..split];
            let raw = snap.base.read_sorted_at(base_indices);
            let late = snap.late_map.read();
            for (&idx, &val) in base_indices.iter().zip(&raw) {
                out.push(publish_with_limit(resolve_base(idx, val, &late), limit));
            }
        }
        if split < indices.len() {
            let tail_indices: Vec<usize> = indices[split..].iter().map(|&i| i - base_len).collect();
            let raw = snap.tail.read_sorted_at(&tail_indices);
            for val in raw {
                out.push(publish_with_limit(val, limit));
            }
        }
    }

    fn prefetch_all_at(&self, indices: &[usize]) {
        let snap = self.shared.load();
        let base_len = snap.base.len();
        let total_len = base_len + snap.tail.len();
        let indices = &indices[..indices.partition_point(|&i| i < total_len)];
        let split = indices.partition_point(|&i| i < base_len);
        if split > 0 {
            snap.base.prefetch_all_at(&indices[..split]);
        }
        if split < indices.len() {
            let tail_indices: Vec<usize> = indices[split..].iter().map(|&i| i - base_len).collect();
            snap.tail.prefetch_all_at(&tail_indices);
        }
    }
}

bitview_traversable::leaf!([] SpendingIndexView);
