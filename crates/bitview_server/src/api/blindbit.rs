//! BlindBit oracle v1's HTTP API, the one silent payments light wallets speak (spdk and Dana, Bull
//! Bitcoin, blindbitd), under `/blindbit/mainnet/` as on silentpayments.dev's public oracle: a
//! wallet switches by changing the host.

use aide::axum::{
    ApiRouter,
    routing::{get_with, post_with},
};
use axum::{
    Json,
    extract::{DefaultBodyLimit, Path, Query as QueryParams},
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use bitview_query::{BlindbitBlock, BlindbitOutputs, DUST_FLOOR, Query, Result as QueryResult};
use bitview_api::{
    BlindbitBlockHash, BlindbitBlockHeight, BlindbitFilter, BlindbitFilterKind, BlindbitInfo,
    BlindbitSpentIndex, BlindbitUtxo,
};
use bitview_primitives::{Height, Sats, Tweak, Txid};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tower_http::limit::RequestBodyLimitLayer;

use super::broadcast;
use crate::{
    AppState,
    answer::Answer,
    api::tags,
    error::Result,
    extended::TransformResponseExtended,
    params::{Empty, HeightParam},
    request_state::RequestState,
};

/// The routes' prefix: BlindBit's paths, under the public oracle's mount point.
const PREFIX: &str = "/blindbit/mainnet";

/// BlindBit's dust limit on tweak lists.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DustLimitQuery {
    /// Minimum Taproot output value in sats. Defaults to 0.
    #[serde(
        default,
        rename = "dustLimit",
        deserialize_with = "bitview_api::de_plain"
    )]
    dust_limit: u64,
}

impl DustLimitQuery {
    fn limit(&self) -> Sats {
        Sats::new(self.dust_limit)
    }
}

#[derive(Deserialize, JsonSchema)]
struct BlindbitFilterParam {
    kind: BlindbitFilterKind,
    #[serde(deserialize_with = "bitview_api::de_plain")]
    height: Height,
}

/// BlindBit's transaction submission body.
#[derive(Deserialize, JsonSchema)]
struct ForwardTx {
    /// The raw transaction, hexadecimal.
    data: String,
}

fn block_tag(route: &str, height: Height, block: &BlindbitBlock) -> String {
    format!("blindbit-{route}-{height}-{}", block.hash())
}

impl AppState {
    /// A per-block route whose answer lasts as long as the block (it changes only if a reorg
    /// replaces the block): `route` names its cache tags (with what else selects the answer), and
    /// `build` reads it.
    async fn respond_blindbit<T: Serialize + 'static>(
        &self,
        headers: &HeaderMap,
        height: Height,
        route: String,
        build: impl FnOnce(&Query, &BlindbitBlock) -> QueryResult<T> + Clone + Send + 'static,
    ) -> Response {
        self.respond(headers, self.chain(), move |q| {
            let block = q.blindbit_block(height)?;
            let tag = block_tag(&route, height, &block);
            let settled = block.is_settled();
            Ok(Answer::json(tag, move |q| build(q, &block)).settled(settled))
        })
        .await
    }

    /// A per-block route that says what's spent as of the tip, of the Taproot outputs of the
    /// block's eligible transactions holding at least `least`: its answer lasts until one of them
    /// is spent. The tag and `build` read the same selection of them.
    async fn respond_blindbit_spends<T: Serialize + 'static>(
        &self,
        headers: &HeaderMap,
        height: Height,
        route: String,
        least: Sats,
        build: impl FnOnce(&Query, &BlindbitOutputs) -> QueryResult<T> + Clone + Send + 'static,
    ) -> Response {
        self.respond(headers, self.chain(), move |q| {
            let outputs = q.blindbit_outputs(q.blindbit_block(height)?, least)?;
            let tag = format!(
                "{}-{}",
                block_tag(&route, height, outputs.block()),
                outputs.key()
            );
            let settled = outputs.is_final();
            Ok(Answer::json(tag, move |q| build(q, &outputs)).settled(settled))
        })
        .await
    }

    /// A route about the tip alone.
    async fn respond_blindbit_tip<T: Serialize + 'static>(
        &self,
        headers: &HeaderMap,
        route: &'static str,
        build: fn(Height) -> T,
    ) -> Response {
        self.respond(headers, self.chain(), move |q| {
            let (height, hash) = q.blindbit_tip()?;
            let tag = format!("blindbit-{route}-{hash}");
            Ok(Answer::json(tag, move |_| Ok(build(height))))
        })
        .await
    }
}

fn info(height: Height) -> BlindbitInfo {
    BlindbitInfo {
        network: "main".into(),
        height,
        tweaks_only: false,
        tweaks_full_basic: false,
        tweaks_full_with_dust_filter: true,
        tweaks_cut_through_with_dust_filter: true,
    }
}

/// Submits a transaction to the node, BlindBit's way: its hex as `data` in a JSON body. Answers
/// its txid as a JSON string (BlindBit answers an empty 200, which spdk can't read).
async fn forward_tx(
    _: Empty,
    RequestState(state): RequestState,
    Json(body): Json<ForwardTx>,
) -> Result<Response> {
    Ok(Json(broadcast::submit(&state, &body.data).await?).into_response())
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    if !bitview_query::silent_payments_available() {
        return router;
    }
    router.api_route(&format!("{PREFIX}/info"), get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_blindbit_tip(&headers, "info", info).await
        },
        |op| op.id("get_blindbit_info").tag(tags::SILENT_PAYMENTS).summary("Server info")
            .description("What this silent payments server covers: its network, its last indexed block and the kinds of tweaks it serves. The kinds are the full index and cut-through (without fully spent transactions), both taking a dust limit.")
            .json_response::<BlindbitInfo>().not_modified(),
    )).api_route(&format!("{PREFIX}/block-height"), get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_blindbit_tip(&headers, "block-height", |block_height| {
                BlindbitBlockHeight { block_height }
            }).await
        },
        |op| op.id("get_blindbit_block_height").tag(tags::SILENT_PAYMENTS).summary("Last indexed block")
            .description("The height of the last indexed block.")
            .json_response::<BlindbitBlockHeight>().not_modified(),
    )).api_route(&format!("{PREFIX}/block-hash/{{height}}"), get_with(
        async |headers: HeaderMap, Path(path): Path<HeightParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_blindbit(
                &headers,
                path.height,
                "block-hash".into(),
                |_, block| Ok(BlindbitBlockHash { block_hash: *block.hash() }),
            ).await
        },
        |op| op.id("get_blindbit_block_hash").tag(tags::SILENT_PAYMENTS).summary("Block hash")
            .description("The hash of the block at a height.")
            .json_response::<BlindbitBlockHash>().not_modified().not_found(),
    )).api_route(&format!("{PREFIX}/tweak-index/{{height}}"), get_with(
        async |headers: HeaderMap, Path(path): Path<HeightParam>, QueryParams(query): QueryParams<DustLimitQuery>,
               RequestState(state): RequestState| {
            // No transaction below the floor is held: a lower limit answers as the floor.
            let dust_limit = query.limit().max(DUST_FLOOR);
            state.respond_blindbit(
                &headers,
                path.height,
                format!("tweak-index-{dust_limit}"),
                move |q, block| q.blindbit_tweak_index(block, dust_limit),
            ).await
        },
        |op| op.id("get_blindbit_tweak_index").tag(tags::SILENT_PAYMENTS).summary("Tweak index")
            .description("What a light wallet needs to find silent payments in a block: one public value (a tweak) for each transaction that could hold one. Those are the block's eligible transactions with a Taproot output of at least `dustLimit` sats; tweaks are compressed points in hex, in block order. A light wallet multiplies each by its scan key and tests the resulting output keys against the block's new outputs (`GET /blindbit/mainnet/filter/{kind}/{height}`, kind `new-utxos`). `dustLimit` is optional and takes any value, as BlindBit takes it (0 when left out), but transactions whose Taproot outputs all hold less than 600 sats aren't held, so any limit below 600 answers as 600.")
            .json_response::<Vec<Tweak>>().not_modified().not_found(),
    )).api_route(&format!("{PREFIX}/tweaks/{{height}}"), get_with(
        async |headers: HeaderMap, Path(path): Path<HeightParam>, QueryParams(query): QueryParams<DustLimitQuery>,
               RequestState(state): RequestState| {
            let dust_limit = query.limit();
            state.respond_blindbit_spends(
                &headers,
                path.height,
                format!("tweaks-{dust_limit}"),
                dust_limit,
                |q, outputs| q.blindbit_tweaks(outputs),
            ).await
        },
        |op| op.id("get_blindbit_tweaks").tag(tags::SILENT_PAYMENTS).summary("Cut-through tweaks")
            .description("The tweaks of a block's transactions that may still hold an unspent silent payment, leaving out the fully spent ones. They are those of `GET /blindbit/mainnet/tweak-index/{height}` whose transaction still has an unspent Taproot output of at least `dustLimit` sats, as of the last indexed block: what a wallet restoring its balance alone scans. The wallet's limit applies to unspent outputs even below 600 sats.")
            .json_response::<Vec<Tweak>>().not_modified().not_found(),
    )).api_route(&format!("{PREFIX}/filter/{{kind}}/{{height}}"), get_with(
        async |headers: HeaderMap, Path(path): Path<BlindbitFilterParam>, _: Empty, RequestState(state): RequestState| {
            let kind = path.kind;
            state.respond_blindbit(
                &headers,
                path.height,
                format!("filter-{kind}"),
                move |q, block| q.blindbit_filter(block, kind),
            ).await
        },
        |op| op.id("get_blindbit_filter").tag(tags::SILENT_PAYMENTS).summary("Block filter")
            .description("A compact filter that tells a wallet whether a block may pay to or spend one of the wallet's own Taproot outputs, without downloading the block. It is a BIP158 Golomb-coded set (P = 19, M = 784,931, keyed by the block hash) of the block's new Taproot output keys (`new-utxos`, the x-only keys) or of its spends of Taproot outputs (`spent`, hashed as in `GET /blindbit/mainnet/spent-index/{height}`). Repeated elements count once, as in BIP158 (BlindBit repeats them), which leaves every membership test's answer the same.")
            .json_response::<BlindbitFilter>().not_modified().not_found(),
    )).api_route(&format!("{PREFIX}/spent-index/{{height}}"), get_with(
        async |headers: HeaderMap, Path(path): Path<HeightParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_blindbit(
                &headers, path.height, "spent-index".into(),
                |q, block| q.blindbit_spent_index(block),
            ).await
        },
        |op| op.id("get_blindbit_spent_index").tag(tags::SILENT_PAYMENTS).summary("Spent index")
            .description("Short hashes of the Taproot outputs a block spends, so a wallet can tell whether any was its own. Each is the first 8 bytes of `sha256(txid ‖ vout ‖ block hash)` in hex (the txid and this block's hash in internal byte order, the vout little-endian): a wallet hashes its own outpoints to find which this block spends. Always an object, even when empty (BlindBit then answers `[]`, which spdk can't read).")
            .json_response::<BlindbitSpentIndex>().not_modified().not_found(),
    )).api_route(&format!("{PREFIX}/utxos/{{height}}"), get_with(
        async |headers: HeaderMap, Path(path): Path<HeightParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_blindbit_spends(
                &headers, path.height, "utxos".into(), Sats::ZERO,
                |q, outputs| q.blindbit_utxos(outputs),
            ).await
        },
        |op| op.id("get_blindbit_utxos").tag(tags::SILENT_PAYMENTS).summary("Taproot outputs")
            .description("The Taproot outputs of a block's transactions that could hold a silent payment, each marked spent or not. The transactions are those `GET /blindbit/mainnet/tweak-index/{height}` lists, in block order; spent is as of the last indexed block. `block_height` and `timestamp` are the block's (BlindBit sends 0 for the height, and for the time of spent outputs). An output whose key isn't a point on the curve is left out: it can't be a payment, and spdk refuses a whole block over one.")
            .json_response::<Vec<BlindbitUtxo>>().not_modified().not_found(),
    ))
    .api_route(
        &format!("{PREFIX}/forward-tx"),
        post_with(forward_tx, |op| {
            op.id("post_blindbit_forward_tx")
                .tag(tags::SILENT_PAYMENTS)
                .summary("Broadcast transaction")
                .description("Sends a signed transaction to the Bitcoin network through the server's node, as `POST /api/tx` does. The body is `{\"data\": \"<hex>\"}`, the raw transaction in hex; the answer is its txid as a JSON string. No responses are cached.")
                .json_response::<Txid>()
                .error_response::<413>("Request body too large")
        })
        .layer((
            RequestBodyLimitLayer::new(broadcast::MAX_BODY_BYTES + 64),
            DefaultBodyLimit::disable(),
        )),
    )
}
