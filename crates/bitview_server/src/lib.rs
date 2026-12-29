#![doc = include_str!("../README.md")]

use std::{
    io::{Error as IoError, ErrorKind},
    mem,
    net::{IpAddr, SocketAddr},
    num::NonZero,
    sync::{Arc, OnceLock},
    thread,
    time::{Duration, Instant},
};

use aide::{
    axum::ApiRouter,
    openapi::{OpenApi, Server as OpenApiServer},
};
use axum::{
    Extension, Router,
    middleware::{from_fn, from_fn_with_state, map_response},
    response::Response,
};
use bitview_query::{AsyncQuery, Result, SharedSeries};
use jiff::Timestamp;
use tokio::{
    net::TcpSocket,
    sync::{Semaphore, SetOnce},
    time::sleep,
};
use tower_http::cors::CorsLayer;
use tracing::{info, warn};

use api::*;
use served::Answers;
use state::*;

mod answer;
mod api;
mod budget;
mod canonical_url;
mod cards;
mod config;
mod connection;
mod error;
mod etag;
mod extended;
mod former_names;
mod former_routes;
mod gates;
mod json_error;
#[cfg(feature = "full-api")]
mod mcp;
mod params;
mod port;
mod prepared_json;
mod raw_body;
mod request_deadline;
mod request_state;
mod response_time;
mod route_alias;
#[cfg(feature = "full-api")]
mod said;
mod series_bodies;
mod served;
mod starting;
mod state;

pub use answer::CdnCacheMode;
#[cfg(feature = "full-api")]
pub use mcp::DESCRIPTION as MCP_DESCRIPTION;
pub use api::ApiRoutes;
pub use former_names::former_series;

pub use error::Error;
pub use port::Port;

pub use config::{DEFAULT_BIND, DEFAULT_MAX_UTXOS, DEFAULT_MAX_WEIGHT, PublicUrl, ServerConfig, SiteUrl};

use raw_body::RawBodyPermit;

use series_bodies::SeriesBodies;

static VERSION: OnceLock<&'static str> = OnceLock::new();

/// Names what the application was built from: the version `/version` and `/health` report and
/// the digest of its sources that prefixes every ETag. Call before starting the server. It
/// lives with the application, not here, so a new commit rebuilds only the binary: embedders
/// that don't call it report the crate's version and tag by their executable's hash.
pub fn set_build(version: &'static str, tag: &'static str) {
    VERSION.set(version).expect("Build is already set");
    etag::set_build_tag(tag);
}

/// What `/version` answers: the commit this binary was built from, or `v` and the release's
/// version where the build had no repository to read it from; either with `-debug` on a debug build.
pub fn build_version() -> &'static str {
    VERSION.get().copied().unwrap_or(concat!("v", env!("CARGO_PKG_VERSION")))
}

/// Per-request timeout. Hits return 504 Gateway Timeout, or 408 while a `POST /mcp` body is
/// still arriving.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

/// How long browsers may reuse a CORS preflight.
const PREFLIGHT_MAX_AGE: Duration = Duration::from_secs(24 * 60 * 60);

/// Connections that may wait to be accepted, past which a burst's are reset. The kernel caps it
/// without saying (`kern.ipc.somaxconn`, `net.core.somaxconn`).
const ACCEPT_QUEUE: u32 = 4096;

pub struct Server {
    address: SocketAddr,
    site: Arc<SetOnce<Router>>,
}

impl Server {
    /// Opens the address before anything that can take long or fail: until [`Site::open`] brings the site, it
    /// answers with what the server waits for or is busy with ([`starting`]). One this machine doesn't have yet, as at
    /// boot, is waited for.
    pub async fn open(bind: IpAddr, port: Port) -> Result<Self> {
        let address = SocketAddr::new(bind, port.into());
        let socket = match address {
            SocketAddr::V4(_) => TcpSocket::new_v4()?,
            SocketAddr::V6(_) => TcpSocket::new_v6()?,
        };
        // As `TcpListener::bind`: on Windows this would let another process take the port.
        #[cfg(not(windows))]
        socket.set_reuseaddr(true)?;
        let mut said = false;
        while let Err(error) = socket.bind(address) {
            match error.kind() {
                ErrorKind::AddrNotAvailable => {
                    if !mem::replace(&mut said, true) {
                        warn!("This machine doesn't have the address {bind} yet: Bitview starts once it does. To give it another one, set serverbind");
                    }
                    sleep(Duration::from_secs(5)).await;
                }
                ErrorKind::AddrInUse => return Err(IoError::new(ErrorKind::AddrInUse, format!(
                    "Port {port} is taken: Bitview may already run (http://localhost:{port}), or another program has it. To give Bitview another one, set serverport"
                )).into()),
                _ => return Err(error.into()),
            }
        }
        let listener = socket.listen(ACCEPT_QUEUE)?;
        let address = listener.local_addr()?;
        let site = Arc::default();
        tokio::spawn(connection::serve(listener, starting::app(Arc::clone(&site)), Arc::clone(&site)));
        info!("http://localhost:{} is open: it says how the start goes, then becomes the site", address.port());
        Ok(Self { address, site })
    }

    /// Readies the site of `query`, for [`Site::open`] to serve once what else it needs is there. The address stays the
    /// one that was opened, whatever `config` says of it by now.
    pub async fn prepare(self, query: &AsyncQuery, config: ServerConfig) -> Result<Site> {
        query.sync(|q| {
            log_shared_series(q.registry().shared_series(), q.registry().value_type_conflicts())
        });

        let (bind, port) = (self.address.ip(), self.address.port().into());
        let app = app(query, ServerConfig { bind, port, ..config }).await?;
        Ok(Site { server: self, app })
    }
}

/// A site that is ready, its address still answering how the start goes.
pub struct Site {
    server: Server,
    app: Router,
}

impl Site {
    /// Serves the site from here on.
    pub fn open(self) {
        info!("Server listening on http://{}", self.server.address);
        // Turned into routes here, once, not on each request.
        self.server.site.set(self.app.with_state(())).expect("a site opens once");
    }
}

/// Builds the HTTP application for `query` without binding a socket: every route plus the
/// response middleware.
pub async fn app(query: &AsyncQuery, config: ServerConfig) -> Result<Router> {
    etag::initialize()?;
    let site_url = config.site_url();

    let data_path = config.data_path.clone();
    let series_bodies = query
        .run(move |query| SeriesBodies::new(query, &data_path).map(Arc::new))
        .await?;
    #[cfg(feature = "full-api")]
    let mining_pools_body = Arc::new(prepared_json::PreparedJson::new(
        query.sync(|query| query.all_pools()),
    ));

    let answers = Arc::new(Answers::default());
    let cores = thread::available_parallelism().map_or(4, NonZero::get);
    let shared = SharedState {
        chain_query: Arc::new(Semaphore::new(cores)),
        #[cfg(feature = "full-api")]
        mempool_query: Arc::new(Semaphore::new(cores)),
        #[cfg(feature = "full-api")]
        long_reads: gates::LongReads::default(),
        #[cfg(feature = "full-api")]
        oracle_replays: Arc::new(Semaphore::new(1)),
        #[cfg(feature = "full-api")]
        raw_block_bodies: Arc::new(Semaphore::new(RawBodyPermit::CAPACITY)),
        #[cfg(feature = "full-api")]
        all_history_bodies: Arc::default(),
        #[cfg(feature = "full-api")]
        mempool_txid_bodies: Arc::new(Semaphore::new(2)),
        #[cfg(feature = "full-api")]
        mempool_queue_bodies: Arc::new(Semaphore::new(RawBodyPermit::BODY_UNITS)),
        #[cfg(feature = "full-api")]
        mempool_block_bodies: Arc::new(Semaphore::new(2)),
        #[cfg(feature = "full-api")]
        mempool_block_diff_bodies: Arc::new(Semaphore::new(2)),
        #[cfg(feature = "full-api")]
        broadcast_requests: Arc::new(Semaphore::new(api::broadcast::CAPACITY)),
        chain_bodies: Arc::new(Semaphore::new(RawBodyPermit::BODY_UNITS)),
        #[cfg(feature = "full-api")]
        node: query.sync(|query| query.client().clone()),
        series_bodies,
        #[cfg(feature = "full-api")]
        utxo_set_query: Arc::new(Semaphore::new(2)),
        #[cfg(feature = "full-api")]
        utxo_set_bodies: Arc::new(Semaphore::new(2)),
        #[cfg(feature = "full-api")]
        urpd_query: Arc::new(Semaphore::new(2)),
        #[cfg(feature = "full-api")]
        urpd_bodies: Arc::new(Semaphore::new(2)),
        #[cfg(feature = "full-api")]
        mining_pools_body,
        started_at: Timestamp::now(),
        started_instant: Instant::now(),
        answers: Arc::clone(&answers),
        max_weight: config.max_weight,
        max_utxos: config.max_utxos,
        cdn_cache_mode: config.cdn_cache_mode,
        files_path: config.data_path.join("files"),
    };
    let state = AppState::new(query.clone(), shared);
    #[cfg(feature = "full-api")]
    let mcp_state = state.clone();

    let cdn_purged = state.cdn_cache_mode == CdnCacheMode::Aggressive;
    // (Its pages' og:image name cards made on demand, at the site's public URL, only once their browser answers.)
    let cards = match config.card_browser {
        Some(binary) => cards::Cards::start(binary, &config.data_path, config.bind, *config.port)
            .await
            .inspect_err(|error| warn!("No cards made on demand ({error}): pages keep their release cards"))
            .ok(),
        None => None,
    };
    #[cfg(feature = "full-api")]
    let say = {
        let state = state.clone();
        move |kind, id| state.clone().said(kind, id)
    };
    #[cfg(not(feature = "full-api"))]
    let say = async |_, _| bitview_website::Said::PLAIN;
    let router = ApiRouter::new()
        .add_api_routes()
        .route_layer(from_fn(canonical_url::refuse_respelled))
        .route_layer(from_fn(former_names::answer))
        .with_state(state)
        .merge(bitview_website::router(cdn_purged, cards.as_ref().map(|_| site_url.as_str()), say))
        .merge(cards.map_or_else(Router::new, |cards| cards.router(query.clone())))
        .layer(from_fn(request_deadline::apply))
        .layer(from_fn(json_error::respond))
        // Outside the error answers, so browsers read them too; preflights hold a day.
        .layer(CorsLayer::permissive().max_age(PREFLIGHT_MAX_AGE))
        .layer(from_fn_with_state(answers, response_time::respond));
    // Outermost, past every policy: every answer no cache keeps names this server, errors too.
    let router = match config.public_url {
        Some(PublicUrl(url)) => router.layer(map_response(move |mut response: Response| {
            if !bitview_http::is_kept(response.headers()) {
                response.headers_mut().insert(bitview_http::BITVIEW_ORIGIN, url.clone());
            }
            async { response }
        })),
        None => router,
    };

    let (router, mut openapi) = finish_openapi(router, config.max_weight, config.max_utxos);
    // (Without a public URL none is named: the document's reader then takes the address it had it from.)
    if config.site_url.is_some() {
        openapi.servers.push(OpenApiServer { url: site_url.clone(), ..OpenApiServer::default() });
    }
    let router = router.layer(Extension(Arc::new(OpenApiBodies::new(&openapi))));
    // Beside the API's layers, not under them: a tool call logs the API requests it makes, a line each, and none of its own.
    #[cfg(feature = "full-api")]
    let router = router.clone().merge(mcp::router(router, mcp_state, &site_url));
    #[cfg(feature = "full-api")]
    let router = route_alias::answer(router, mcp::ROUTE_ALIASES);

    Ok(route_alias::answer(router, former_routes::ROUTE_ALIASES))
}

pub fn finish_openapi<S: Clone + Send + Sync + 'static>(
    router: ApiRouter<S>,
    max_weight: usize,
    max_utxos: usize,
) -> (Router<S>, OpenApi) {
    let mut openapi = create_openapi(max_weight, max_utxos);
    let router = router.finish_api(&mut openapi);
    (router, openapi)
}

/// A composition may publish one id from several plugins, and the first serves it: that is how one
/// plugin shows another's numbers under its own tree, so only a copy that is left out is named.
fn log_shared_series(shared: &[SharedSeries], value_type_conflicts: &[&str]) {
    for series in shared {
        for (plugin, matches) in &series.also {
            if !matches {
                tracing::warn!(
                    "Series {} from {plugin} has another value type than {}'s and is left out",
                    series.name,
                    series.served_by
                );
            }
        }
    }
    for series in value_type_conflicts {
        tracing::warn!("Series {series} is published with more than one value type");
    }
}
