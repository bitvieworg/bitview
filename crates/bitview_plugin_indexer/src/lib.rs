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
    ComputePlugin, Group, ImportContext, MetadataFragment, Plugin, PluginId, PluginStorage, Sheet, UpdateContext,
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
    StorageMode, unlikely,
};

use constants::*;
use lengths::IndexerLengths as _;
use processor::{BlockBuffers, BlockProcessor};
use read_pool::join as join_reads;
use readers::Readers;
use rollback_floor::RollbackFloor;
use state::State;
use stores::{PARTITIONS, Stores, coins::Coins};
pub use constants::overwritten_tx_index;
pub use vecs::{InputRow, TxRow};
use vecs::{
    AddrsVecs, BlockCounters, TransactionCounts, TxFeatureFlags, Vecs,
};

#[macro_use]
mod macros;
mod also;
mod block_freer;
mod confirmed;
mod constants;
mod first_sync;
mod has;
mod lengths;
mod processor;
mod read_pool;
mod readers;
mod recount;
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
pub use processor::{
    transaction::analysis::policy::FIRST_V29_POLICY_HEIGHT,
    txout::{is_unspendable, op_return::is_rune},
};

pub use safe_lengths::SafeLengths;
pub use stores::UtxoKey;
pub use vecs::{BlockCount, BlockCounterVecs, FeatureVecs, FlagView};

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("indexer"), VERSION);
const EXPORT_HEIGHT_INTERVAL: usize = 100;
const MAX_PENDING_RECORDS: usize = 20_000_000;
pub const ID: PluginId = STORAGE.id();
/// The composition reimports after indexing more blocks than this, to release its startup memory, and the address cache
/// holds its catch-up size through such a pass. From zero, it is the first sync (first_sync.rs), whose table of unspent
/// outputs is 3.4 GB whatever the chain.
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

/// How many blocks up to `end` come after `lengths`.
fn blocks_after(lengths: &Lengths, end: Height) -> u32 {
    (*end).saturating_add(1).saturating_sub(*lengths.height)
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
    /// What the data of `context` holds, by its last checkpoint: `None` where opening it would begin again from genesis,
    /// as there is none, another version's, or only the folders of a start that ended before its first one. Opens
    /// nothing.
    pub fn stored(context: ImportContext<'_>) -> Option<Lengths> {
        Stores::stored(&STORAGE.path(context), STORAGE.schema_version())
    }

    /// The last block of [`Self::stored`].
    pub fn last_block(context: ImportContext<'_>) -> Option<Height> {
        Self::stored(context)?.last_height()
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
        let deferred = self.stores.is_h2i_deferred();
        if !deferred || !committed.height.is_zero() {
            // Coins saved before the checkpoint moved: a kill came before their removal, or an older
            // version, which doesn't know them, indexed again from genesis.
            Coins::forget(self.stores.stores_dir())?;
        }
        if deferred {
            return self.recover_first_sync(committed);
        }
        if self.vecs.holds(&committed) {
            return Ok(committed);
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

    /// Brings an unfinished first sync to its last save: from genesis when what it needs isn't
    /// there whole. While it reads the chain, `committed` is genesis and its coins' file is the
    /// save; then it is the checkpoint.
    fn recover_first_sync(&mut self, committed: Lengths) -> Result<Lengths> {
        self.vecs.reset_deferred_h2i_vecs()?;
        let (lengths, spools) = if committed.height.is_zero() {
            let saved = Coins::saved(self.stores.stores_dir())?;
            let (lengths, spools) = saved.unwrap_or((committed, [0; PARTITIONS]));
            // Vectors are written between two saves.
            self.vecs.rollback_if_needed(&lengths)?;
            self.vecs.write_for(&lengths, true)?;
            (lengths, Some(spools))
        } else {
            (committed, self.stores.spool_lens()?)
        };
        if let Some(spools) = spools
            && self.vecs.holds_for(&lengths, true)
            && self.stores.cut_spools(&spools)?
        {
            return Ok(lengths);
        }
        warn!(
            "The first sync's files don't match its save at {}: starting again from genesis",
            lengths.height
        );
        let genesis = Lengths::default();
        self.floor.lower_to(genesis.height)?;
        self.stores.reset_deferred_h2i_state()?;
        self.stores.checkpoint(&genesis)?;
        self.vecs.rollback_if_needed(&genesis)?;
        self.vecs.write(&genesis)?;
        Ok(genesis)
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

        // From the first block to the last below the newest, which a node's crash can move and a resume reads back. A
        // node that downloaded its blocks again has most of them elsewhere, not each: one alone could still be right.
        let last = blockhash.len().saturating_sub(RECHECKED_BLOCKS + 1);
        for height in (0..=4).map(|quarter| Height::from(last * quarter / 4)) {
            let hash = blockhash.collect_one(height).expect("indexed height");
            let Some(position) = self.vecs.blocks.position.collect_one(height) else {
                return Err(Error::InvalidData("Indexer block position is missing"));
            };
            if !holds_block(reader, position, &hash)? {
                return Err(Error::InvalidData(
                    "Indexer block positions belong to a different block source",
                ));
            }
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

    /// Readies the dependents to compute the chain on disk as it is, as an index run that finds no new block does, and
    /// returns whether it did: only where the node goes on from its last block, so readers can have it before the
    /// blocks that follow, and never the first part of a first sync.
    pub fn resume_as_is(&mut self, context: UpdateContext<'_>) -> Result<bool> {
        let client = self.reader.client();
        let Some(last) = self.lengths.last_height() else {
            return Ok(false);
        };
        if self.stores.is_serving_deferred()
            || self.stores.is_h2i_deferred()
            || self.vecs.recounted() < self.vecs.blocks.blockhash.len()
            || !client.goes_on_from(last, CATCH_UP_BLOCKS)
            || !client.is_in_best_chain(&self.tip_of(&self.lengths).0)?
        {
            return Ok(false);
        }
        info!("Serving the chain up to block {last}, then the blocks after it once Bitcoin Core has them all");
        self.compute_start = self.floored(self.lengths);
        context.progress().set(*last, *last);
        Ok(true)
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
        // The first block after a start is looked for where the node appends it, as any later one.
        if recheck_newest && next == tip.incremented() {
            let blocks = &self.vecs.blocks;
            let position = blocks.position.collect_one(tip).expect("indexed height");
            let size = blocks.size.collect_one(tip).expect("indexed height");
            self.reader.go_on_after(hash_at(tip), position, *size as usize);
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
            lengths: mut starting_lengths,
            prev_hash,
        } = match self.resume.take() {
            Some(resume) => resume,
            None => self.resume_point()?,
        };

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
        if !self.first_sync_holds(&starting_lengths, end)? {
            warn!(
                "An older version left the first sync unfinished at {}: starting again from genesis",
                starting_lengths.height
            );
            starting_lengths = Lengths::default();
        }

        let lock = exit.lock();
        self.roll_back_to(&starting_lengths)?;
        drop(lock);
        self.compute_start = self.floored(starting_lengths);
        self.recount(context)?;

        let remaining = blocks_after(&starting_lengths, end);
        if self.stores.is_h2i_deferred()
            || (starting_lengths.height.is_zero() && remaining >= CATCH_UP_BLOCKS)
        {
            return self.first_sync(end, context);
        }
        self.buffers.continue_from(prev_hash, remaining);

        let mut lengths = starting_lengths;
        let mut pending_blocks = 0;
        let mut pending_records = 0;

        let export = move |stores: &mut Stores, vecs: &mut Vecs, lengths: &Lengths| -> Result<()> {
            let i = Instant::now();
            let _lock = exit.lock();
            // The stores write their tables beside the vectors and publish them only once the
            // vectors hold every row they come from, the order a start's recovery relies on.
            let vectors = RwLock::new(false);
            let mut written = vectors.write().unwrap();
            thread::scope(|s| -> Result<()> {
                let stores_res = s.spawn(|| {
                    stores.ingest(&|| match vectors.read() {
                        Ok(written) if *written => Ok(()),
                        _ => Err(Error::Internal("Indexer vectors failed to write")),
                    })
                });
                let vecs_res = vecs.write(lengths);
                *written = vecs_res.is_ok();
                drop(written);
                debug!("Vecs exported in {:?}", i.elapsed());
                let stores_res = stores_res.join().unwrap();
                vecs_res.and(stores_res)
            })?;
            stores.checkpoint(lengths)?;
            info!("Saved indexer data in {:.2?}", i.elapsed());
            Ok(())
        };

        let mut readers = Readers::new(&self.vecs);

        let vecs = &mut self.vecs;
        let stores = &mut self.stores;
        let buffers = &mut self.buffers;

        for block in reader.after(prev_hash, end)? {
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

            if unlikely(height.is_multiple_of(100)) {
                info!("Indexing block {height}...");
            }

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
                &txs,
                outputs,
                analyzed_outputs,
                txins,
                addresses,
                analyses,
            );

            processor
                .lengths
                .add_block(tx_count, input_count, output_count);
            buffers.finish_block(*block.hash());
            block_freer::free(block);
            pending_blocks += 1;
            pending_records += tx_count + input_count + output_count;

            if height != 0
                && height % EXPORT_HEIGHT_INTERVAL == 0
                && pending_records >= MAX_PENDING_RECORDS
            {
                debug!("Export batch: {pending_blocks} blocks, {pending_records} records");
                drop(readers);
                export(stores, vecs, &lengths)?;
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

        if self.stores.is_serving_deferred() {
            if pending_blocks > 0 {
                export(&mut self.stores, &mut self.vecs, &lengths)?;
            }
            self.lengths = lengths;
            exit.check()?;
            let frozen = Height::from(lengths.height.saturating_sub(RECHECKED_BLOCKS as u32));
            return self.build_serving(frozen, false, exit);
        }
        if pending_blocks == 0 {
            self.lengths = lengths;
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

    /// Builds the serving stores the pass left out, the static ones for the blocks below `frozen`.
    fn build_serving(&mut self, frozen: Height, a2u_built: bool, exit: &Exit) -> Result<()> {
        if self
            .stores
            .bulk_build_serving(&self.vecs, &self.lengths, frozen, a2u_built, exit)?
        {
            let _lock = exit.lock();
            self.stores.set_serving_deferred(false)?;
        }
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

    fn place(&self) -> Vec<MetadataFragment> {
        vec![MetadataFragment::Sheet(Sheet::Transactions), MetadataFragment::Group(Group::OneByOne)]
    }

    fn also(&self) -> &'static [(&'static str, &'static str)] {
        also::ALSO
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
