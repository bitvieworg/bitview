#![doc = include_str!("../README.md")]

use std::{
    collections::BTreeMap,
    fs,
    io::ErrorKind,
    mem,
    path::Path,
    sync::{Arc, RwLock},
    thread,
    time::Instant,
};

use bitcoin::{block::Header, consensus};
use bitview_plugin::{
    ComputePlugin, ImportContext, Plugin, PluginId, PluginStorage, UpdateContext,
};
use bitview_primitives::{HalvingEpoch, Lengths};
use bitview_traversable::{AnyStoredVec, Traversable, TreeNode};
use bitview_error::{Error, Result};
use bitview_exit::Exit;
use bitview_reader::{Reader, XORBytes};
use bitview_primitives::{BlkPosition, BlockHash, Height, Timestamp};
use crossbeam_channel::{Receiver, SendError, bounded};
use tracing::{debug, error, info, warn};
use vecdb::{
    AnyExportableVec, AnyVec, Database, ReadOnlyClone, ReadSnapshot, ReadableVec, Ro, Rw,
    StorageMode, WritableVec, unlikely,
};

use constants::*;
use lengths::IndexerLengths as _;
use processor::{BlockBuffers, BlockProcessor};
use read_pool::join as join_reads;
use readers::Readers;
use rollback_floor::RollbackFloor;
use state::State;
use stores::Stores;
pub use vecs::{InputRow, TxRow};
use vecs::{
    AddrsVecs, BlockCounters, InputsVecs, OpReturnVecs, OutputsVecs, ScriptsVecs,
    TransactionCounts, TxFeatureFlags, TxMetadataVecs, Vecs,
};

#[macro_use]
mod macros;
mod block_freer;
mod confirmed;
mod constants;
mod first_sync;
mod has;
mod lengths;
mod processor;
mod read_pool;
mod readers;
mod rollback_floor;
mod safe_lengths;
mod state;
mod stores;
mod varint;
mod vecs;
mod warm;

pub use confirmed::{
    OutputRange, OutputRanges, OutputScripts, RevealedScripts, script_in_parent,
    spend_reveals_script,
};
pub use constants::{genesis_output, overwritten_output};
pub use has::HasIndexer;
pub use processor::transaction::analysis::policy::FIRST_V29_POLICY_HEIGHT;

pub use safe_lengths::SafeLengths;
pub use stores::UtxoKey;
pub use vecs::{BlockCount, BlockCounterVecs, BlockHint, FeatureVecs, FlagView};

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("indexer"), VERSION);
const EXPORT_HEIGHT_INTERVAL: usize = 100;
const MAX_PENDING_RECORDS: usize = 20_000_000;
/// Batch threshold while serving stores and `h2i` are deferred: only `vecs` flush periodically
/// while `CuckooUtxos` keeps live UTXOs in RAM, so 6M records keeps flush buffers ~280 MB
/// instead of ~2.8 GB while still flushing hundreds of full compressed pages per vec.
const DEFERRED_MAX_PENDING_RECORDS: usize = 6_000_000;
pub const ID: PluginId = STORAGE.id();
/// The composition reimports after indexing more blocks than this, to release its startup memory, and the address cache
/// holds its catch-up size through such a pass. From zero, it takes the bulk path, whose table of unspent outputs is
/// 4 GiB whatever the chain.
pub use bitview_plugin::CATCH_UP_BLOCKS;

pub struct Indexer<M: StorageMode = Rw> {
    reader: Reader,
    vecs: Vecs<M>,
    stores: Stores,
    buffers: M::WriteOnly<BlockBuffers>,
    floor: M::WriteOnly<RollbackFloor>,
    /// The resume point [`Indexer::reorg`] resolved, which the update's index run consumes.
    resume: M::WriteOnly<Option<ResumePoint>>,
    /// Where dependents recompute from in this update ([`Indexer::compute_start`]).
    compute_start: M::WriteOnly<Lengths>,
    /// The lengths of the indexed data: the stores' checkpoint once the ingestion in flight ends.
    lengths: M::WriteOnly<Lengths>,
    /// The outcome of the update's stores ingestion and checkpoint, running in the background.
    ingestion: M::WriteOnly<Option<Receiver<Result<()>>>>,
    /// Whether the next resume reads back the newest blocks' positions: set at import, as a node
    /// that crashed while bitviewd was stopped can have moved them unseen.
    recheck_newest: M::WriteOnly<bool>,
    state: Arc<State>,
}

/// Where the node's active chain leaves this index: the lengths to resume at and the hash of the
/// block before them.
struct ResumePoint {
    lengths: Lengths,
    prev_hash: Option<BlockHash>,
}

fn write_xor_marker(path: &Path, source_xor: XORBytes) -> Result<()> {
    debug_assert!(Exit::is_locked(), "source marker written outside the exit lock");
    let pending = path.join("xor.pending");
    fs::write(&pending, *source_xor)?;
    fs::rename(&pending, path.join("xor.dat"))?;
    Ok(())
}

fn read_block_hash_at(reader: &Reader, position: BlkPosition) -> Result<BlockHash> {
    let bytes = reader.read_raw_bytes(position, Header::SIZE)?;
    let header: Header = consensus::deserialize(&bytes)?;
    Ok(BlockHash::from(header.block_hash()))
}

/// Whether the blk record at `position` still holds `hash`: not once its file is gone or too short
/// to reach it.
fn holds_block(reader: &Reader, position: BlkPosition, hash: &BlockHash) -> Result<bool> {
    match read_block_hash_at(reader, position) {
        Ok(found) => Ok(found == *hash),
        Err(Error::IO(e)) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::UnexpectedEof) => {
            Ok(false)
        }
        Err(e) => Err(e),
    }
}

impl<M: StorageMode> Indexer<M> {
    /// The published tip's hash, recorded with the published lengths: never ahead of what reads
    /// can see, though the indexer appends blocks before every plugin computes them.
    pub fn tip_blockhash(&self) -> BlockHash {
        self.state.pin().tip()
    }

    /// The hash and timestamp of the last block `lengths` cover (defaults pre-genesis).
    fn tip_of(&self, lengths: &Lengths) -> (BlockHash, Timestamp) {
        lengths
            .last_height()
            .map(|height| {
                (
                    self.vecs.blocks.blockhash.collect_one(height).unwrap_or_default(),
                    self.vecs.blocks.timestamp.collect_one(height).unwrap_or_default(),
                )
            })
            .unwrap_or_default()
    }

    /// Pins the published state; never waits.
    pub fn pin(&self) -> SafeLengths {
        self.state.pin()
    }

    pub fn reader(&self) -> &Reader {
        &self.reader
    }

    #[inline]
    pub fn vecs(&self) -> &Vecs<M> {
        &self.vecs
    }

    #[inline]
    pub fn stores(&self) -> &Stores {
        &self.stores
    }
}

impl<M: StorageMode> Traversable for Indexer<M>
where
    Vecs<M>: Traversable,
{
    fn to_tree_node(&self) -> TreeNode {
        self.vecs.to_tree_node()
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.vecs.iter_any_exportable()
    }

    fn iter_any_stored(&self) -> impl Iterator<Item = &dyn AnyStoredVec> {
        self.vecs.iter_any_stored()
    }

    fn iter_any_stored_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStoredVec> {
        self.vecs.iter_any_stored_mut()
    }

    fn iter_any_visible(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.vecs.iter_any_visible()
    }

    fn collect_series_metadata<'a>(
        &'a self,
        path_fragments: &mut Vec<bitview_traversable::MetadataFragment>,
        metadata: &mut BTreeMap<&'a str, Vec<bitview_traversable::MetadataFragment>>,
    ) {
        self.vecs
            .collect_series_metadata(path_fragments, metadata);
    }
}

impl Indexer {
    /// Whether the data of `context` holds a block, by its last checkpoint: a start that ended before its first one left
    /// folders and none. Opens nothing.
    pub fn has_blocks(context: ImportContext<'_>) -> bool {
        Stores::has_blocks(&STORAGE.path(context))
    }

    /// Imports and validates an indexer for writing against `reader`, without contacting the
    /// node: the first index run reconciles the local tip with the active chain.
    ///
    /// Any reset happens before this function returns, after all handles from
    /// the failed import attempt have been dropped. The bootstrap holds the shutdown lock around
    /// the import, so a reset never leaves a half-deleted directory that validation could accept.
    pub fn import(context: ImportContext<'_>, reader: &Reader) -> Result<Self> {
        reader.check_source()?;
        STORAGE.import_with_recovery(context, || Self::import_inner(context, reader))
    }

    fn import_inner(context: ImportContext<'_>, reader: &Reader) -> Result<Self> {
        let plugin_path = STORAGE.path(context);

        let i = Instant::now();
        let vecs = Vecs::import(&plugin_path, STORAGE.schema_version(), reader)?;
        info!("Loaded indexer vectors in {:.2?}", i.elapsed());
        if let Some(genesis) = vecs.blocks.blockhash.collect_one(Height::ZERO)
            && *genesis != reader.chain().network.chain_hash().to_bytes()
        {
            return Err(Error::Internal(
                "indexed genesis belongs to another network: use its own --bitviewdir",
            ));
        }

        let i = Instant::now();
        let stores = Stores::import(&plugin_path, STORAGE.schema_version())?;
        info!("Loaded indexer state in {:.2?}", i.elapsed());

        let mut indexer = Self {
            reader: reader.clone(),
            vecs,
            stores,
            buffers: BlockBuffers::default(),
            floor: RollbackFloor::load(&plugin_path)?,
            resume: None,
            compute_start: Lengths::default(),
            lengths: Lengths::default(),
            ingestion: None,
            recheck_newest: true,
            state: Arc::default(),
        };

        let lengths = indexer.recover()?;
        indexer.validate_import(&plugin_path, &lengths)?;
        indexer.lengths = lengths;
        // Dependents' rows beside an empty indexer (deleted, reset or not yet indexed) can't be
        // vouched for: removed now, inside the import's lock and before any of them opens, so
        // each restarts from its own empty data and resumes from it. A kill during the removal
        // repeats it, as the indexer is still empty.
        if lengths.height.is_zero() {
            PluginStorage::remove_plugin_data(
                context,
                |name| name == ID.as_str(),
                "the indexer starts from genesis",
            )?;
        }
        // Publish the floor a previous run left: rows past it may come from orphaned blocks.
        // While serving stores or `h2i` are deferred (an interrupted from-zero sync or deep-reorg
        // rebuild), keep published empty so HTTP queries never observe incomplete stores.
        let deferred = indexer.stores.is_serving_deferred() || indexer.stores.is_h2i_deferred();
        let published = if deferred {
            Lengths::default()
        } else {
            indexer.floored(lengths)
        };
        // The stores hold `lengths`: a lower floor leaves their views unavailable.
        let unspent = (!deferred && published == lengths)
            .then(|| indexer.stores.addr_unspent_views());
        indexer
            .state
            .finish_update(published, indexer.tip_of(&published), unspent, None);
        Ok(indexer)
    }

    /// Brings the vectors to the stores' checkpoint ([`stores::StoresCheckpoint`]). Anything that
    /// stopped a commit or a rollback midway (a kill, a panic, a failed write, an exit while the
    /// stores ingest) left the vectors above it: rolled back here, with the rollback floor, so
    /// dependents recompute too.
    fn recover(&mut self) -> Result<Lengths> {
        let committed = self.stores.committed()?;
        let h2i_deferred = self.stores.is_h2i_deferred();
        if h2i_deferred {
            self.vecs.reset_deferred_h2i_vecs()?;
            if !committed.height.is_zero() {
                self.stores.check_saved_h2i_spools()?;
            }
        }
        if self.vecs.holds_for(&committed, h2i_deferred) {
            return Ok(committed);
        }
        if h2i_deferred {
            // An interrupted Stage 1 write while `h2i` is deferred: reset cleanly to genesis so
            // all 128 h2i spools and vectors restart in lockstep.
            warn!(
                "Indexer vectors out of step with checkpoint at {} while h2i_deferred: resetting to genesis",
                committed.height
            );
            let genesis = Lengths::default();
            self.floor.lower_to(genesis.height)?;
            self.stores.reset_deferred_h2i_state()?;
            self.stores.checkpoint(&genesis)?;
            self.vecs.rollback_if_needed(&genesis)?;
            self.vecs.write(&genesis)?;
            return Ok(genesis);
        }
        let height = self.vecs.next_height();
        warn!(
            "Indexer vectors at {height} past the stores' checkpoint at {}: rolling them back",
            committed.height
        );
        self.floor.lower_to(committed.height)?;
        // Vectors that all hold one height's rows finished their write: the stores may hold any
        // part of the rows above the checkpoint (a death while they ingested or undid them), and
        // the undo writes only what differs. Otherwise the vectors' write (or truncation) stopped
        // midway, with the stores at the checkpoint.
        if height > committed.height
            && Lengths::at(height, &self.vecs).is_some_and(|top| self.vecs.holds(&top))
        {
            self.stores.rollback_if_needed(&self.vecs, &committed)?;
            self.stores.ingest_changes()?;
        }
        self.vecs.rollback_if_needed(&committed)?;
        self.vecs.write(&committed)?;
        if !self.vecs.holds(&committed) {
            warn!(
                "Indexer vectors end below the stores' checkpoint at {}",
                committed.height
            );
            return Err(Error::InvalidData(
                "Indexer vectors end below the stores' checkpoint",
            ));
        }
        Ok(committed)
    }

    /// Checks the data that holds `lengths` against the node; or [`Error::InvalidData`] naming
    /// the failed check, which rebuilds the indexer. An empty indexer first records the node's
    /// mask beside it.
    fn validate_import(&self, plugin_path: &Path, lengths: &Lengths) -> Result<()> {
        let reader = &self.reader;
        // The node's mask, recorded beside the data indexed from its blocks.
        match XORBytes::read(plugin_path) {
            Ok(None) if lengths.height.is_zero() => {
                write_xor_marker(plugin_path, reader.xor_bytes())?
            }
            Ok(Some(marker)) if marker == reader.xor_bytes() => {}
            Ok(_) | Err(Error::WrongLength { .. }) => {
                return Err(Error::InvalidData(
                    "Indexer block source marker is missing, invalid, or changed",
                ));
            }
            Err(error) => return Err(error),
        }

        let blockhash = &self.vecs.blocks.blockhash;
        if blockhash.is_empty() {
            return Ok(());
        }

        // Below the newest blocks, which a node's crash can move and a resume reads back: a
        // different block source still shows there.
        let height = Height::from(blockhash.len().saturating_sub(RECHECKED_BLOCKS + 1));
        let hash = blockhash.collect_one(height).expect("indexed height");
        let Some(position) = self.vecs.blocks.position.collect_one(height) else {
            return Err(Error::InvalidData("Indexer block position is missing"));
        };
        if read_block_hash_at(reader, position)? != hash {
            return Err(Error::InvalidData(
                "Indexer block positions belong to a different block source",
            ));
        }

        Ok(())
    }

    /// `lengths`, lowered to the rollback floor when one lies below them.
    fn floored(&self, lengths: Lengths) -> Lengths {
        match self.floor.height() {
            Some(floor) if floor < lengths.height => {
                Lengths::at(floor, &self.vecs).unwrap_or_default()
            }
            _ => lengths,
        }
    }

    /// Where dependents recompute from in this update: the indexer's resume point, lowered to
    /// the rollback floor, fixed from the index run until the next one. Publication only guards
    /// readers: a plugin lowering it (to rewrite its own rows) never moves the others' start.
    pub fn compute_start(&self) -> Lengths {
        self.compute_start
    }

    /// The lengths every store holds rows for, committed before any background ingestion in
    /// flight: callers may read [`Self::stores`] below these lengths without racing it.
    pub fn stores_lengths(&self) -> Result<Lengths> {
        self.stores.readable_lengths()
    }

    /// Waits for the last stores ingestion and its checkpoint, returning its outcome.
    fn finish_ingestion(&mut self) -> Result<()> {
        self.ingestion.take().map_or(Ok(()), |ingested| {
            ingested
                .recv()
                .unwrap_or(Err(Error::Internal("Indexer stores ingestion panicked")))
        })
    }

    fn resume_point(&mut self) -> Result<ResumePoint> {
        self.finish_ingestion()?;
        self.vecs.db().sync_bg_tasks()?;
        let recheck_newest = mem::take(&mut self.recheck_newest);
        let client = self.reader.client();
        let blockhash = &self.vecs.blocks.blockhash;

        let Some(tip) = Height::from(blockhash.len()).decremented() else {
            client.wait_for_synced_node()?;
            return Ok(ResumePoint {
                lengths: Lengths::default(),
                prev_hash: None,
            });
        };
        // Rollback sim: do not remove
        // let tip = tip.decremented().unwrap();
        let hash_at = |height| blockhash.collect_one(height).expect("indexed height");

        // A node behind our tip (restarting, reindexing, back from a crash) would look like a
        // reorg to its height; one whose chain left ours below our tip is one.
        let node_height = client.wait_for_node_at(tip, hash_at)?;
        // Down our own hashes, not the node's parent links: a block the node lost in a crash
        // and the network orphaned since is unknown to it.
        let mut height = tip;
        while !client.is_in_best_chain(&hash_at(height))? {
            height = height.decremented().ok_or(Error::NotFound(
                "Reached genesis without finding main chain".into(),
            ))?;
        }
        // Back from a crash, Core writes the blocks it lost again from its last flushed file size,
        // in the order they come back: ours above the height it came back at may have moved, and,
        // first after a start, the newest, in case it came back while we were stopped.
        let mut from = node_height.incremented();
        if recheck_newest {
            let newest = blockhash.len().saturating_sub(RECHECKED_BLOCKS);
            from = from.min(Height::from(newest));
        }
        let mut next = height.incremented();
        if from < next {
            self.reader.close_blk_files();
        }
        let positions = self.vecs.blocks.position.collect_range(from, next);
        for (height, position) in (u32::from(from)..).map(Height::from).zip(positions) {
            if !holds_block(&self.reader, position, &hash_at(height))? {
                warn!("Block {height} moved in the node's block files: indexing it again");
                next = height;
                break;
            }
        }
        debug_assert_eq!(self.lengths.height, Height::from(blockhash.len()));
        let (lengths, prev_hash) = if next == self.lengths.height {
            (self.lengths, next.decremented().map(hash_at))
        } else if self.stores.is_h2i_deferred() {
            warn!(
                "Reorg detected during deferred h2i catch-up (from {} to {next}): restarting from genesis",
                self.lengths.height
            );
            (Lengths::default(), None)
        } else {
            warn!("Reorg detected: rolling back from {} to {next}", self.lengths.height);
            let lengths = Lengths::at(next, &self.vecs)
                .ok_or(Error::Internal("Missing indexer rollback lengths"))?;
            (lengths, next.decremented().map(hash_at))
        };
        Ok(ResumePoint { lengths, prev_hash })
    }

    /// The lengths a reorg rolls back to: some only when the node's active chain orphaned blocks
    /// this index holds. The update's index run resumes from the same point, without resolving
    /// it again.
    pub fn reorg(&mut self) -> Result<Option<Lengths>> {
        let resume = self.resume_point()?;
        let starting_lengths = resume.lengths;
        self.resume = Some(resume);
        Ok((starting_lengths.height < self.lengths.height).then_some(starting_lengths))
    }

    /// Rolls back to `starting_lengths`, first publishing the prefix below them once no reader
    /// holds a later publication. Callers hold the exit lock.
    pub fn roll_back_to(&mut self, starting_lengths: &Lengths) -> Result<()> {
        let local_height = self.lengths.height;
        if local_height == starting_lengths.height {
            return Ok(());
        }
        if local_height < starting_lengths.height {
            return Err(Error::Internal("Cannot roll back beyond local state"));
        }
        self.floor.lower_to(starting_lengths.height)?;
        if self.stores.will_invalidate_frozen(starting_lengths) {
            // Deep reorg below a frozen boundary: drop published state to empty before
            // invalidation so HTTP readers see 503 StateUpdating until rebuild finishes.
            self.state.lower_before(
                &Lengths::default(),
                (BlockHash::default(), Timestamp::default()),
            );
        } else {
            self.state
                .lower_before(starting_lengths, self.tip_of(starting_lengths));
        }

        // The checkpoint first: the rows above it are uncommitted from here, and a start that
        // finds the vectors still holding them finishes the undo ([`Self::recover`]).
        self.stores.checkpoint(starting_lengths)?;
        self.stores
            .rollback_if_needed(&self.vecs, starting_lengths)?;
        self.stores.ingest(&|| Ok(()))?;
        self.vecs.rollback_if_needed(starting_lengths)?;
        self.vecs.write(starting_lengths)?;
        self.lengths = *starting_lengths;
        Ok(())
    }

    /// Joins what an update leaves running beside the plugins that follow it (the stores'
    /// ingestion and compaction, the vectors' background tasks, freeing the indexed blocks), so
    /// that the bench's serial recompute counts it in the indexer's step.
    #[cfg(feature = "bench-cpu")]
    pub fn wait_for_background(&mut self) -> Result<()> {
        self.finish_ingestion()?;
        self.vecs.db().sync_bg_tasks()?;
        block_freer::drain();
        self.stores.wait_for_compaction()
    }

    fn index_inner(&mut self, context: UpdateContext<'_>) -> Result<()> {
        let exit = context.exit();
        let reader = self.reader.clone();
        reader.check_source()?;

        let ResumePoint {
            lengths: starting_lengths,
            prev_hash,
        } = match self.resume.take() {
            Some(resume) => resume,
            None => self.resume_point()?,
        };

        let lock = exit.lock();
        self.roll_back_to(&starting_lengths)?;
        drop(lock);
        self.compute_start = self.floored(starting_lengths);

        let end = reader.client().get_last_height()?;
        let last = HalvingEpoch::last_height();
        if end > last {
            return Err(Error::OutOfRange(
                format!(
                    "Core's tip {end} is past height {last}, the last whose halving epoch fits \
                     the u8 halving_epoch index"
                )
                .into(),
            ));
        }
        let remaining = (*end).saturating_sub(*starting_lengths.height);

        // Defer the 18 write-only serving stores AND `h2i0..7` address resolution on from-zero
        // catch-ups: Stage 1 spools `(addr_hash, txout_index, payload)` into 128 radix partitions
        // with zero `h2i` lookups/compactions, then Pass 2 resolves canonical TypeIndexes and
        // builds static `h2i_frozen_{0..7}.bin` in one sequential pass before Pass 3 builds serving.
        if (!self.stores.is_serving_deferred() || !self.stores.is_h2i_deferred())
            && starting_lengths.height.is_zero()
            && remaining >= CATCH_UP_BLOCKS
        {
            let _lock = exit.lock();
            if !self.stores.is_serving_deferred() {
                self.stores.set_serving_deferred(true)?;
            }
            if !self.stores.is_h2i_deferred() {
                self.stores.set_h2i_deferred(true)?;
            }
            info!(
                "Indexer deferring serving stores + h2i for from-zero catch-up ({remaining} blocks)"
            );
        }

        if self.stores.is_h2i_deferred() && starting_lengths.height.is_zero() {
            self.stores.enable_cuckoo_utxos();
        }

        if self.stores.is_h2i_deferred() {
            self.stores.open_h2i_spool(remaining)?;
            // `h2i` is deferred: skip allocating the 512 MiB catch-up `AddressCache`.
            self.buffers.continue_from(prev_hash, 0);
        } else {
            self.buffers.continue_from(prev_hash, remaining);
        }

        let mut lengths = starting_lengths;
        let mut pending_blocks = 0;
        let mut pending_records = 0;

        let export = move |stores: &mut Stores,
                           vecs: &mut Vecs,
                           lengths: &Lengths,
                           write_checkpoint: bool|
              -> Result<()> {
            let i = Instant::now();
            let _lock = exit.lock();
            // The stores write their tables beside the vectors and publish them only once the
            // vectors hold every row they come from, the order a start's recovery relies on.
            let vectors = RwLock::new(false);
            let mut written = vectors.write().unwrap();
            let h2i_deferred = stores.is_h2i_deferred();
            thread::scope(|s| -> Result<()> {
                let stores_res = s.spawn(|| {
                    stores.ingest(&|| match vectors.read() {
                        Ok(written) if *written => Ok(()),
                        _ => Err(Error::Internal("Indexer vectors failed to write")),
                    })
                });
                let vecs_res = vecs.write_for(lengths, h2i_deferred);
                *written = vecs_res.is_ok();
                drop(written);
                debug!("Vecs exported in {:?}", i.elapsed());
                let stores_res = stores_res.join().unwrap();
                vecs_res.and(stores_res)
            })?;
            if write_checkpoint {
                stores.checkpoint(lengths)?;
            }
            info!("Saved indexer data in {:.2?}", i.elapsed());
            Ok(())
        };

        let mut readers = Readers::new(&self.vecs);

        let vecs = &mut self.vecs;
        let stores = &mut self.stores;
        let buffers = &mut self.buffers;

        // Asks Core for the chain, which waits as long as Core is away: before the guard below, so
        // a stop never waits for it.
        let blocks = reader.after(prev_hash, end)?;

        // While CuckooUtxos holds all live UTXOs in RAM, keep an ExitGuard across the block loop
        // and final drain+checkpoint so Ctrl+C breaks cleanly and persists live UTXOs instead of
        // letting the shutdown thread exit before drain runs (which would lose checkpoint progress).
        let cuckoo_exit_lock = stores.has_cuckoo_utxos().then(|| exit.lock());
        let h2i_deferred = stores.is_h2i_deferred();
        if h2i_deferred {
            context.progress().begin(*starting_lengths.height);
        }

        for block in blocks {
            if cuckoo_exit_lock.is_some() && exit.is_shutting_down() {
                break;
            }
            let block = match block {
                Ok(block) => block,
                // Without a first block there is nothing to compute.
                Err(e) if lengths.height.is_zero() => return Err(e),
                Err(e) => {
                    // A chain break, parse failure or missing block: the blocks indexed so far
                    // are saved below and the next update resumes after them.
                    error!("Reader stream stopped early: {e}");
                    break;
                }
            };
            let height = block.height();
            debug_assert_eq!(lengths.height, height);

            if h2i_deferred {
                context.progress().set(*height, *end);
            }
            if unlikely(height.is_multiple_of(100)) {
                // (A walk over the whole chain has its own line every ten seconds, not 9,000 of these.)
                if h2i_deferred {
                    debug!("Indexing block {height}...");
                } else {
                    info!("Indexing block {height}...");
                }
            }

            vecs.blocks.position.push(block.position());

            let mut processor = BlockProcessor {
                block: &block,
                height,
                lengths: &mut lengths,
                vecs,
                stores,
                readers: &readers,
            };

            processor.process_block_metadata()?;

            let txs = processor.compute_txids()?;
            processor.push_block_size_and_weight(&txs);

            let BlockBuffers {
                inputs,
                addresses,
                outputs,
                analyzed_outputs,
                analyses,
                ..
            } = &mut *buffers;
            let (txins_result, txouts_result) = join_reads(
                &txs,
                || inputs.resolve(&processor, &txs),
                || processor.process_outputs(&txs, addresses, outputs),
            );
            let txins = txins_result?;
            txouts_result?;

            let tx_count = block.txdata.len();
            let input_count = txins.len();
            let output_count = outputs.len();

            processor.analyze_and_finalize_transactions(
                txs,
                outputs,
                analyzed_outputs,
                txins,
                addresses,
                analyses,
            )?;

            processor
                .lengths
                .add_block(tx_count, input_count, output_count);
            buffers.finish_block(*block.hash());
            block_freer::free(block);
            pending_blocks += 1;
            pending_records += tx_count + input_count + output_count;

            let max_pending = if stores.has_cuckoo_utxos() {
                DEFERRED_MAX_PENDING_RECORDS
            } else {
                MAX_PENDING_RECORDS
            };
            if height != 0
                && height % EXPORT_HEIGHT_INTERVAL == 0
                && pending_records >= max_pending
            {
                debug!("Export batch: {pending_blocks} blocks, {pending_records} records");
                drop(readers);
                let write_checkpoint = !stores.has_cuckoo_utxos();
                export(stores, vecs, &lengths, write_checkpoint)?;
                readers = Readers::new(vecs);
                pending_blocks = 0;
                pending_records = 0;
            }
        }

        drop(readers);

        // (Every start then says that it computes, not only one that read the whole chain.)
        if lengths.height > end {
            context.progress().set(*end, *end);
        }

        if pending_blocks == 0
            && !self.stores.is_serving_deferred()
            && !self.stores.is_h2i_deferred()
        {
            self.lengths = lengths;
            return Ok(());
        }

        if self.stores.is_serving_deferred() || self.stores.is_h2i_deferred() {
            let had_cuckoo = self.stores.has_cuckoo_utxos();
            if pending_blocks > 0 || had_cuckoo {
                if had_cuckoo {
                    debug_assert!(cuckoo_exit_lock.is_some());
                    let t = Instant::now();
                    // Every other store is deferred while CuckooUtxos is active (checked in drain).
                    // `cuckoo_exit_lock` stays held from before the block loop through checkpoint,
                    // flushing `h2i_spool_lens.dat` atomically alongside `stores/lengths`.
                    self.vecs.write_for(&lengths, self.stores.is_h2i_deferred())?;
                    self.stores.drain_cuckoo_utxos(&self.vecs, &lengths)?;
                    self.stores.checkpoint(&lengths)?;
                    info!("Saved indexer data + drained CuckooUtxos in {:.2?}", t.elapsed());
                } else {
                    export(&mut self.stores, &mut self.vecs, &lengths, true)?;
                }
            }
            self.stores.close_h2i_spool();
            drop(cuckoo_exit_lock);
            self.lengths = lengths;
            exit.check()?;
            let mut a2u_built = false;
            if self.stores.is_h2i_deferred() {
                let final_lengths = self.stores.bulk_resolve_h2i(&mut self.vecs, &lengths, exit)?;
                {
                    let _lock = exit.lock();
                    self.vecs.write(&final_lengths)?;
                    self.stores.checkpoint(&final_lengths)?;
                    self.stores.set_h2i_deferred(false)?;
                }
                lengths = final_lengths;
                self.lengths = final_lengths;
                a2u_built = true;
            }
            exit.check()?;
            if self.stores.is_serving_deferred()
                && self
                    .stores
                    .bulk_build_serving(&self.vecs, &lengths, a2u_built, exit)?
            {
                let _lock = exit.lock();
                self.stores.set_serving_deferred(false)?;
            }
            return Ok(());
        }

        // One lock from the vectors' write to the stores' checkpoint: a quit waits for both, so
        // it never leaves the vectors ahead of the stores.
        let lock = exit.lock();
        self.vecs.write(&lengths)?;
        let commit = self.stores.take_commit(lengths);
        self.lengths = lengths;

        // Ingestion runs beside the dependents' compute, and the commit waits for it; the
        // vectors' compaction runs after the update, off the publication path.
        let (done, ingested) = bounded(1);
        self.ingestion = Some(ingested);
        self.vecs.db().run_bg(move |_| {
            let _lock = lock;
            let i = Instant::now();
            let result = commit();
            if result.is_ok() {
                info!("Saved indexer data in {:.2?}", i.elapsed());
            }
            if let Err(SendError(Err(error))) = done.send(result) {
                error!("Indexer stores ingestion failed after its update ended: {error}");
            }
            Ok(())
        });

        Ok(())
    }

    /// Runs `rewrite`, which changes rows past `height` in place (a plugin's rollback landing
    /// below where it resumes, a truncation, or a reset), after publishing the prefix below
    /// `height` and waiting until no reader holds a later publication: every destructive
    /// rewrite goes through here. A no-op lowering never waits. The rollback floor stays: a
    /// plugin rewriting its own rows invalidates no chain.
    pub fn rewrite_from<T>(
        &self,
        height: Height,
        rewrite: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        let lengths = Lengths::at(height, &self.vecs).unwrap_or_default();
        self.state.lower_before(&lengths, self.tip_of(&lengths));
        rewrite()
    }

    /// Finishes the indexer's own writes and returns the lengths a commit publishes.
    pub fn prepare_commit(&mut self) -> Result<Lengths> {
        self.finish_ingestion()?;
        Ok(self.lengths)
    }

    /// Publishes `lengths` from [`Self::prepare_commit`] as the pipeline-wide safe-lengths
    /// snapshot, with the plugins' `snapshot` of them. A `complete` update (every plugin
    /// computed) that added blocks also clears the rollback floor. One that only rolled back
    /// keeps it: the plugins cut their rows in memory and write them with their next ones, so
    /// until then their files hold the replaced blocks' rows.
    pub fn publish(
        &mut self,
        lengths: Lengths,
        complete: bool,
        snapshot: ReadSnapshot,
    ) -> Result<()> {
        if self.stores.is_serving_deferred() || self.stores.is_h2i_deferred() {
            return Ok(());
        }
        // `prepare_commit` waited for the stores' ingestion: they hold exactly `lengths`.
        let unspent = self.stores.addr_unspent_views();
        self.state
            .finish_update(lengths, self.tip_of(&lengths), Some(unspent), Some(snapshot));
        if complete && self.compute_start.height < lengths.height {
            self.floor.clear()?;
        }
        Ok(())
    }
}

impl ReadOnlyClone for Indexer {
    type ReadOnly = Indexer<Ro>;

    fn read_only_clone(&self) -> Indexer<Ro> {
        Indexer {
            reader: self.reader.clone(),
            vecs: self.vecs.read_only_clone(),
            stores: self.stores.clone(),
            buffers: (),
            floor: (),
            resume: (),
            compute_start: (),
            lengths: (),
            ingestion: (),
            recheck_newest: (),
            state: self.state.clone(),
        }
    }
}

impl<M: StorageMode> Plugin for Indexer<M>
where
    Self: Traversable + Send + Sync,
{
    fn storage(&self) -> PluginStorage {
        STORAGE
    }
}

impl ComputePlugin for Indexer {
    type Dependencies<'a> = ();

    fn database(&self) -> Option<&Database> {
        Some(self.vecs.db())
    }

    fn compute_state(
        &mut self,
        (): Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        self.index_inner(context)
    }
}
