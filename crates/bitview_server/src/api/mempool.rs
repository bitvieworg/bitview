use aide::axum::{ApiRouter, routing::get_with};
use axum::{extract::Path, http::HeaderMap};
use bitview_api::ReplacementNode;
use bitview_primitives::Txid;
use bitview_api::{BlockTemplate, MempoolBlockContent, MempoolBlockDiff, MempoolBlockHash, MempoolBlockIndex, MempoolInfo, MempoolTxSummary};
use schemars::JsonSchema;
use serde::Deserialize;

use super::{mempool_block, mempool_txids};
use crate::{
    AppState,
    answer::{Answer, Content, JSON},
    api::tags,
    etag::Etag,
    extended::TransformResponseExtended,
    params::Empty,
    request_state::RequestState,
};

#[derive(Deserialize, JsonSchema)]
struct MempoolBlockParam {
    #[serde(deserialize_with = "bitview_api::de_plain")]
    index: MempoolBlockIndex,
}

/// The block and the content token a client holds for it.
#[derive(Deserialize, JsonSchema)]
struct MempoolBlockDiffParam {
    #[serde(deserialize_with = "bitview_api::de_plain")]
    index: MempoolBlockIndex,
    /// The `hash` of the client's copy, from the block or a previous diff
    since: MempoolBlockHash,
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/mempool", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.mempool_info_json())
        },
        |op| op.id("get_mempool").tag(tags::MEMPOOL).summary("Mempool statistics")
            .description("Current mempool backlog: transaction count, total virtual size, total fees, and fee histogram.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool)*")
            .json_response::<MempoolInfo>().not_modified(),
    )).api_route("/api/mempool/txids", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            mempool_txids::serve(state, &headers).await
        },
        |op| op.id("get_mempool_txids").tag(tags::MEMPOOL).summary("Mempool transaction IDs")
            .description("The IDs of all the transactions in the mempool, waiting to be mined.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-transaction-ids)*")
            .json_response::<Vec<Txid>>().not_modified(),
    )).api_route("/api/mempool/recent", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.mempool_recent_json())
        },
        |op| op.id("get_mempool_recent").tag(tags::MEMPOOL).summary("Recent mempool transactions")
            .description("The last 10 transactions to enter the mempool. Each `value` is the sum of the inputs (outputs plus `fee`).\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-recent)*")
            .json_response::<Vec<MempoolTxSummary>>().not_modified(),
    )).api_route("/api/v1/replacements", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built(&headers, state.mempool(), |q| {
                q.recent_replacements_json(false)
            }).await
        },
        |op| op.id("get_replacements").tag(tags::MEMPOOL).summary("Recent RBF replacements")
            .description("The latest transactions replaced, while waiting to be mined, by a version paying more (RBF, replace-by-fee), up to 25. Each comes as the tree of its versions, in the shape of `replacements` in `GET /api/v1/tx/{txid}/rbf`.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-replacements)*")
            .json_response::<Vec<ReplacementNode>>().not_modified(),
    )).api_route("/api/v1/fullrbf/replacements", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built(&headers, state.mempool(), |q| {
                q.recent_replacements_json(true)
            }).await
        },
        |op| op.id("get_fullrbf_replacements").tag(tags::MEMPOOL).summary("Recent full-RBF replacements")
            .description("The latest replacements (RBF, replace-by-fee) of a transaction that hadn't signalled it could be replaced, up to 25. They are the trees of `GET /api/v1/replacements` where at least one replaced version hadn't (full RBF), in the same shape.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-fullrbf-replacements)*")
            .json_response::<Vec<ReplacementNode>>().not_modified(),
    )).api_route("/api/mempool-blocks/{index}", get_with(
        async |headers: HeaderMap, Path(path): Path<MempoolBlockParam>, _: Empty, RequestState(state): RequestState| {
            mempool_block::serve(state, &headers, path.index).await
        },
        |op| op.id("get_mempool_block").tag(tags::MEMPOOL).summary("Projected mempool block")
            .description("One of the next blocks as projected from the mempool, with its statistics and its transactions in block order. Each transaction is in esplora's light shape as `GET /api/mempool/recent` lists them (`txid`, `fee`, `vsize`, `value`, here the sum of the outputs: the whole body is at `GET /api/tx/{txid}`). `index` is the block's position in `GET /api/v1/fees/mempool-blocks`: 0 is the next block, packed by Bitview as the rest are. The last one answers 404 while it holds more than a block (what's left of a busy mempool: only its stats are served), as does a block past the projection. The returned `hash` is an opaque content token: poll `GET /api/mempool-blocks/{index}/diff/{since}` with it as `since` to follow changes instead of refetching the block.")
            .json_response::<MempoolBlockContent>().not_modified().not_found(),
    )).api_route("/api/mempool-blocks/{index}/diff/{since}", get_with(
        async |headers: HeaderMap, Path(path): Path<MempoolBlockDiffParam>, _: Empty, RequestState(state): RequestState| {
            mempool_block::serve_diff(state, &headers, path.index, path.since).await
        },
        |op| op.id("get_mempool_block_diff").tag(tags::MEMPOOL).summary("Projected mempool block changes")
            .description("What changed in one of the next blocks projected from the mempool since the copy you hold, whose `hash` you pass as `since`. `order` is the new block in order: each entry is either `[start, count]`, the client's transactions `start..start + count` kept in order, or a transaction in the same light shape as the block's, to place there, replacing what was known of its txid. Walk `order` once to rebuild, replace the cached `stats` with the response's, and evict what was cached for the txids in `removed`. Use the response `hash` as the next `since`; with `If-None-Match` an unchanged block answers 304. A `since` this server doesn't hold (aged out, another server's, or from before a restart) is answered from no copy, with `since` `\"0\"`: every entry is new and `removed` is empty, so replace the copy and drop what was cached for txids not in `order`. If the block's answer had a `bitview-origin` header, several servers share this address: ask for the changes at the URL it names, the server that holds your copy.")
            .json_response::<MempoolBlockDiff>().not_modified().not_found(),
    )).api_route("/api/block-template", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            // Named before it's copied: a `304` costs no copy of the template.
            state.respond(&headers, state.mempool(), |q| {
                let template = q.block_template()?;
                let tag = Etag::content(template.identity());
                Ok(Answer::new(tag, move |_| {
                    Ok(Content::new(JSON, template.json()))
                }))
            }).await
        },
        |op| op.id("get_block_template").tag(tags::MEMPOOL).summary("Next block template")
            .description("A template for the next block, ready for a miner to complete (BIP 22), built by Bitview from the mempool. Its transactions are projected block 0's in its order, as `GET /api/mempool-blocks/0` serves them, every parent before its children. It holds `version`, `previousblockhash`, `transactions` (each with `data`, `txid`, `hash`, `depends`, `fee`, `sigops`, `weight`), `coinbasevalue` (the subsidy plus the transactions' fees), `target`, `bits`, `curtime`, `mintime` (the tip's median time past plus one, raised by BIP 94 and BIP 54 at a retarget's edges, as Bitcoin Core computes it), `height`, `default_witness_commitment` and the rest, the format pools and mining software read. A complete block once a miner adds a coinbase paying `coinbasevalue` and carrying `default_witness_commitment`. Built once per projection of block 0 and dated as the request arrives (`curtime`), always on the current tip: `503` for the moment after a new block, until block 0 is projected on it. Bitcoin Core doesn't validate it first: check it as any template from a third party. Only on mainnet and regtest: 404 elsewhere.\n\n*[BIP 22](https://github.com/bitcoin/bips/blob/master/bip-0022.mediawiki)*")
            .json_response::<BlockTemplate>().not_modified().not_found(),
    ))
}
