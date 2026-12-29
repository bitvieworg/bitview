#![doc = include_str!("../README.md")]

#[cfg(feature = "full-api")]
use std::sync::mpsc::sync_channel;
use std::{
    fs, io,
    path::Path,
    sync::mpsc::channel,
    thread::{self, sleep},
    time::{Duration, Instant},
};

use bitview_query::AsyncQuery;
use bitview_server::{Server, ServerConfig, former_series};
use bitview_error::IoAt;
use bitview_exit::Exit;
use bitview_logger::{NOW, init, log_to, now};
#[cfg(feature = "full-api")]
use bitview_mempool::{Mempool, audit::AuditStore};
use bitview_plugin_indexer::{CATCH_UP_BLOCKS, Indexer};
use bitview_primitives::Height;
use bitview_reader::Reader;
use bitview_rpc::Client;
use tokio::runtime::Builder;
use tracing::{debug, error, info, warn};
use vecdb::{Budgeted, ReadOnlyClone};

/// Where a server takes other servers' block audits from, under its data directory; a macro so
/// the messages that name it are literals.
macro_rules! audit_imports {
    () => {
        "mempool/audit-imports"
    };
}

mod bootstrap;
mod config;
mod extended;
mod paths;
mod update;
mod whole_chain;

pub use bitview_plugin::{ImportContext, Progress, UpdateContext};
pub use bitview_query::{Error, QueryPluginSet, Result};
pub use bitview_server::set_build;
pub use bootstrap::bootstrap;
pub use config::{Config, DEFAULT_CACHE_BUDGET};
pub use extended::{Extended, Extends};

use bitview_plugin::{ComputePluginSet, PluginStorage};
use bootstrap::{check_room, wait_for_room};
use update::update;

/// How long an idle server waits for a new block before it does its idle work and asks again.
const TIP_INTERVAL: Duration = Duration::from_secs(1);

/// How long a synced node may go without a word from a peer before its mempool is read as it is: one without a network
/// never gets any.
#[cfg(feature = "full-api")]
const PEER_WAIT: Duration = Duration::from_secs(600);

/// How often an idle server reads what the next update will: an update a minute after the last
/// still finds it in memory, one ten minutes after mostly on disk.
#[cfg(feature = "full-api")]
const WARM_INTERVAL: Duration = Duration::from_secs(30);

/// How often a start says how far something is.
const SAY_EVERY: Duration = Duration::from_secs(10);

/// Fully resolved settings for one Bitview runner.
pub struct RunConfig {
    pub reader: Reader,
    /// HTTP server and data-directory settings.
    pub server: ServerConfig,
    /// Bytes of the shared vector cache ([`DEFAULT_CACHE_BUDGET`] unless configured).
    pub cache_budget: usize,
}

/// Runs the Bitview daemon process with the supplied composition: reads the
/// configuration file and arguments, initializes logging and the shutdown handler,
/// then serves until exit.
pub fn run<P>(import: impl FnMut(ImportContext<'_>, &Reader) -> bitview_error::Result<P>) -> Result<()>
where
    P: ComputePluginSet + ReadOnlyClone,
    P::ReadOnly: QueryPluginSet + 'static,
{
    let config = Config::import()?;

    init(None)?;
    // (A folder that can't be made yet is said, and waited for, once the node has named its chain.)
    if let Ok(Some(dir)) = config.logs_path() {
        let _ = log_to(&dir);
    }
    config.warn_ignored();
    if let Err(error) = raise_fd_limit() {
        warn!("Can't raise the open-file limit: {error}");
    }

    let exit = Exit::new();
    exit.install_signal_handlers();

    let result = run_with(&config, exit.clone(), import);
    // The day log and `/api/server/logs` end with what ended the run; the caller's stderr line
    // covers a failure before logging started.
    if let Err(error) = &result {
        error!(%error, "Fatal error");
    }
    // Past bootstrap, detached threads keep the databases open, so nothing dropped on the way
    // here joined their background work (the indexer's ingestion, a compaction): returning now
    // would end the process inside its critical section.
    exit.close();
    result
}

/// Raises the process's open-file soft limit for the daemon's stores and block
/// files. Only the soft limit, clamped to the hard limit: raising the hard limit
/// requires `CAP_SYS_RESOURCE` and would fail on containers and unprivileged
/// macOS processes.
///
/// Called before [`Config::connect`], whose reader sizes its open files by the limit.
pub fn raise_fd_limit() -> io::Result<()> {
    const TARGET_NOFILE: libc::rlim_t = 15_000;
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` fills the `rlimit` it is given.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let new_soft = limit.rlim_cur.max(TARGET_NOFILE).min(limit.rlim_max);
    if new_soft > limit.rlim_cur {
        limit.rlim_cur = new_soft;
        // SAFETY: `setrlimit` only reads the `rlimit` it is given.
        if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) } != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Runs one process-lifetime plugin composition with its settings and a
/// shutdown coordinator.
fn run_with<P>(
    config: &Config,
    exit: Exit,
    mut import: impl FnMut(ImportContext<'_>, &Reader) -> bitview_error::Result<P>,
) -> Result<()>
where
    P: ComputePluginSet + ReadOnlyClone,
    P::ReadOnly: QueryPluginSet + 'static,
{
    let runtime = Builder::new_multi_thread().enable_all().build()?;
    let (bind, port) = config.address();
    let site = runtime.block_on(Server::open(bind, port))?;

    let RunConfig {
        reader,
        server,
        cache_budget,
    } = connect(&exit);
    let client = reader.client().clone();
    client.insist();
    Budgeted::init_global(cache_budget)?;
    let import_context = ImportContext::new(&server.data_path, &exit);
    let progress = Progress::default();
    let update_context = UpdateContext::new(&exit, &progress);

    // Only the chain and price reads use the mempool: without them no driver runs.
    // The RBF trees, removal reasons and first sightings outlive restarts: the last publication's are saved at shutdown.
    // They are read beside the import, which they don't need.
    #[cfg(feature = "full-api")]
    let mempool = {
        let (mut mempool, exit) = (Mempool::new(&client), exit.clone());
        let path = server.data_path.join("mempool").join("graveyard");
        thread::spawn(move || {
            let graveyard = mempool.keep_graveyard(path, &exit);
            (mempool, graveyard)
        })
    };

    info!(target: NOW, "Loading the data, then reading the blocks it doesn't have yet");
    let plugins_path = PluginStorage::plugins_path(import_context);
    fs::create_dir_all(&plugins_path).at(&plugins_path)?;
    let (tip, chain) = client.get_tip_height_and_blocks_size()?;
    let mut plugins = thread::scope(|scope| {
        // Dropped with the bootstrap's end, which ends the telling.
        let (_running, over) = channel::<()>();
        let (progress, exit, is_mainnet) = (&progress, &exit, reader.chain().is_mainnet());
        scope.spawn(move || whole_chain::tell(progress, is_mainnet, &over, exit));
        bootstrap(
            import_context,
            |context| {
                let missing = Indexer::last_block(context).map_or(*tip + 1, |last| tip.saturating_sub(*last));
                check_room(&plugins_path, missing, chain)?;
                import(context, &reader)
            },
            update_context,
        )
    })?;

    #[cfg(feature = "full-api")]
    let (mut mempool, graveyard) = mempool.join().expect("the mempool's file reads or is set aside");
    #[cfg(feature = "full-api")]
    exit.register_cleanup(move || graveyard.save());
    #[cfg(feature = "full-api")]
    let mut audits = mempool.keep_audits(
        &server.data_path.join("mempool/audits"),
        // Who observed this server's audits, as other servers show them: `local` names nobody.
        server.public_url.as_ref().map_or_else(|| "local".into(), ToString::to_string),
        &exit,
    )?;
    #[cfg(feature = "full-api")]
    let audit_imports = server.data_path.join(audit_imports!());
    let start = Instant::now();
    #[cfg(feature = "full-api")]
    let query = AsyncQuery::build(&plugins, Some(mempool.read_only_clone()), former_series());
    #[cfg(not(feature = "full-api"))]
    let query = AsyncQuery::build(&plugins, None, former_series());
    info!("Series listed in {:.2?}", start.elapsed());

    // Beside the rest and done before the server answers: without the orphan list a block says it has none. If it fails,
    // affected rows use live caching until a complete scan is published.
    #[cfg(feature = "full-api")]
    let orphans = {
        let query = query.sync(bitview_query::Query::clone);
        thread::spawn(move || refresh_stale_blocks(&query))
    };
    #[cfg(feature = "full-api")]
    query.sync(bitview_query::Query::load_audits)?;

    record_node(&client, &query)?;
    let (data_path, logs_path) = (server.data_path.clone(), server.logs_path());
    record_data_bytes(&query, &data_path, &logs_path)?;

    // Before the server answers, the live oracle `/api/oracle/price` and `/api/oracle/live` read. The pay-to-key hashes
    // `/exposed` reads are built beside: a request that comes first waits for them.
    #[cfg(feature = "full-api")]
    {
        let start = Instant::now();
        query.sync(bitview_query::Query::warm_live_oracle)?;
        info!("Live oracle warmed in {:.2?}", start.elapsed());
        let query = query.sync(bitview_query::Query::clone);
        thread::spawn(move || {
            let start = Instant::now();
            match query.warm_p2pk_keys() {
                Ok(hashes) => info!("Pay-to-key hashes built: {hashes} in {:.2?}", start.elapsed()),
                Err(error) => warn!(%error, "Pay-to-key hashes not built: the first request for them does it"),
            }
        });
    }

    let site = runtime.block_on(site.prepare(&query, server))?;
    #[cfg(feature = "full-api")]
    orphans.join().expect("a failed read is logged");
    site.open();

    #[cfg(feature = "full-api")]
    let pool = mempool.read_only_clone();
    #[cfg(feature = "full-api")]
    let published = {
        // The indexer first; what it can't give (a parent above its tip, or a script it reads
        // from a block file that won't read), Core's UTXO set.
        let indexer = query.sync(|q| q.indexer_prevout_resolver());
        let node = bitview_mempool::rpc_resolver(client.clone());
        let resolver = move |holes: &[_]| {
            let mut resolved = indexer(holes);
            let rest: Vec<_> = holes
                .iter()
                .filter(|hole| !resolved.contains_key(*hole))
                .copied()
                .collect();
            resolved.extend(node(&rest));
            resolved
        };
        let chain = query.sync(bitview_query::Query::clone);
        let published = mempool.chain_waker();
        let templates = reader.chain().supports_block_template();
        let node = client.clone();
        thread::spawn(move || {
            // The payments a node saved when it stopped would pass for today's.
            let mut since = None;
            while matches!(node.is_current(), Ok(false)) {
                let since = since.get_or_insert_with(|| {
                    info!("The mempool is read once a peer has told Bitcoin Core of the newest blocks and it has them");
                    Instant::now()
                });
                // (Synced and not current: no peer.)
                if since.elapsed() >= PEER_WAIT && node.check_synced().is_ok() {
                    warn!("No peer has told Bitcoin Core anything yet: its mempool is read as it is, and may be from before it stopped");
                    break;
                }
                sleep(TIP_INTERVAL);
            }
            let facts = chain.clone();
            let tip_facts = move |tip: &_| {
                if !templates {
                    return None;
                }
                facts
                    .tip_facts(tip)
                    .inspect_err(|error| warn!(%error, %tip, "block template: the chain's facts at the tip"))
                    .ok()
            };
            mempool.start_with(resolver, || chain.tip_blockhash(), tip_facts);
        });
        published
    };
    #[cfg(feature = "full-api")]
    {
        let (pool, query) = (pool.clone(), query.sync(bitview_query::Query::clone));
        thread::spawn(move || pool.keep_queue(&query));
    }
    #[cfg(feature = "full-api")]
    {
        let (pool, minutes) = (pool.clone(), data_path.join("mempool/minutes"));
        thread::spawn(move || pool.keep_minutes(&minutes));
    }
    // On its own thread: a block arriving meanwhile never waits on the node's answers.
    #[cfg(feature = "full-api")]
    let stale_blocks = {
        let query = query.sync(bitview_query::Query::clone);
        let (refresh, wanted) = sync_channel(1);
        thread::spawn(move || {
            for () in wanted {
                refresh_stale_blocks(&query);
            }
        });
        refresh
    };

    info!("Waiting for new blocks...");

    #[cfg(feature = "full-api")]
    let mut warmed = Instant::now();
    // The node's tip the last update ran for: retrying it logs nothing new.
    let mut updating_to = None;
    // Whether the node answers as soon as its tip changes.
    let mut tells = true;
    #[cfg(feature = "full-api")]
    let mut capture = None;
    // Whether the node has had every block it knew of: what it lacks at the start comes in one update once it has it.
    let mut caught_up = false;
    // Whether the node lets the server ask how many others it is connected to.
    let mut counts = true;
    loop {
        // Every pass, about a second apart: a node that lost its network has no new tip to tell of. On its own, as
        // `rpcwhitelist` refuses a whole batch for one method it lacks.
        if counts {
            let count = client.get_connection_count();
            counts = count.is_ok();
            query.sync(|q| q.set_node_alone(matches!(count, Ok(0))));
            if let Err(error) = count {
                info!(
                    "Bitcoin Core refused getconnectioncount, so Bitview can't say if it loses its connections: add \
                     the call to rpcwhitelist if you set one"
                );
                debug!("getconnectioncount: {error}");
            }
        }
        if !caught_up {
            record_node(&client, &query)?;
            caught_up = client.check_synced().is_ok();
            if !caught_up {
                sleep(TIP_INTERVAL);
                continue;
            }
        }
        let asked = Instant::now();
        // Compare against published state, not a cached node observation: a
        // reorg can replace the tip without changing its height.
        let published_tip = query.sync(|q| q.tip_blockhash());
        let best = if tells {
            match client.wait_for_tip_change(&published_tip, TIP_INTERVAL) {
                Ok(tip) => tip,
                Err(error) => {
                    info!(
                        "Bitcoin Core refused waitfornewblock, so it is asked for new blocks every second: the call \
                         needs version 30 or later, and to be in rpcwhitelist if you set one"
                    );
                    debug!("waitfornewblock: {error}");
                    tells = false;
                    continue;
                }
            }
        } else {
            client.get_best_block_hash()?
        };
        if published_tip != best {
            if updating_to.replace(best) != Some(best) {
                #[cfg(feature = "full-api")]
                { capture = pool.capture_audit(); }
                info!("Chain tip changed; updating...");
            }
            let (tip, chain) = record_node(&client, &query)?;
            let last = query.sync(|q| q.tip_block()).map_or(0, |(last, _)| *last);
            if let Err(error) = check_room(&plugins_path, tip.saturating_sub(last), chain) {
                // The site stays open, and says how far behind it is.
                wait_for_room(error, &plugins_path, update_context, || record_node(&client, &query).map(drop))?;
                continue;
            }
            let start = Instant::now();
            // The moment readers see the new tip: the pool is woken to follow it, and its view at
            // this tip, which hides what the block settled until the pool follows a cycle later,
            // is built here rather than by the first reader in between.
            let on_publish = || {
                #[cfg(feature = "full-api")]
                {
                    published.published();
                    let view_start = Instant::now();
                    match query.sync(bitview_query::Query::build_pending_view) {
                        Ok(()) => debug!("Pending view built in {:.2?}", view_start.elapsed()),
                        Err(bitview_query::Error::StateUpdating(_)) => {}
                        Err(error) => warn!(%error, "Pending view not built"),
                    }
                }
            };
            // One that moves nothing (a block the reader can't read yet, or ever: it logged why)
            // retries after a pause, however long it took.
            if update(&mut plugins, update_context, on_publish)? {
                let (height, hash) = query
                    .sync(|q| q.tip_block())
                    .expect("an update publishes at least genesis");
                info!(
                    "Updated to block {height} {hash} in {:.2?}",
                    start.elapsed()
                );
                // Full, a read not yet started is due: it will see this publication.
                #[cfg(feature = "full-api")]
                let _ = stale_blocks.try_send(());

                #[cfg(feature = "full-api")]
                {
                    let audit_start = Instant::now();
                    if let Some(capture) = capture.take() {
                        let age = capture.age;
                        match query.sync(|q| q.indexed_audit_block(&capture)) {
                            Ok(block) => {
                                let (hash, audit) = (block.hash, capture.compare(&block));
                                let committed = audits.commit(&audit).or_else(|error| {
                                    warn!(%error, %hash, "block audit write failed; verifying pair before retry");
                                    audits.commit(&audit)
                                });
                                match committed {
                                    Ok(()) => {
                                        query.sync(|q| q.add_audits(&[audit.summary]));
                                        info!(%hash, ?age, elapsed = ?audit_start.elapsed(), "Block audit committed");
                                    }
                                    Err(error) => warn!(%error, %hash, "block audit commit failed"),
                                }
                            }
                            // The node caught up on several, or a reorg replaced the tip the pool saw.
                            Err(error) => warn!(%error, tip = %best, "Block audit skipped"),
                        }
                    } else { info!(hash = %best, "Block audit skipped: no fresh complete observation"); }
                }
                #[cfg(feature = "full-api")]
                {
                    warmed = Instant::now();
                }
                // After the publication, so no update waits for it. A walk that fails keeps the
                // last total.
                if let Err(error) = record_data_bytes(&query, &data_path, &logs_path) {
                    warn!("Disk usage not measured: {error}");
                }
                continue;
            }
            sleep(TIP_INTERVAL);
        } else {
            updating_to = None;
            #[cfg(feature = "full-api")]
            {
                capture = None;
                import_audits(&mut audits, &query, &audit_imports);
            }
            // Idle minutes leave what the next update reads on disk: read it again before it
            // goes cold, from the template the next block most likely shares.
            #[cfg(feature = "full-api")]
            if warmed.elapsed() >= WARM_INTERVAL {
                plugins.warm(&pool.load().template_transactions());
                warmed = Instant::now();
            }
            // Nothing left when the node held its answer that long.
            sleep(TIP_INTERVAL.saturating_sub(asked.elapsed()));
        }
    }
}

/// The node, its login and its files, once they are all there and the node is synced or goes on from the chain on disk.
/// What is missing may come right by itself or by a hand elsewhere, on Bitview's own settings too: each pass begins from
/// nothing, and says what it lacks.
fn connect(exit: &Exit) -> RunConfig {
    // (Core writes a line in its own log at each login it refuses.)
    const RETRY: Duration = Duration::from_secs(5);

    info!(target: NOW, "Looking for Bitcoin Core");
    let mut told = None::<Instant>;
    loop {
        let ready = Config::import().and_then(|config| config.connect()).and_then(|run| {
            // (Before the data is opened: without the first block, of a pruned node, every start would end there.)
            run.reader.read_first_block()?;
            let last = Indexer::last_block(ImportContext::new(&run.server.data_path, exit));
            // The chain on disk is served while the node catches up; any other start measures its backlog against the
            // synced tip.
            let client = run.reader.client();
            if !last.is_some_and(|last| client.goes_on_from(last, CATCH_UP_BLOCKS)) {
                client.check_synced()?;
            }
            Ok(run)
        });
        match ready {
            Ok(run) => return run,
            Err(error) if error.to_string() == now().text => {}
            // A node that loads or syncs needs no hand, and how far it is differs at each pass, for days.
            Err(bitview_error::Error::NodeNotReady(progress)) => {
                if told.is_none_or(|at| at.elapsed() >= SAY_EVERY) {
                    info!(target: NOW, "{progress}");
                    told = Some(Instant::now());
                }
            }
            Err(error) => warn!(target: NOW, "{error}"),
        }
        sleep(RETRY);
    }
}

/// What the sync status and the disk usage report of the node, its tip height and the bytes of
/// its block files: read before the server answers and at each new tip, never per request.
fn record_node(client: &Client, query: &AsyncQuery) -> bitview_error::Result<(Height, u64)> {
    let (height, blocks_bytes) = client.get_tip_height_and_blocks_size()?;
    query.sync(|q| q.set_node_tip(height, blocks_bytes));
    Ok((height, blocks_bytes))
}

/// What the disk usage reports of Bitview's own data: measured before the server answers and
/// after each publication, never per request.
fn record_data_bytes(query: &AsyncQuery, data_path: &Path, logs_path: &Path) -> Result<()> {
    let start = Instant::now();
    query.sync(|q| q.record_data_bytes(data_path, logs_path))?;
    debug!("Disk usage measured in {:.2?}", start.elapsed());
    Ok(())
}

/// Takes a file of block audits waiting in `dir` ([`AuditStore::import`]) on an idle tick, when no
/// block is being audited.
#[cfg(feature = "full-api")]
fn import_audits(audits: &mut AuditStore, query: &AsyncQuery, dir: &Path) {
    let start = Instant::now();
    let summaries = audits.import(dir, |bytes| query.sync(|q| q.read_audit_file(bytes)));
    if !summaries.is_empty() {
        query.sync(|q| q.add_audits(&summaries));
        info!(count = summaries.len(), elapsed = ?start.elapsed(), "Block audits imported");
    }
}

/// A failed read keeps the list as it was.
#[cfg(feature = "full-api")]
fn refresh_stale_blocks(query: &bitview_query::Query) {
    if let Err(error) = query.refresh_stale_blocks() {
        warn!("Stale blocks not refreshed: {error}");
    }
}
