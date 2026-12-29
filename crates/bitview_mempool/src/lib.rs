//! One private mempool writer and a shared immutable read publication.
//!
//! Fetch, prepare, apply, resolve inputs, and build the graph on the writer.
//! Readers keep the last complete state until one atomic replacement publishes
//! its successor. The stores are copy-on-write (sharded maps, chunked vectors and queues): a
//! publication shares them, and a write copies only the shard or chunk it lands in, so one costs
//! what changed since the last. Transaction bodies are shared and use copy-on-write for fills.
//!
//! Maps keyed by txids, outpoints or addresses hash with std's `RandomState`: outsiders choose
//! those keys, and SipHash's per-process key stops crafted ones from colliding (HashDoS).

use std::{collections::HashMap, path::PathBuf, sync::Arc, time::Instant};

use arc_swap::ArcSwap;
use bitview_exit::Exit;
use bitview_rpc::Client;
use bitview_primitives::{MempoolEntryInfo, Timestamp, Txid};

mod api;
pub mod audit;
mod chain_waker;
mod driver;
mod json;
mod minutes;
mod queue;
mod read_only;
mod snapshot;
mod state;
mod steps;
mod stores;
mod template;
#[cfg(test)]
mod tests;

pub use api::{
    MempoolBlockSource, Mined, Outlook, PendingUtxos, PendingView, Pooled, PublishedTx, RbfForTx, RbfNode,
    ResolvedMempoolBlockDiff, Spends, Standing,
};
pub use chain_waker::ChainWaker;
pub use json::JsonBody;
pub use queue::{Chain, Queue, QueueSince, Said};
pub use read_only::ReadOnlyMempool;
use snapshot::Snapshot;
pub use state::ReadOnlyState;
pub use steps::prevouts::rpc_resolver;
pub use template::TipFacts;

use snapshot::Rebuilder;
use state::State;
use steps::TxRemoval;
use stores::{Middles, tx_graveyard::GraveyardFile};

/// Saves the graveyard of the last publication and its [`Middles`], from any thread (a shutdown's).
#[derive(Clone)]
pub struct GraveyardSaver {
    file: GraveyardFile,
    middles: PathBuf,
    read_only: ReadOnlyMempool,
}

impl GraveyardSaver {
    /// Nothing before the first publication: the last save stands.
    pub fn save(&self) {
        let published = self.read_only.load();
        let Some(pool) = published.pool.as_deref() else {
            return;
        };
        match self.file.save(&pool.graveyard, &pool.txs) {
            Ok(()) => tracing::info!(
                "Saved mempool graveyard and pool to {}",
                self.file.path().display()
            ),
            Err(error) => tracing::warn!(%error, "mempool graveyard: save failed"),
        }
        if let Err(error) = pool.middles.save(&self.middles) {
            tracing::warn!(%error, "mempool middles: save failed");
        }
    }
}

/// Single owner of the mutable pool and update pipeline.
pub struct Mempool {
    client: Client,
    state: State,
    rebuilder: Rebuilder,
    read_only: ReadOnlyMempool,
    unread_cycles: u8,
    /// Completed pairs held until a coherent listing can apply them.
    fetched: HashMap<Txid, (MempoolEntryInfo, bitcoin::Transaction)>,
    /// The last deciding cycle's listed transactions without a matching entry and body, each
    /// with whether it was logged as missed twice in a row.
    missed: HashMap<Txid, bool>,
    /// Whether that cycle held its publication back for them.
    held_back: bool,
    chain: ChainWaker,
    /// The last complete observation, withheld until the chain publishes its tip.
    withheld: Option<bitview_primitives::BlockHash>,
    /// Stamp taken at the last successful tip bracket, including withheld observations.
    observed_at: Option<Instant>,
    /// The same moment on the wall clock, which goes on while a machine sleeps.
    observed_time: Timestamp,
    /// Debug builds' check of each published template against Core, once driven.
    #[cfg(debug_assertions)]
    checker: Option<template::Checker>,
    /// The last run's saved graveyard, until this run's first publication ends it.
    last_save: Option<(GraveyardFile, Exit)>,
}

impl Mempool {
    pub fn new(client: &Client) -> Self {
        let first = ReadOnlyState::default();
        Self {
            client: client.clone(),
            state: State::default(),
            rebuilder: Rebuilder::default(),
            read_only: ReadOnlyMempool {
                observed: first.observed.clone(),
                current: Arc::new(ArcSwap::from_pointee(first)),
                audits: Arc::default(),
                queue: Arc::default(),
                queue_behind: Arc::default(),
            },
            unread_cycles: 0,
            fetched: HashMap::new(),
            missed: HashMap::new(),
            held_back: false,
            chain: ChainWaker::default(),
            withheld: None,
            observed_at: None,
            observed_time: Timestamp::default(),
            #[cfg(debug_assertions)]
            checker: None,
            last_save: None,
        }
    }

    /// Open permanent observations before starting the driver and HTTP server. The daemon keeps
    /// the sole writer; every read handle shares its immutable records. `observer` names this
    /// server as the one that saw them.
    pub fn keep_audits(&mut self, path: &std::path::Path, observer: String, exit: &bitview_exit::Exit) -> bitview_error::Result<audit::AuditStore> {
        let audits = audit::AuditStore::open(path, observer, exit)?;
        self.read_only.audits.store(Some(Arc::new(audits.reader())));
        Ok(audits)
    }

    /// Keeps the graveyard (RBF trees, removal reasons, first sightings) at `path` across clean
    /// restarts: read back now, its file gone with this run's first publication. Save it at
    /// shutdown with the returned handle, once `exit` is closed, and the pool with it: a restart
    /// then reuses the saved bodies for txids Core still lists. The [`Middles`] are kept beside it.
    pub fn keep_graveyard(&mut self, path: PathBuf, exit: &Exit) -> GraveyardSaver {
        let middles = path.with_file_name("middles");
        let file = GraveyardFile::new(path);
        let (graveyard, pool) = file.load();
        let followed = graveyard.followed(driver::GAP);
        self.state = State::restored(graveyard, pool);
        self.state.middles = Middles::load(&middles);
        if let Some((last, since)) = followed {
            self.observed_time = last;
            self.state.followed_since = since;
        }
        self.last_save = Some((file.clone(), exit.clone()));
        GraveyardSaver {
            file,
            middles,
            read_only: self.read_only.clone(),
        }
    }

    /// The handle the chain calls after each publication, to wake the driver.
    pub fn chain_waker(&self) -> ChainWaker {
        self.chain.clone()
    }

    pub fn read_only_clone(&self) -> ReadOnlyMempool {
        self.read_only.clone()
    }
}
