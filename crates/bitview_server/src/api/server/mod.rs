use std::borrow::Cow;

use aide::axum::{ApiRouter, routing::get_with};
use axum::{
    Json,
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use bitview_http::CachePolicy;
use bitview_api::{DiskUsage, Health, HealthStatus, Logs, ServerVersion, SyncStatus};
use jiff::Timestamp;

use super::AppState;
use crate::{
    answer::{Answer, Content, JSON},
    api::tags,
    error::Result,
    extended::TransformResponseExtended,
    params::Empty,
    request_state::RequestState,
    build_version,
};

mod disk;
mod logs;

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/health", get_with(
        async |_: Empty, RequestState(state): RequestState| -> Result<Response> {
            let sync = state.query.sync(|q| q.sync_status())?;
            let uptime = state.started_instant.elapsed();
            let timestamp = Timestamp::now().to_string();
            let mut response = Json(Health {
                status: HealthStatus::Healthy,
                service: Cow::Borrowed("bitview"),
                version: ServerVersion(Cow::Borrowed(build_version())),
                timestamp,
                started_at: state.started_at.to_string(),
                uptime_seconds: uptime.as_secs(),
                served: state.answers.served(),
                sync,
            })
            .into_response();
            CachePolicy::NoStore.apply(response.headers_mut());
            Ok(response)
        },
        |op| op.id("get_health").tag(tags::SERVER).summary("Health check")
            .description("Whether the server is up, with its version, its uptime, how many requests it answered since it started, and how far its data is behind the chain. That last part is the answer of `GET /api/server/sync`. No request asks the Bitcoin node. `status` says the server answers, whatever `blocks_behind` is, whether its node answers (`node_silent_since`) and whether that node has lost its connections (`node_alone_since`). While a block is being processed it reads the last published state; an empty index answers 503 `state_updating` at once. Answers are not cached.")
            .json_response::<Health>(),
    )).api_route("/version", get_with(
        version,
        |op| op.id("get_version").tag(tags::SERVER).summary("API version")
            .description("The version of Bitview the server runs: a release's number, or the short id of the commit it was built from.")
            .json_response::<ServerVersion>().not_modified(),
    )).api_route("/api/server/sync", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| -> Result<Response> {
            let sync = state.query.sync(|q| q.sync_status())?;
            // computed_height and blocks_behind derive from these heights;
            // last_indexed_at derives from the Unix timestamp.
            let tag = format!(
                "sync-{}-{}-{}{}-{}",
                sync.indexed_height, sync.tip_height, *sync.last_indexed_at_unix,
                sync.node_silent_since.as_deref().unwrap_or_default(),
                sync.node_alone_since.as_deref().unwrap_or_default(),
            );
            Ok(state.respond_now(&headers, Answer::json(tag, move |_| Ok(sync))))
        },
        |op| op.id("get_sync_status").tag(tags::SERVER).summary("Sync status")
            .description("How far the server's data is behind the Bitcoin chain: the last block it has indexed and the last one \
                its node has seen. The server follows its node's tip by itself, and no request asks the node. The two \
                heights differ while a new block is being indexed; the answer is one snapshot. \
                `node_silent_since` says since when the node answers nothing, null while it answers. `node_alone_since` \
                says since when it has been connected to no other node, so blocks may be missing from both heights.")
            .json_response::<SyncStatus>().not_modified(),
    )).api_route("/api/server/logs", get_with(
        logs::get,
        |op| op.id("get_logs").tag(tags::SERVER).summary("Logs")
            .description("The server's last log lines, at most 1,000, oldest first: requests (status, method, path and duration; never who made them) \
                and everything else it logs. To read on, send the answer's `next` back as `after`: the lines since, each once. \
                A jump in `seq` shows lines that left memory before the next request; another `started_unix_ms` shows the \
                server restarted, or another server answered, and that answer has every kept line. If an answer has a \
                `bitview-origin` header, several servers share this address: send the next requests to the URL it names to \
                stay on one. Answers are cached for a second.")
            .json_response::<Logs>().not_modified(),
    )).api_route("/api/server/disk", get_with(
        disk::get,
        |op| op.id("get_disk_usage").tag(tags::SERVER).summary("Disk usage")
            .description("How much disk space Bitview's data and the Bitcoin node's block files take, in bytes. Bitview's total is its indexer stores' table files as the stores track them, plus the allocated bytes (file lengths on non-Unix platforms) of every other file in its data directory, the server's own logs left out, measured when the server starts and after each indexed block. The node's total is its own estimate (`getblockchaininfo`'s `size_on_disk`: block and undo files, without its block index), as of the node's last new tip. No request reads the filesystem or asks the node. The ETag is made from both totals.")
            .json_response::<DiskUsage>().not_modified(),
    ))
}

async fn version(headers: HeaderMap, _: Empty, RequestState(state): RequestState) -> Response {
    let content = Content::new(JSON, format!("\"{}\"", build_version()));
    state.respond_now(&headers, Answer::built(content))
}
