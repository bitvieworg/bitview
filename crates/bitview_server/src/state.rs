use std::{path::PathBuf, sync::Arc, time::Instant};

use bitview_query::AsyncQuery;
#[cfg(feature = "full-api")]
use bitview_rpc::Client;
use derive_more::Deref;
use jiff::Timestamp;
use tokio::sync::Semaphore;

#[cfg(feature = "full-api")]
use crate::{gates::LongReads, prepared_json::PreparedJson};
use crate::{CdnCacheMode, series_bodies::SeriesBodies, served::Answers};

/// One request's state: its query (carrying the request deadline) over the server's shared state.
#[derive(Clone, Deref)]
pub struct AppState {
    pub query: AsyncQuery,
    #[deref]
    shared: Arc<SharedState>,
}

/// Immutable for the server's lifetime: cloned per request as one `Arc`.
pub struct SharedState {
    /// Chain reads (tip, blocks, transactions, addresses): as many at once as there are cores.
    pub chain_query: Arc<Semaphore>,
    /// Mempool reads that take a worker: as many, apart, so neither kind waits behind the other.
    #[cfg(feature = "full-api")]
    pub mempool_query: Arc<Semaphore>,
    /// Long reads: a few of each kind at once, and a few of all kinds together, apart from chain reads.
    #[cfg(feature = "full-api")]
    pub long_reads: LongReads,
    /// Oracle reads (searches, histograms at a height or a day), which read every output of their
    /// blocks: one at a time, waiting apart from other reads.
    #[cfg(feature = "full-api")]
    pub oracle_replays: Arc<Semaphore>,
    #[cfg(feature = "full-api")]
    pub raw_block_bodies: Arc<Semaphore>,
    #[cfg(feature = "full-api")]
    pub all_history_bodies: Arc<crate::api::mining::AllHistoryBodies>,
    #[cfg(feature = "full-api")]
    pub mempool_txid_bodies: Arc<Semaphore>,
    /// The whole queue and what changed over minutes.
    #[cfg(feature = "full-api")]
    pub mempool_queue_bodies: Arc<Semaphore>,
    /// Projected blocks, under 1 MB each.
    #[cfg(feature = "full-api")]
    pub mempool_block_bodies: Arc<Semaphore>,
    /// Block template diffs: small, except right after a block.
    #[cfg(feature = "full-api")]
    pub mempool_block_diff_bodies: Arc<Semaphore>,
    #[cfg(feature = "full-api")]
    pub broadcast_requests: Arc<Semaphore>,
    /// Transaction, block and address-history bodies: taken by the large ones only, once built.
    pub chain_bodies: Arc<Semaphore>,
    /// Where broadcasts go: the only requests that ask the node.
    #[cfg(feature = "full-api")]
    pub node: Client,
    pub series_bodies: Arc<SeriesBodies>,
    #[cfg(feature = "full-api")]
    pub utxo_set_query: Arc<Semaphore>,
    #[cfg(feature = "full-api")]
    pub utxo_set_bodies: Arc<Semaphore>,
    #[cfg(feature = "full-api")]
    pub urpd_query: Arc<Semaphore>,
    #[cfg(feature = "full-api")]
    pub urpd_bodies: Arc<Semaphore>,
    #[cfg(feature = "full-api")]
    pub mining_pools_body: Arc<PreparedJson>,
    pub started_at: Timestamp,
    pub started_instant: Instant,
    pub answers: Arc<Answers>,
    pub max_weight: usize,
    pub max_utxos: usize,
    pub cdn_cache_mode: CdnCacheMode,
    /// The operator's own files (`api::files`).
    pub files_path: PathBuf,
}

impl AppState {
    pub fn new(query: AsyncQuery, shared: SharedState) -> Self {
        Self {
            query,
            shared: Arc::new(shared),
        }
    }
}
