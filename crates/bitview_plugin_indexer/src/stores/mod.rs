use std::{
    fs,
    ops::{Range, RangeBounds},
    panic::resume_unwind,
    path::{Path, PathBuf},
    sync::Arc,
    thread,
    time::Instant,
};

use arc_swap::ArcSwapOption;
use bitview_primitives::{
    AddrHash, AddrTypeId, BlockHashPrefix, ByAddrType, TxOutIndex, TypeIndex,
};
use brk_error::{Error, OptionData, Result};
use brk_exit::Exit;
use brk_store::{AnyStore, Kind, PendingIngest, Ready, Store, StoreView, open_database};
use brk_types::{Height, OutPoint, OutputType, TxIndex, TxidPrefix, Unit, Version, Vout};
use fjall::Database;
use rayon::prelude::*;
use rustc_hash::FxHashSet;
use tracing::debug;
use vecdb::{AnyVec, ReadableVec, VecIndex};

use super::Vecs;
use crate::{BlockHint, Lengths, constants::overwritten_tx_index};
use checkpoint::StoresCheckpoint;

mod addr_keys;
mod bulk;
mod checkpoint;
mod cuckoo_utxo;
mod deferred_h2i;
mod dense_a2t;
mod radix_file;
mod radix_h2i;
mod radix_txid;
mod transaction;
mod utxo;

pub(crate) use addr_keys::{AddrIndexOutPoint, AddrIndexTxIndex};
pub(crate) use deferred_h2i::DeferredH2iSpool;
use dense_a2t::{DenseA2t, LazyFrozenAddrTxIter};
use radix_h2i::{MergedAddrHashRange, RadixH2i};
use radix_txid::RadixTxid;
pub(crate) use transaction::TransactionStoresMut;
pub use utxo::{UtxoKey, Utxos};

/// The eight address-unspent stores, pinned as ingested.
pub(crate) type AddrUnspentViews = ByAddrType<StoreView<AddrIndexOutPoint, Unit>>;

pub struct Stores {
    db: Database,
    stores_dir: PathBuf,
    checkpoint: StoresCheckpoint,
    serving_deferred: bool,
    h2i_deferred: bool,
    /// Active 128-way radix spool while `h2i_deferred`, writer-only (cloned as `None`).
    h2i_spool: Option<Box<DeferredH2iSpool>>,

    addr_type_to_addr_hash_to_addr_index: ByAddrType<Store<AddrHash, TypeIndex>>,
    frozen_h2i: ByAddrType<Arc<ArcSwapOption<RadixH2i>>>,
    addr_type_to_addr_index_and_tx_index: ByAddrType<Store<AddrIndexTxIndex, Unit>>,
    frozen_a2t: ByAddrType<Arc<ArcSwapOption<DenseA2t>>>,
    addr_type_to_addr_index_and_unspent_outpoint: ByAddrType<Store<AddrIndexOutPoint, Unit>>,
    blockhash_prefix_to_height: Store<BlockHashPrefix, Height>,
    txid_prefix_to_tx_index: Store<TxidPrefix, TxIndex>,
    frozen_txids: Arc<ArcSwapOption<RadixTxid>>,
    utxos: Utxos,
}

impl Clone for Stores {
    fn clone(&self) -> Self {
        Self {
            db: self.db.clone(),
            stores_dir: self.stores_dir.clone(),
            checkpoint: self.checkpoint.clone(),
            serving_deferred: self.serving_deferred,
            h2i_deferred: self.h2i_deferred,
            h2i_spool: None,
            addr_type_to_addr_hash_to_addr_index: self.addr_type_to_addr_hash_to_addr_index.clone(),
            frozen_h2i: self.frozen_h2i.clone(),
            addr_type_to_addr_index_and_tx_index: self.addr_type_to_addr_index_and_tx_index.clone(),
            frozen_a2t: self.frozen_a2t.clone(),
            addr_type_to_addr_index_and_unspent_outpoint: self
                .addr_type_to_addr_index_and_unspent_outpoint
                .clone(),
            blockhash_prefix_to_height: self.blockhash_prefix_to_height.clone(),
            txid_prefix_to_tx_index: self.txid_prefix_to_tx_index.clone(),
            frozen_txids: self.frozen_txids.clone(),
            utxos: self.utxos.clone(),
        }
    }
}

impl Stores {
    #[inline]
    pub fn addr_index(&self, addr_type: OutputType, hash: &AddrHash) -> Result<Option<TypeIndex>> {
        // Frozen (`ti < frozen_addr_count`) and live Fjall (`>=`) keys are strictly disjoint,
        // and deep reorgs rebuild live Fjall before clearing `frozen_h2i`.
        get_frozen_or_live(
            self.frozen_h2i.get(addr_type).data()?,
            |frozen| frozen.get(hash),
            || {
                self.addr_type_to_addr_hash_to_addr_index
                    .get(addr_type)
                    .data()?
                    .get(hash)
            },
        )
    }

    /// Non-blocking residency-guarded lookup in the frozen `h2i` table: returns `Some(Ok(ti))`
    /// only when the frozen table exists, its offset and bucket pages for `hash` are resident
    /// (`mincore`), and `hash` is found. Returns `None` on cold pages or a frozen miss (live
    /// Fjall or never-confirmed), so the caller falls back to a blocking worker.
    #[inline]
    pub fn try_addr_index_resident(
        &self,
        addr_type: OutputType,
        hash: &AddrHash,
    ) -> Option<Result<TypeIndex>> {
        let slot = match self.frozen_h2i.get(addr_type).data() {
            Ok(slot) => slot,
            Err(err) => return Some(Err(err)),
        };
        let guard = slot.load();
        let table = guard.as_deref()?;
        if !table.is_key_resident(hash) {
            return None;
        }
        match table.get(hash) {
            Ok(Some(ti)) => Some(Ok(ti)),
            Ok(None) => None,
            Err(err) => Some(Err(err)),
        }
    }

    pub fn addr_hash_range(
        &self,
        addr_type: OutputType,
        range: impl RangeBounds<AddrHash> + Clone,
    ) -> Result<impl Iterator<Item = Result<(AddrHash, TypeIndex)>> + '_> {
        let live = self
            .addr_type_to_addr_hash_to_addr_index
            .get(addr_type)
            .data()?
            .range(range.clone());
        let frozen = self
            .frozen_h2i
            .get(addr_type)
            .data()?
            .load_full()
            .map(|table| table.range(range));
        Ok(MergedAddrHashRange::new(frozen, live))
    }

    pub fn addr_tx_indexes_before(
        &self,
        addr_type: OutputType,
        addr_index: TypeIndex,
        before: TxIndex,
    ) -> Result<impl DoubleEndedIterator<Item = Result<TxIndex>> + '_> {
        let min = AddrIndexTxIndex::min_for_addr(addr_index);
        let cursor = AddrIndexTxIndex::from((addr_index, before));
        let live = self
            .addr_type_to_addr_index_and_tx_index
            .get(addr_type)
            .data()?
            .range(min..cursor)
            .map(|record| record.map(|(key, _)| key.tx_index()));
        let frozen_arc = self.frozen_a2t.get(addr_type).data()?.load_full();
        let frozen =
            LazyFrozenAddrTxIter::new(frozen_arc, u32::from(addr_index), u32::from(before));
        Ok(frozen.chain(live))
    }

    /// Whether `tx_index` is in the address's history.
    pub fn addr_has_tx(
        &self,
        addr_type: OutputType,
        addr_index: TypeIndex,
        tx_index: TxIndex,
    ) -> Result<bool> {
        if let Some(frozen) = self.frozen_a2t.get(addr_type).data()?.load().as_deref()
            && u32::from(tx_index) < frozen.frozen_tx_end()
        {
            return frozen.has_tx(u32::from(addr_index), u32::from(tx_index));
        }
        let key = AddrIndexTxIndex::from((addr_index, tx_index));
        Ok(self
            .addr_type_to_addr_index_and_tx_index
            .get(addr_type)
            .data()?
            .range(key..=key)
            .next()
            .transpose()?
            .is_some())
    }

    /// Pins the address-unspent stores as ingested: call it with nothing pending.
    pub(crate) fn addr_unspent_views(&self) -> AddrUnspentViews {
        ByAddrType::from_fn(|id| {
            id.select(&self.addr_type_to_addr_index_and_unspent_outpoint)
                .view()
        })
    }

    #[inline]
    pub fn block_height(&self, prefix: &BlockHashPrefix) -> Result<Option<Height>> {
        self.blockhash_prefix_to_height.get(prefix)
    }

    #[inline]
    pub fn tx_index(&self, prefix: &TxidPrefix) -> Result<Option<TxIndex>> {
        // Probe the static frozen table before live Fjall: >99.9% of mainnet txs are frozen,
        // avoiding a live LSM miss on almost every lookup. A hypothetical cross-boundary
        // 8-byte prefix collision would return the earlier frozen tx (caught in debug builds).
        get_frozen_or_live(
            &self.frozen_txids,
            |frozen| frozen.get(prefix),
            || self.txid_prefix_to_tx_index.get(prefix),
        )
    }

    /// The stores' directory and the bytes of their tables (Fjall plus static frozen serving files).
    pub fn disk(&self) -> (&Path, u64) {
        let frozen_txid_bytes = self
            .frozen_txids
            .load()
            .as_deref()
            .map_or(0, |f| f.file_len());
        let frozen_h2i_bytes: u64 = self
            .frozen_h2i
            .values()
            .map(|slot| slot.load().as_deref().map_or(0, |f| f.file_len()))
            .sum();
        let frozen_a2t_bytes: u64 = self
            .frozen_a2t
            .values()
            .map(|slot| slot.load().as_deref().map_or(0, |f| f.file_len()))
            .sum();
        (
            self.db.path(),
            self.db.disk_space() + frozen_txid_bytes + frozen_h2i_bytes + frozen_a2t_bytes,
        )
    }

    /// Returns once every queued or in-flight compaction of the stores has finished.
    #[cfg(feature = "bench-cpu")]
    pub(crate) fn wait_for_compaction(&self) -> Result<()> {
        Ok(self.db.wait_for_compaction()?)
    }

    #[inline]
    pub fn utxos(&self) -> &Utxos {
        &self.utxos
    }

    pub(crate) fn enable_cuckoo_utxos(&mut self) {
        self.utxos.enable_cuckoo();
    }

    pub(crate) fn has_cuckoo_utxos(&self) -> bool {
        self.utxos.has_cuckoo()
    }

    pub(crate) fn drain_cuckoo_utxos(&mut self, vecs: &Vecs, lengths: &Lengths) -> Result<()> {
        self.utxos.drain_cuckoo(&self.stores_dir, vecs, lengths)
    }

    pub(crate) fn import(parent: &Path, version: Version) -> Result<Self> {
        let pathbuf = parent.join("stores");
        let path = pathbuf.as_path();

        let database = open_database(path)?;

        let db = &database;

        // Every store owns an independent keyspace, so all 28 recover in parallel.
        let (
            addr_hashes,
            addr_tx_indexes,
            addr_unspent_outpoints,
            blockhashes,
            txids,
            utxos,
            utxo_values,
        ) = parallel_import! {
            addr_hashes = ByAddrType::par_try_from_fn(|id: AddrTypeId| {
                Store::import(db, path, &format!("h2i{}", id as usize), version, Kind::Random)
            }),
            addr_tx_indexes = ByAddrType::par_try_from_fn(|id: AddrTypeId| {
                Store::import(db, path, &format!("a2t{}", id as usize), version, Kind::Vec)
            }),
            addr_unspent_outpoints = ByAddrType::par_try_from_fn(|id: AddrTypeId| {
                Store::import(db, path, &format!("a2u{}", id as usize), version, Kind::Vec)
            }),
            blockhashes = Store::import(db, path, "blockhash_prefix_to_height", version, Kind::Random),
            txids = Store::import(db, path, "txid_prefix_to_tx_index", version, Kind::Recent),
            utxos = Store::import(db, path, "utxos", version, Kind::Recent),
            utxo_values = Store::import(db, path, "utxo_values", version, Kind::Recent),
        };

        let checkpoint = StoresCheckpoint::new(path);
        let serving_deferred = checkpoint.is_serving_deferred();
        let h2i_deferred = checkpoint.is_h2i_deferred();
        let frozen_txids = Arc::new(ArcSwapOption::new(
            RadixTxid::open_if_exists(path)?.map(Arc::new),
        ));
        let frozen_h2i = ByAddrType::try_from_fn(|id: AddrTypeId| -> Result<_> {
            Ok(Arc::new(ArcSwapOption::new(
                RadixH2i::open_if_exists(path, id)?.map(Arc::new),
            )))
        })?;
        let frozen_a2t = ByAddrType::try_from_fn(|id: AddrTypeId| -> Result<_> {
            Ok(Arc::new(ArcSwapOption::new(
                DenseA2t::open_if_exists(path, id)?.map(Arc::new),
            )))
        })?;

        Ok(Self {
            db: database.clone(),
            stores_dir: pathbuf,
            checkpoint,
            serving_deferred,
            h2i_deferred,
            h2i_spool: None,
            addr_type_to_addr_hash_to_addr_index: addr_hashes,
            frozen_h2i,
            addr_type_to_addr_index_and_tx_index: addr_tx_indexes,
            frozen_a2t,
            addr_type_to_addr_index_and_unspent_outpoint: addr_unspent_outpoints,
            blockhash_prefix_to_height: blockhashes,
            txid_prefix_to_tx_index: txids,
            frozen_txids,
            utxos: Utxos {
                entries: utxos,
                large_values: utxo_values,
                cuckoo: None,
            },
        })
    }

    /// The lengths the stores' checkpoint holds. Empty stores without one get genesis, written
    /// here: the import's lock is held.
    pub(crate) fn committed(&mut self) -> Result<Lengths> {
        if let Some(lengths) = self.checkpoint.read()? {
            return Ok(lengths);
        }
        if !self.is_empty()? {
            return Err(Error::InvalidData(
                "Indexer stores hold data without a checkpoint",
            ));
        }
        let genesis = Lengths::default();
        self.checkpoint.write(&genesis)?;
        Ok(genesis)
    }

    /// The lengths every store holds rows for, safe to read below while a commit ingests beside it.
    pub fn readable_lengths(&self) -> Result<Lengths> {
        if self.serving_deferred || self.checkpoint.is_serving_deferred() {
            return Ok(Lengths::default());
        }
        Ok(self.checkpoint.read()?.unwrap_or_default())
    }

    /// Records that the stores hold `lengths`: after their ingestion in a commit, before it in a
    /// rollback.
    pub(crate) fn checkpoint(&mut self, lengths: &Lengths) -> Result<()> {
        if let Some(spool) = self.h2i_spool.as_deref_mut() {
            spool.flush_and_save_lens()?;
        }
        self.checkpoint.write(lengths)
    }

    fn stores_dir(&self) -> &Path {
        &self.stores_dir
    }

    pub(crate) fn is_h2i_deferred(&self) -> bool {
        self.h2i_deferred
    }

    pub(crate) fn set_h2i_deferred(&mut self, deferred: bool) -> Result<()> {
        self.checkpoint.set_h2i_deferred(deferred)?;
        self.h2i_deferred = deferred;
        self.h2i_spool = None;
        if !deferred {
            DeferredH2iSpool::remove_all(&self.stores_dir)?;
        }
        Ok(())
    }

    pub(crate) fn open_h2i_spool(&mut self, remaining: u32) -> Result<()> {
        if self.h2i_deferred && self.h2i_spool.is_none() {
            self.h2i_spool = Some(Box::new(DeferredH2iSpool::open_resumed(
                &self.stores_dir,
                remaining,
            )?));
        }
        Ok(())
    }

    /// Drops the open `h2i` spool handles and in-memory recent-address cache after `checkpoint()`
    /// has already flushed and persisted `h2i_spool_lens.dat` atomically with `stores/lengths`.
    pub(crate) fn close_h2i_spool(&mut self) {
        if let Some(spool) = self.h2i_spool.take() {
            debug_assert!(
                spool.is_flushed(),
                "h2i spool closed with unflushed records"
            );
        }
    }

    fn set_frozen_h2i(&self, id: AddrTypeId, table: Option<Arc<RadixH2i>>) {
        id.select(&self.frozen_h2i).store(table);
    }

    fn bulk_ingest_live_h2i(
        &self,
        mut live: ByAddrType<Vec<(u64, u32)>>,
        exit: &Exit,
    ) -> Result<bool> {
        let work: Vec<(AddrTypeId, Vec<(u64, u32)>)> = AddrTypeId::ALL
            .iter()
            .map(|&id| (id, std::mem::take(id.select_mut(&mut live))))
            .collect();
        let completed: Result<Vec<bool>> = work
            .into_par_iter()
            .map(|(id, mut entries)| -> Result<bool> {
                if exit.is_shutting_down() {
                    return Ok(false);
                }
                let store = id.select(&self.addr_type_to_addr_hash_to_addr_index);
                entries.par_sort_unstable_by_key(|&(k, _)| k);
                let mut ing = store.start_bulk_ingestion()?;
                for (k, ti) in entries {
                    ing.write(AddrHash::new(k), TypeIndex::from(ti))?;
                }
                if exit.is_shutting_down() {
                    return Ok(false);
                }
                let _lock = exit.lock();
                ing.finish()?;
                Ok(true)
            })
            .collect();
        Ok(completed?.into_iter().all(|ok| ok))
    }

    pub(crate) fn bulk_resolve_h2i(
        &mut self,
        vecs: &mut Vecs,
        lengths: &Lengths,
        exit: &Exit,
    ) -> Result<Option<Lengths>> {
        deferred_h2i::bulk_resolve_h2i(self, vecs, lengths, exit)
    }

    pub(crate) fn has_intact_h2i_spools(&self, committed: &Lengths) -> Result<bool> {
        DeferredH2iSpool::has_intact_spools(&self.stores_dir, committed)
    }

    pub(crate) fn reset_deferred_h2i_state(&mut self) -> Result<()> {
        debug_assert!(
            Exit::is_locked(),
            "deferred h2i state reset outside the exit lock"
        );
        self.h2i_spool = None;
        DeferredH2iSpool::remove_all(&self.stores_dir)?;
        for tmp_name in ["h2i_bulk_tmp", "cuckoo_drain_tmp", "bulk_tmp"] {
            let tmp_path = self.stores_dir.join(tmp_name);
            if tmp_path.exists() {
                fs::remove_dir_all(&tmp_path)?;
            }
        }
        self.utxos.discard_cuckoo();
        self.utxos.entries.start_bulk_ingestion()?.finish()?;
        self.utxos.large_values.start_bulk_ingestion()?.finish()?;
        for &id in AddrTypeId::ALL {
            id.select(&self.frozen_h2i).store(None);
            bulk::remove_if_exists(&RadixH2i::path_in(&self.stores_dir, id))?;
            id.select(&self.addr_type_to_addr_hash_to_addr_index)
                .start_bulk_ingestion()?
                .finish()?;
        }
        Ok(())
    }

    pub(crate) fn is_serving_deferred(&self) -> bool {
        self.serving_deferred
    }

    pub(crate) fn set_serving_deferred(&mut self, deferred: bool) -> Result<()> {
        self.checkpoint.set_serving_deferred(deferred)?;
        self.serving_deferred = deferred;
        Ok(())
    }

    fn frozen_serving_end(&self) -> usize {
        let frozen_txid_end = self
            .frozen_txids
            .load()
            .as_deref()
            .map_or(0, |f| f.frozen_tx_end() as usize);
        let frozen_a2t_end = self
            .frozen_a2t
            .values()
            .filter_map(|slot| slot.load().as_deref().map(|f| f.frozen_tx_end() as usize))
            .max()
            .unwrap_or(0);
        frozen_txid_end.max(frozen_a2t_end)
    }

    fn will_invalidate_frozen_serving(&self, starting_lengths: &Lengths) -> bool {
        !self.serving_deferred && starting_lengths.tx_index.to_usize() < self.frozen_serving_end()
    }

    fn will_invalidate_frozen_h2i(&self, starting_lengths: &Lengths) -> bool {
        AddrTypeId::ALL.iter().any(|&id| {
            let target_len = u32::from(starting_lengths.to_type_index(id.output_type()));
            let frozen_count = id
                .select(&self.frozen_h2i)
                .load()
                .as_deref()
                .map_or(0, |f| f.frozen_addr_count());
            target_len < frozen_count
        })
    }

    /// Whether rolling back to `starting_lengths` crosses any frozen serving or frozen `h2i`
    /// boundary and will invalidate static frozen tables.
    pub(crate) fn will_invalidate_frozen(&self, starting_lengths: &Lengths) -> bool {
        self.will_invalidate_frozen_serving(starting_lengths)
            || self.will_invalidate_frozen_h2i(starting_lengths)
    }

    /// Every store, once: commits and the emptiness check walk this one list.
    fn stores_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStore> {
        [
            &mut self.blockhash_prefix_to_height as &mut dyn AnyStore,
            &mut self.txid_prefix_to_tx_index,
            &mut self.utxos.entries,
            &mut self.utxos.large_values,
        ]
        .into_iter()
        .chain(
            self.addr_type_to_addr_hash_to_addr_index
                .values_mut()
                .map(|s| s as &mut dyn AnyStore),
        )
        .chain(
            self.addr_type_to_addr_index_and_tx_index
                .values_mut()
                .map(|s| s as &mut dyn AnyStore),
        )
        .chain(
            self.addr_type_to_addr_index_and_unspent_outpoint
                .values_mut()
                .map(|s| s as &mut dyn AnyStore),
        )
    }

    /// Ingests every store's pending writes, each published once `ready` returns `Ok`.
    pub(crate) fn ingest(&mut self, ready: Ready<'_>) -> Result<()> {
        let i = Instant::now();
        ingest_each(self.take_pending_ingests(), |ingest| ingest.run(ready))?;
        debug!("Stores persisted in {:?}", i.elapsed());
        Ok(())
    }

    /// Ingests only the pending writes that change what each store holds: an undo replayed over
    /// stores holding any part of what it removes.
    pub(crate) fn ingest_changes(&mut self) -> Result<()> {
        ingest_each(self.take_pending_ingests(), PendingIngest::run_changes)
    }

    fn take_pending_ingests(&mut self) -> Vec<PendingIngest> {
        self.stores_mut()
            .filter_map(|store| store.take_pending_ingest())
            .collect()
    }

    /// Takes every store's pending writes into a commit to run off this thread: it ingests them,
    /// then checkpoints `lengths`.
    pub(crate) fn take_commit(
        &mut self,
        lengths: Lengths,
    ) -> impl FnOnce() -> Result<()> + Send + 'static {
        let database = self.db.clone();
        let ingests = self.take_pending_ingests();
        let checkpoint = self.checkpoint.clone();
        move || {
            ingest_each(ingests, |ingest| ingest.run(&|| Ok(())))?;
            // Open until the ingestion ends.
            drop(database);
            checkpoint.write(&lengths)
        }
    }

    /// Stages the removal of the blocks from `starting_lengths` on, restoring the older outputs
    /// they spent.
    pub(crate) fn rollback_if_needed(
        &mut self,
        vecs: &Vecs,
        starting_lengths: &Lengths,
    ) -> Result<()> {
        self.utxos.discard_cuckoo();
        if self.h2i_deferred {
            if !starting_lengths.height.is_zero() {
                return Err(Error::Internal(
                    "rollback while h2i_deferred must target genesis",
                ));
            }
            return self.reset_deferred_h2i_state();
        }
        if self.will_invalidate_frozen_serving(starting_lengths) {
            self.invalidate_frozen_serving()?;
        }
        self.rollback_block_metadata(vecs, starting_lengths)?;
        if !self.serving_deferred {
            self.rollback_txids(vecs, starting_lengths);
        }
        self.rollback_outputs_and_inputs(vecs, starting_lengths)?;

        Ok(())
    }

    fn is_empty(&mut self) -> Result<bool> {
        if self.frozen_txids.load().is_some()
            || self.frozen_h2i.values().any(|slot| slot.load().is_some())
            || self.frozen_a2t.values().any(|slot| slot.load().is_some())
        {
            return Ok(false);
        }
        self.stores_mut()
            .try_fold(true, |empty, store| Ok(empty && store.is_empty()?))
    }

    fn invalidate_frozen_serving(&mut self) -> Result<()> {
        debug_assert!(
            Exit::is_locked(),
            "frozen serving invalidated outside the exit lock"
        );
        // Write the deferred marker first so any hard crash before the last unlink still schedules
        // a full serving rebuild on restart instead of silently dropping the frozen tables.
        self.set_serving_deferred(true)?;
        self.frozen_txids.store(None);
        bulk::remove_if_exists(&RadixTxid::path_in(&self.stores_dir))?;
        for &id in AddrTypeId::ALL {
            id.select(&self.frozen_a2t).store(None);
            bulk::remove_if_exists(&DenseA2t::path_in(&self.stores_dir, id))?;
        }
        Ok(())
    }

    fn rebuild_live_h2i(
        &self,
        id: AddrTypeId,
        frozen: &Arc<RadixH2i>,
        target_len: u32,
    ) -> Result<()> {
        let store = id.select(&self.addr_type_to_addr_hash_to_addr_index);
        let mut ing = store.start_bulk_ingestion()?;
        if target_len > 0 {
            let target = TypeIndex::from(target_len);
            for item in frozen.range(..) {
                let (hash, ti) = item?;
                if ti < target {
                    ing.write(hash, ti)?;
                }
            }
        }
        ing.finish()?;
        Ok(())
    }

    fn rollback_block_metadata(&mut self, vecs: &Vecs, starting_lengths: &Lengths) -> Result<()> {
        if !self.serving_deferred {
            vecs.blocks.blockhash.for_each_range_at(
                starting_lengths.height.to_usize(),
                vecs.blocks.blockhash.len(),
                |blockhash| {
                    self.blockhash_prefix_to_height
                        .remove(BlockHashPrefix::from(blockhash));
                },
            );
        }

        for &id in AddrTypeId::ALL {
            let addr_type = id.output_type();
            let target_len = u32::from(starting_lengths.to_type_index(addr_type));
            let frozen = id.select(&self.frozen_h2i).load_full();
            if let Some(table) = frozen.filter(|f| target_len < f.frozen_addr_count()) {
                // Deep reorg below frozen h2i boundary: stream the sorted static table directly
                // into live h2i keeping `ti < target_len`, then drop the static table.
                self.rebuild_live_h2i(id, &table, target_len)?;
                id.select(&self.frozen_h2i).store(None);
                bulk::remove_if_exists(&RadixH2i::path_in(&self.stores_dir, id))?;
            } else {
                let store = id.select_mut(&mut self.addr_type_to_addr_hash_to_addr_index);
                let complete =
                    vecs.addrs
                        .for_each_hash_from(addr_type, starting_lengths.height, |hash| {
                            store.remove(hash)
                        });
                if !complete {
                    // Moved/unreadable `.blk` during rollback: drop live h2i entries at or above
                    // the rollback target directly from the store.
                    let target = starting_lengths.to_type_index(addr_type);
                    let mut stale = Vec::new();
                    for item in store.range::<AddrHash>(..) {
                        let (hash, ti) = item?;
                        if ti >= target {
                            stale.push(hash);
                        }
                    }
                    for hash in stale {
                        store.remove(hash);
                    }
                }
            }
        }
        Ok(())
    }

    fn rollback_txids(&mut self, vecs: &Vecs, starting_lengths: &Lengths) {
        let start = starting_lengths.tx_index.to_usize();
        let end = vecs.transactions.txid.len();
        let mut tx_index = starting_lengths.tx_index;
        vecs.transactions
            .txid
            .for_each_range_at(start, end, |txid| {
                // A BIP30 duplicate's txid still maps to the original, which stays.
                if overwritten_tx_index(tx_index).is_none() {
                    self.txid_prefix_to_tx_index.remove(TxidPrefix::from(&txid));
                }
                tx_index = tx_index.incremented();
            });
    }

    fn rollback_outputs_and_inputs(
        &mut self,
        vecs: &Vecs,
        starting_lengths: &Lengths,
    ) -> Result<()> {
        let txout_index_to_output_type_reader = vecs.outputs.output_type.reader();
        let txout_index_to_value_reader = vecs.outputs.value.reader();

        let mut addr_index_tx_index_to_remove: FxHashSet<(OutputType, TypeIndex, TxIndex)> =
            FxHashSet::default();

        let rollback_start = starting_lengths.txout_index.to_usize();
        let rollback_end = vecs.outputs.output_type.len();
        let mut txout_type_indexes = vecs
            .outputs
            .type_index
            .bounded_cursor_at(rollback_start, rollback_end);
        let mut unspendable = vecs
            .outputs
            .is_unspendable
            .bounded_cursor_at(rollback_start, rollback_end);

        let starting_tx_index = starting_lengths.tx_index;
        let first_txout_indexes = vecs.transactions.first_txout_index.collect_range_at(
            starting_tx_index.to_usize(),
            vecs.transactions.first_txout_index.len(),
        );

        debug_assert!(
            valid_rollback_boundaries(&first_txout_indexes, rollback_start, rollback_end),
            "Invalid rollback output boundaries"
        );

        let txids = vecs.transactions.txid.reader();
        let removed_txids = vecs
            .transactions
            .txid
            .collect_range_at(starting_tx_index.to_usize(), vecs.transactions.txid.len());
        debug_assert_eq!(removed_txids.len(), first_txout_indexes.len());

        for ((tx_index, txout_range), txid) in txout_ranges(
            starting_tx_index,
            &first_txout_indexes,
            TxOutIndex::from(rollback_end),
        )
        .zip(&removed_txids)
        {
            let txid_prefix = TxidPrefix::from(txid);
            // A BIP30 duplicate is its original's transaction again: the same keys, output types,
            // addresses and values. Undoing it brings back the original's outputs it overwrote;
            // when the original goes too, its removals cover the shared keys.
            let duplicate_of = overwritten_tx_index(tx_index);
            let restored = match duplicate_of {
                Some(original) if original < starting_tx_index => {
                    let first_txout_index = vecs
                        .transactions
                        .first_txout_index
                        .collect_one(original)
                        .data()?;
                    Some((original, first_txout_index))
                }
                _ => None,
            };
            for (vout, txout_index) in txout_range.enumerate() {
                let output_type = txout_index_to_output_type_reader.get_at(txout_index);
                let type_index = txout_type_indexes.next().expect("aligned type index");
                if !unspendable
                    .next()
                    .expect("aligned unspendable flag")
                    .is_true()
                {
                    let key = UtxoKey::new(txid_prefix, vout as u32);
                    let value = txout_index_to_value_reader.get_at(txout_index);
                    if let Some((original, first_txout_index)) = restored {
                        // Puts replace the duplicate's records with the original's (equal value).
                        self.utxos.insert(
                            key,
                            original,
                            first_txout_index + TxOutIndex::from(vout),
                            output_type,
                            type_index,
                            value,
                        );
                    } else if duplicate_of.is_none() {
                        self.utxos.remove(key, value);
                    }
                }
                if self.serving_deferred || !output_type.is_addr() {
                    continue;
                }

                let addr_type = output_type;
                let addr_index = type_index;

                addr_index_tx_index_to_remove.insert((addr_type, addr_index, tx_index));

                let vout = Vout::from(vout);
                let outpoints = self
                    .addr_type_to_addr_index_and_unspent_outpoint
                    .get_mut_unwrap(addr_type);
                outpoints.remove(AddrIndexOutPoint::from((
                    addr_index,
                    OutPoint::new(tx_index, vout),
                )));
                if let Some((original, _)) = restored {
                    outpoints.insert(
                        AddrIndexOutPoint::from((addr_index, OutPoint::new(original, vout))),
                        Unit,
                    );
                }
            }
        }

        let start = starting_lengths.txin_index.to_usize();
        let end = vecs.inputs.txout_index.len();
        let mut txout_indexes = vecs.inputs.txout_index.cursor();
        let mut input_rows = vecs.inputs.row.cursor();
        let mut type_indexes = vecs.inputs.type_index.cursor();
        let mut spending_tx_indexes = vecs.inputs.tx_index.cursor();
        let mut block_hint = BlockHint::default();

        for index in start..end {
            let txout_index = txout_indexes.get(index).data()?;
            if txout_index.is_coinbase() {
                continue;
            }
            let outpoint = vecs
                .inputs
                .outpoint
                .resolve_txout_with_hint(txout_index, &mut block_hint)
                .data()?;
            let input_row = input_rows.get(index).data()?;
            let output_type = input_row.output_type;
            let type_index = type_indexes.get(index).data()?;
            // Outputs created by removed transactions went with them; older ones are unspent again.
            if outpoint.tx_index() < starting_tx_index {
                let txid = txids.get(outpoint.tx_index());
                self.utxos.insert(
                    UtxoKey::new(TxidPrefix::from(&txid), u32::from(outpoint.vout())),
                    outpoint.tx_index(),
                    txout_index,
                    output_type,
                    type_index,
                    input_row.value,
                );
            }
            if !self.serving_deferred && output_type.is_addr() {
                let addr_type = output_type;
                let addr_index = type_index;
                let spending_tx_index = spending_tx_indexes.get(index).data()?;

                addr_index_tx_index_to_remove.insert((addr_type, addr_index, spending_tx_index));

                // Remove every discarded spend from address history, but only
                // restore outputs created before the removed transactions.
                if outpoint.tx_index() < starting_tx_index {
                    self.addr_type_to_addr_index_and_unspent_outpoint
                        .get_mut_unwrap(addr_type)
                        .insert(AddrIndexOutPoint::from((addr_index, outpoint)), Unit);
                }
            }
        }

        for (addr_type, addr_index, tx_index) in addr_index_tx_index_to_remove {
            self.addr_type_to_addr_index_and_tx_index
                .get_mut_unwrap(addr_type)
                .remove(AddrIndexTxIndex::from((addr_index, tx_index)));
        }

        Ok(())
    }

    pub(crate) fn insert_block_height(&mut self, prefix: BlockHashPrefix, height: Height) {
        if !self.serving_deferred {
            self.blockhash_prefix_to_height.insert(prefix, height);
        }
    }

    pub(crate) fn transaction_stores_mut(&mut self) -> TransactionStoresMut<'_> {
        let deferred = self.serving_deferred;
        TransactionStoresMut {
            addr_hashes: &mut self.addr_type_to_addr_hash_to_addr_index,
            h2i_spool: self.h2i_spool.as_deref_mut(),
            addr_tx_indexes: (!deferred).then_some(&mut self.addr_type_to_addr_index_and_tx_index),
            addr_unspent_outpoints: (!deferred)
                .then_some(&mut self.addr_type_to_addr_index_and_unspent_outpoint),
            txid_prefixes: (!deferred).then_some(&mut self.txid_prefix_to_tx_index),
            utxos: &mut self.utxos,
        }
    }
}

#[inline]
fn get_frozen_or_live<F, V>(
    frozen: &Arc<ArcSwapOption<F>>,
    probe_frozen: impl FnOnce(&F) -> Result<Option<V>>,
    probe_live: impl FnOnce() -> Result<Option<V>>,
) -> Result<Option<V>> {
    if let Some(table) = frozen.load().as_deref()
        && let Some(value) = probe_frozen(table)?
    {
        return Ok(Some(value));
    }
    probe_live()
}

/// Runs `run` on every ingestion, each on its own OS thread: they block on file writes and on
/// their `ready`, which would starve the rayon pool that the dependents' compute and the vectors'
/// write beside them join on.
fn ingest_each(
    ingests: Vec<PendingIngest>,
    run: impl Fn(PendingIngest) -> Result<()> + Sync,
) -> Result<()> {
    let run = &run;
    thread::scope(|scope| {
        let ingests = ingests
            .into_iter()
            .map(|ingest| scope.spawn(move || run(ingest)))
            .collect::<Vec<_>>();
        ingests
            .into_iter()
            .try_for_each(|ingest| ingest.join().unwrap_or_else(|panic| resume_unwind(panic)))
    })
}

fn valid_rollback_boundaries(
    first_txout_indexes: &[TxOutIndex],
    rollback_start: usize,
    rollback_end: usize,
) -> bool {
    if rollback_start > rollback_end {
        return false;
    }

    let Some(first) = first_txout_indexes.first() else {
        return rollback_start == rollback_end;
    };

    first.to_usize() == rollback_start
        && first_txout_indexes
            .windows(2)
            .all(|pair| pair[0] <= pair[1])
        && first_txout_indexes
            .last()
            .is_some_and(|last| last.to_usize() <= rollback_end)
}

fn txout_ranges(
    starting_tx_index: TxIndex,
    first_txout_indexes: &[TxOutIndex],
    rollback_end: TxOutIndex,
) -> impl Iterator<Item = (TxIndex, Range<usize>)> + '_ {
    first_txout_indexes
        .iter()
        .copied()
        .enumerate()
        .map(move |(offset, first)| {
            let end = first_txout_indexes
                .get(offset + 1)
                .copied()
                .unwrap_or(rollback_end);
            (starting_tx_index + offset, first.to_usize()..end.to_usize())
        })
}
