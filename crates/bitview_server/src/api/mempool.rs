use aide::axum::{ApiRouter, routing::get_with};
use axum::{extract::Path, http::HeaderMap};
use bitview_api::ReplacementNode;
use bitview_primitives::Txid;
use bitview_api::{BlockTemplate, MempoolBlockContent, MempoolBlockDiff, MempoolBlockHash, MempoolBlockIndex, MempoolInfo, MempoolQueuePayment, MempoolQueueStep, MempoolTxSummary, NumberOrTxid};
use schemars::JsonSchema;
use serde::Deserialize;

use super::{mempool_block, mempool_queue, mempool_txids};
use crate::{
    AppState,
    api::tags,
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

#[derive(Deserialize, JsonSchema)]
struct MempoolQueueDiffParam {
    /// The `to` of the last step the client holds, or `behind`
    #[schemars(example = &"behind")]
    since: String,
}

#[derive(Deserialize, JsonSchema)]
struct MempoolQueuePaymentParam {
    /// The `to` of the last step the client holds
    #[schemars(example = &"5d2c91e4-17")]
    version: String,
    /// The payment's number in that version, or its transaction ID
    payment: NumberOrTxid,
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
            .description("One of the next blocks as projected from the mempool, with its statistics and its transactions in block order. Each transaction is in esplora's light shape as `GET /api/mempool/recent` lists them (`txid`, `fee`, `vsize`, `value`, here the sum of the outputs: the whole body is at `GET /api/tx/{txid}`), with `value_returned` beside: the part of `value` that goes back to an address the transaction was spent from, so most likely change, or somebody paying themselves. Change sent to a fresh address can't be told apart and counts as sent. `value_returned` is left out while an output the transaction spends isn't known yet. `index` is the block's position in `GET /api/v1/fees/mempool-blocks`: 0 is the next block, packed by Bitview as the rest are. The last one answers 404 while it holds more than a block (what's left of a busy mempool: only its stats are served), as does a block past the projection. The returned `hash` is an opaque content token: poll `GET /api/mempool-blocks/{index}/diff/{since}` with it as `since` to follow changes instead of refetching the block.")
            .json_response::<MempoolBlockContent>().not_modified().not_found(),
    )).api_route("/api/mempool-blocks/{index}/diff/{since}", get_with(
        async |headers: HeaderMap, Path(path): Path<MempoolBlockDiffParam>, _: Empty, RequestState(state): RequestState| {
            mempool_block::serve_diff(state, &headers, path.index, path.since).await
        },
        |op| op.id("get_mempool_block_diff").tag(tags::MEMPOOL).summary("Projected mempool block changes")
            .description("What changed in one of the next blocks projected from the mempool since the copy you hold, whose `hash` you pass as `since`. `order` is the new block in order: each entry is either `[start, count]`, the client's transactions `start..start + count` kept in order, or a transaction in the same light shape as the block's, to place there, replacing what was known of its txid. Walk `order` once to rebuild, replace the cached `stats` with the response's, and evict what was cached for the txids in `removed`. Use the response `hash` as the next `since`; with `If-None-Match` an unchanged block answers 304. A `since` this server doesn't hold (aged out, another server's, or from before a restart) is answered from no copy, with `since` `\"0\"`: every entry is new and `removed` is empty, so replace the copy and drop what was cached for txids not in `order`. If the block's answer had a `bitview-origin` header, several servers share this address: ask for the changes at the URL it names, the server that holds your copy.")
            .json_response::<MempoolBlockDiff>().not_modified().not_found(),
    )).api_route("/api/mempool/queue", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            mempool_queue::serve(state, &headers, String::new()).await
        },
        |op| op.id("get_mempool_queue").tag(tags::MEMPOOL).summary("Payments in the next seven blocks and who signed them")
            .description("Every payment waiting in the next seven blocks, block by block, and everybody who signed one, as a list of one step from nothing: `GET /api/mempool/queue/diff/{since}` then gives the steps after it, a new one every 5 seconds, so ask for this once and follow. A payment is known by its number, not its ID: `GET /api/mempool/queue/{version}/{payment}` turns one into the other. A person is a key that signed: one in the script, or handed in beside it, for which a signature in the payment holds. Of a 2-of-3 those are the two who signed. The first who signs for a script's address (`3…` or a long `bc1q…`) is that address instead: so two keys can be one person, and one key several. No key or address is told, only what a picture of somebody needs: the last two bytes of what the key's own address carries, or that script's, how old the address is that they signed for, and how many coins it still holds. A payment is told once that was looked up for everybody who signed it: at once nearly always, and some steps later after a start with a very full mempool. The same two bytes are the same key or address, or chance, never proof of the same person. One to two megabytes, a tenth of it or less where a proxy compresses it.")
            .json_response::<Vec<MempoolQueueStep>>().not_modified(),
    )).api_route("/api/mempool/queue/diff/{since}", get_with(
        async |headers: HeaderMap, Path(path): Path<MempoolQueueDiffParam>, _: Empty, RequestState(state): RequestState| {
            mempool_queue::serve(state, &headers, path.since).await
        },
        |op| op.id("get_mempool_queue_diff").tag(tags::MEMPOOL).summary("Changes to the payments in the next seven blocks")
            .description("Every step after the one you hold, oldest first; pass its `to` as `since`. An empty list if there is none yet, with `304` for `If-None-Match`. There is a new one every 5 seconds, if anything changed. On mainnet something always does: no step for more than 30 seconds means that this server has lost its node or is behind the chain, and what you hold grows old. The last 60 are kept: for an older `since`, another server's or one from before a restart, the answer is the one step of `GET /api/mempool/queue`, which has no `from` and replaces all you hold. After each step compare its `sum` with yours: if they differ, ask for the whole again. `behind` as `since` gives all who wait behind the seventh block, those that look alike in one pile, as one step from nothing whose `to` begins with `behind`: go on with that. What follows `behind-` is the `to` of the queue at the same moment. Some of the queue's steps have none there, more of them the more wait. If the answer had a `bitview-origin` header, several servers share this address: go on at the URL it names, as numbers and versions are one server's own.")
            .json_response::<Vec<MempoolQueueStep>>().not_modified(),
    )).api_route("/api/mempool/queue/{version}/{payment}", get_with(
        async |headers: HeaderMap, Path(path): Path<MempoolQueuePaymentParam>, _: Empty, RequestState(state): RequestState| {
            mempool_queue::serve_payment(state, &headers, path.version, path.payment).await
        },
        |op| op.id("get_mempool_queue_payment").tag(tags::MEMPOOL).summary("Payment by its number in the queue, or its ID")
            .description("A payment of the queue by its `number` in the version you hold (the `to` of your last step), or by its transaction ID: both, to turn one into the other. Of a pile behind the seventh block only the one that came first is known. `404` if that version has no such payment, and once three newer ones are out: take the steps since, then ask with the number it has now. The version just before a step with `found` is answered until two more such steps are out after that one, as a payment that left with a block has no newer number.")
            .json_response::<MempoolQueuePayment>().not_modified().not_found(),
    )).api_route("/api/block-template", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built(&headers, state.mempool(), |q| q.block_template_json()).await
        },
        |op| op.id("get_block_template").tag(tags::MEMPOOL).summary("Next block template")
            .description("A template for the next block, ready for a miner to complete (BIP 22), built by Bitview from the mempool. Its transactions are projected block 0's in its order, as `GET /api/mempool-blocks/0` serves them, every parent before its children. It holds `version`, `previousblockhash`, `transactions` (each with `data`, `txid`, `hash`, `depends`, `fee`, `sigops`, `weight`), `coinbasevalue` (the subsidy plus the transactions' fees), `target`, `bits`, `curtime`, `mintime` (the tip's median time past plus one, raised by BIP 94 and BIP 54 at a retarget's edges, as Bitcoin Core computes it), `height`, `default_witness_commitment` and the rest, the format pools and mining software read. A complete block once a miner adds a coinbase paying `coinbasevalue` and carrying `default_witness_commitment`. Built once per projection of block 0 and dated as the request arrives (`curtime`), always on the current tip: `503` for the moment after a new block, until block 0 is projected on it. Bitcoin Core doesn't validate it first: check it as any template from a third party. Only on mainnet and regtest: 404 elsewhere.\n\n*[BIP 22](https://github.com/bitcoin/bips/blob/master/bip-0022.mediawiki)*")
            .json_response::<BlockTemplate>().not_modified().not_found(),
    ))
}
