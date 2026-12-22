use aide::axum::{ApiRouter, routing::get_with};
use axum::{
    extract::Path,
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode},
    response::Response,
};
use bitview_api::{AuditScoreResponse, TimePeriod};
use bitview_primitives::{BlockHash, Height, Txid, tag_hash};
use bitview_query::{AuditDetail, AuditScore, AuditSummary, TxAudit};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{AppState, answer::{Answer, Content, JSON}, api::tags, extended::TransformResponseExtended,
    params::{BlockHashParam, Empty, HeightParam, TimePeriodParam}, request_state::RequestState};

#[derive(Clone, Copy)]
enum Read {
    Summary(BlockHash), Detail(BlockHash), Score(BlockHash),
    Transaction(BlockHash, Txid), Scores(Option<Height>), Predictions(TimePeriod), Heights,
}

#[derive(Deserialize, JsonSchema)]
struct BlockTransaction { hash: BlockHash, txid: Txid }

#[derive(Deserialize, JsonSchema)]
struct AuditFileParam {
    /// The first of the file's 100 heights, a multiple of 100.
    #[serde(deserialize_with = "bitview_api::de_plain")]
    start: Height,
}

async fn serve(state: AppState, headers: HeaderMap, read: Read) -> Response {
    state.respond(&headers, state.chain(), move |query| {
        let mut count = None;
        let mut status = StatusCode::OK;
        let (bytes, settled) = match read {
            Read::Summary(hash) => {
                let summary = query.audit_summary(hash)?.ok_or_else(|| bitview_query::Error::NotFound("Block audit not found".into()))?;
                (serde_json::to_vec(&summary)?, true)
            }
            Read::Detail(hash) => match query.audit_detail(hash)? {
                Some(detail) => (serde_json::to_vec(&detail)?, true),
                None => { status = StatusCode::NO_CONTENT; (Vec::new(), false) },
            },
            Read::Score(hash) => match query.audit_score(hash)? {
                Some(score) => (serde_json::to_vec(&AuditScoreResponse::Audit(score))?, true),
                None => (serde_json::to_vec(&AuditScoreResponse::Missing("null".to_owned()))?, false),
            },
            Read::Transaction(hash, txid) => (serde_json::to_vec(&query.transaction_audit(hash, txid)?)?, true),
            Read::Scores(height) => (serde_json::to_vec(&query.audit_scores(height)?)?, false),
            Read::Heights => (serde_json::to_vec(&query.audited_heights()?)?, false),
            Read::Predictions(period) => {
                let (rows, total) = query.audit_predictions(period)?;
                count = Some(total);
                (serde_json::to_vec(&rows)?, false)
            }
        };
        let tag = format!("audit-{}-{}-{:x}", status.as_u16(), count.unwrap_or(0), tag_hash(&bytes));
        let mut content = Content::new(JSON, bytes).with_status(status);
        if let Some(count) = count {
            content = content.with(HeaderName::from_static("x-total-count"), HeaderValue::from_str(&count.to_string()).unwrap());
        }
        let answer = Answer::ready(tag, content);
        Ok(answer.settled(settled))
    }).await
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/server/audits/{start}", get_with(
        async |headers: HeaderMap, Path(path): Path<AuditFileParam>, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.history(), move |query| {
                let file = query.resolve_audit_file(path.start)?;
                let settled = file.is_complete();
                Ok(Answer::new(format!("audits-{:x}", file.identity()), move |q| {
                    Ok(Content::text(q.audit_file(file)?))
                }).settled(settled))
            }).await
        },
        |op| op.id("get_block_audit_file").tag(tags::SERVER).summary("Block audits as a text file")
            .description("How 100 blocks compared with the ones this server expected from the mempool (their audits), from \
                `start`, a multiple of 100. Each block is one line of tab-separated text, with its `observer`: this \
                server's `--publicurl`, or `local` without one. A transaction the block left out is named by the later \
                block that mined it (`+2:7,12-15` is positions 7 and 12 to 15 of the block two heights up), or by its \
                txid when none of the next 36 blocks did. So a block's line appears about seven hours after it, and never \
                changes. Only the audits this server recorded itself are here. Another server takes the file, as it is, \
                in its `<bitviewdir>/mempool/audit-imports/` folder, for the blocks it has no audit of.")
            .text_response::<String>().not_found().not_modified(),
    )).api_route("/api/server/audits", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            serve(state, headers, Read::Heights).await
        },
        |op| op.id("get_audited_heights").tag(tags::SERVER).summary("Audited heights")
            .description("Which blocks this server compared with the ones it expected from the mempool (their audits), as runs of \
                heights, both ends included. The runs are `[first, last]` in ascending order, such as `[[976752, \
                978502], [978716, 979120]]`. They count the audits taken from other servers' files too; \
                `GET /api/server/audits/{start}` gives only this server's own.")
            .json_response::<Vec<(Height, Height)>>().not_modified(),
    )).api_route("/api/v1/block/{hash}/audit-summary", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            serve(state, headers, Read::Summary(path.hash)).await
        },
        |op| op.id("get_block_audit_summary").tag(tags::MINING).summary("Block health of a block")
            .description("How closely a block matched the one a server expected from its mempool (the transactions waiting to \
                be mined), with the fees and weight expected. `matchRate` is the percent of the expected block's counted \
                transactions the block included, as mempool.space computes block health (extra transactions don't lower \
                it; ones too fresh, conflicting, under 1 sat/vB or displaced by better-paying extras aren't counted). \
                With it come the expected fees and weight, the block's height and time, and `observer`, the \
                server that expected it: this one, or another whose audits it took. A block with no audit answers 404.")
            .json_response::<AuditSummary>().not_found().not_modified(),
    )).api_route("/api/v1/mining/blocks/audit/{hash}", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            serve(state, headers, Read::Detail(path.hash)).await
        },
        |op| op.id("get_block_audit").tag(tags::MINING).summary("Transactions a block left out of or added to its expected template")
            .description("Which transactions a block left out of, or added to, the one a server expected from its mempool, with \
                how closely the two matched (`matchRate`). The lists are `missingTxs` (expected at 1 sat/vB or more, not \
                mined, and not displaced by better-paying extras), `freshTxs` (expected, their package first seen within \
                3 minutes of the block, so not counted), `fullrbfTxs` (expected ones the block double-spent, with their \
                descendants, and the mined ones that did it), `addedTxs` (mined, known but not expected) and `unseenTxs` \
                (mined, not in the mempool before); `prioritizedTxs`, `sigopTxs` and `acceleratedTxs` are always empty \
                here. `observer` is the server that expected it: this one, or another whose audits it took. A block \
                with no audit answers 204 with no body, as mempool.space does, which the MCP tool reads as \
                `null`.")
            .json_response::<AuditDetail>()
            .response_with::<204, (), _>(|response| response.description("No audit was recorded on this server"))
            .not_found().not_modified(),
    )).api_route("/api/v1/mining/blocks/audit/score/{hash}", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            serve(state, headers, Read::Score(path.hash)).await
        },
        |op| op.id("get_block_audit_score").tag(tags::MINING).summary("Block health score of a block")
            .description("The same block health as `GET /api/v1/block/{hash}/audit-summary`, in the shape mempool.space gives a \
                block's score. It says how closely the block matched the one this server expected from the mempool, with \
                the expected fees and weight. `matchRate` is in percent. A block with no audit returns the JSON string \
                \"null\".")
            .json_response::<AuditScoreResponse>().not_modified(),
    )).api_route("/api/v1/mining/blocks/audit/scores", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            serve(state, headers, Read::Scores(None)).await
        },
        |op| op.id("get_recent_audit_scores").tag(tags::MINING).summary("Block health of the latest 16 blocks")
            .description("How closely each of the latest 16 blocks matched the one this server expected from the mempool, in \
                percent. `matchRate` is mempool.space's block health, as `GET /api/v1/block/{hash}/audit-summary` \
                defines it; each row names its block by hash, and blocks with no audit are left out.")
            .json_response::<Vec<AuditScore>>().not_modified(),
    )).api_route("/api/v1/mining/blocks/audit/scores/{height}", get_with(
        async |headers: HeaderMap, Path(path): Path<HeightParam>, _: Empty, RequestState(state): RequestState| {
            serve(state, headers, Read::Scores(Some(path.height))).await
        },
        |op| op.id("get_audit_scores").tag(tags::MINING).summary("Block health of the 16 blocks through a height")
            .description("How closely each of the 16 blocks ending at `height` matched the one this server expected from the \
                mempool, in percent. `matchRate` is mempool.space's block health, as `GET \
                /api/v1/block/{hash}/audit-summary` defines it; each row names its block by hash, and blocks with no \
                audit are left out.")
            .json_response::<Vec<AuditScore>>().not_modified(),
    )).api_route("/api/v1/mining/blocks/predictions/{time_period}", get_with(
        async |headers: HeaderMap, Path(path): Path<TimePeriodParam>, _: Empty, RequestState(state): RequestState| {
            serve(state, headers, Read::Predictions(path.time_period)).await
        },
        |op| op.id("get_audit_predictions").tag(tags::MINING).summary("Block health over time")
            .description("How closely blocks matched the ones this server expected from the mempool, one block for each stretch of \
                a period. The rows are `[timestamp, height, matchRate]` (in percent, as `GET \
                /api/v1/block/{hash}/audit-summary` defines it): one per time bucket, its first audited block. Over \
                HTTP, the `x-total-count` header counts the period's audited blocks.")
            .json_response::<Vec<(u32, Height, f64)>>().not_modified(),
    )).api_route("/api/v1/block/{hash}/tx/{txid}/audit", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockTransaction>, _: Empty, RequestState(state): RequestState| {
            serve(state, headers, Read::Transaction(path.hash, path.txid)).await
        },
        |op| op.id("get_transaction_audit").tag(tags::MINING).summary("Whether a mined transaction was expected")
            .description("Whether one of a block's transactions was in the block this server expected from the mempool. `expected` \
                says it was, `seen` that it was in the mempool before the block, and `conflict` that it double-spent an \
                expected transaction; `added`, `prioritized` and `accelerated` are always false here.")
            .json_response::<TxAudit>().not_found().not_modified(),
    ))
}
