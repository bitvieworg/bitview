use aide::axum::{
    ApiRouter,
    routing::{get_with, post_with},
};
use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path, Query as UrlQuery},
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use bitview_query::{
    BATCH_OUTSPENDS, Error as QueryError, KIND_TXS_PER_REQUEST, Query, RepresentationId, ResolvedConfirmedTx,
    ResolvedTransaction, Result as QueryResult,
};
use bitview_api::{KindTxs, MerkleProof, RbfResponse, TxProgress};
use bitview_primitives::{Hex, Timestamp, Transaction, TxIndex, TxStatus, Txid, Vout};
use bitview_api::{Cpfp, TxOutspend};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, de::Error as _};
use serde_json::to_vec;
use tower_http::limit::RequestBodyLimitLayer;

use super::broadcast;
use crate::{
    AppState, Error,
    answer::{Answer, Content, JSON, Settle},
    api::tags,
    etag::Etag,
    extended::TransformResponseExtended,
    params::{Empty, TxidsParam},
    request_state::RequestState,
};

const TEXT: &str = "text/plain";

#[derive(Deserialize, JsonSchema)]
struct TxIndexParam {
    /// Global transaction index across the chain
    #[serde(deserialize_with = "bitview_api::de_plain")]
    index: TxIndex,
}

#[derive(Deserialize, JsonSchema)]
struct TxidParam {
    txid: Txid,
}

#[derive(Deserialize, JsonSchema)]
struct TxidVout {
    txid: Txid,
    /// Output index
    #[serde(deserialize_with = "bitview_api::de_plain")]
    vout: Vout,
}

/// Esplora's cap on the `txids` of one `/api/txs/outspends`, as mempool.space's.
pub(super) const MAX_OUTSPENDS_TXIDS: usize = 50;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct TxsOutspendsQuery {
    /// Transaction IDs, separated by commas: at most `outspends_txids_per_request` of `x-limits`
    /// (in `/openapi.json`)
    #[serde(deserialize_with = "comma_separated_txids")]
    #[schemars(with = "String", example = &"4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b")]
    txids: Vec<Option<Txid>>,
}

/// Each entry, `None` for one that isn't a txid, counted before any is read, as Esplora does.
fn comma_separated_txids<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<Option<Txid>>, D::Error> {
    let text = String::deserialize(deserializer)?;
    if text.split(',').nth(MAX_OUTSPENDS_TXIDS).is_some() {
        return Err(D::Error::custom(format!(
            "too many txids, max {MAX_OUTSPENDS_TXIDS} per request"
        )));
    }
    Ok(text.split(',').map(|txid| txid.parse().ok()).collect())
}

#[derive(Deserialize, JsonSchema)]
struct TxKindParam {
    /// Kind of transaction
    #[schemars(example = &"post_quantum_script")]
    kind: String,
}

/// A range of a kind's transactions.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct KindTxsQuery {
    /// Inclusive start: a number from 0, the oldest. Negative numbers count from the end. Omitted, `kind_txs_per_request` of `x-limits` (in `/openapi.json`) before `end`.
    #[serde(default, deserialize_with = "bitview_api::de_plain")]
    start: Option<i64>,
    /// Exclusive end. Negative numbers count from the end. Omitted, `kind_txs_per_request` after `start`, or the latest of them without one.
    #[serde(default, deserialize_with = "bitview_api::de_plain")]
    end: Option<i64>,
}

impl AppState {
    /// [`Self::respond_resolved`] for a transaction in the mempool or on the chain.
    async fn respond_transaction<B: Into<Bytes> + 'static>(
        &self,
        headers: &HeaderMap,
        txid: Txid,
        content_type: &'static str,
        settle: Settle,
        build: fn(&Query, ResolvedTransaction) -> QueryResult<B>,
    ) -> Response {
        self.respond_resolved(
            headers,
            content_type,
            settle,
            move |q| {
                let source = q.resolve_transaction(&txid)?;
                let (identity, settled) = (source.identity(), source.is_settled());
                Ok((source, identity, settled))
            },
            build,
        )
        .await
    }

    /// [`Self::respond_resolved`] for a confirmed transaction's proof. Settled, never committed:
    /// the txid in its address doesn't say which block holds the transaction, so a deeper reorg
    /// can replace even the merkleblock proof's bytes, and browsers are never purged.
    async fn respond_proof<B: Into<Bytes> + 'static>(
        &self,
        headers: &HeaderMap,
        txid: Txid,
        content_type: &'static str,
        build: fn(&Query, ResolvedConfirmedTx) -> QueryResult<B>,
    ) -> Response {
        self.respond_resolved(
            headers,
            content_type,
            Answer::settled,
            move |q| {
                let tx = q.resolve_confirmed_tx(&txid).map_err(|error| match error {
                    // It may be waiting, which the text for an unknown one denies.
                    QueryError::UnknownTxid => QueryError::UnprovenTxid,
                    error => error,
                })?;
                let (identity, settled) = (tx.identity(), tx.is_settled());
                Ok((tx, identity, settled))
            },
            build,
        )
        .await
    }

    /// Outspends (of an output, a transaction or several), which the query builds with what names
    /// them and whether that is settled.
    async fn respond_outspends(
        &self,
        headers: &HeaderMap,
        built: impl FnOnce(&Query) -> QueryResult<(Vec<u8>, RepresentationId, bool)>
        + Clone
        + Send
        + 'static,
    ) -> Response {
        let built_bytes = |_: &Query, bytes| Ok(bytes);
        self.respond_resolved(headers, JSON, Answer::settled, built, built_bytes)
            .await
    }
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/tx-index/{index}", get_with(
        async |headers: HeaderMap, Path(param): Path<TxIndexParam>, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.chain(), move |q| {
                let (txid, settled) = q.txid_by_index(param.index)?;
                let tag = format!("tx-index-{txid}");
                Ok(Answer::ready(tag, Content::text(txid.to_string())).settled(settled))
            }).await
        },
        |op| op.id("get_txid_by_index").tag(tags::TRANSACTIONS).summary("Txid by index")
            .description("The ID of the transaction at a position in the whole chain's order (0 is the first ever), as plain text.")
            .text_response::<Txid>().not_modified().not_found(),
    )).api_route("/api/txs/kind/{kind}", get_with(
        async |headers: HeaderMap, Path(TxKindParam { kind }): Path<TxKindParam>, UrlQuery(range): UrlQuery<KindTxsQuery>,
               RequestState(state): RequestState| {
            state.respond(&headers, state.chain(), move |q| {
                let source = q.resolve_kind_txs(&kind, range.start, range.end)?;
                let settled = source.settled;
                Ok(Answer::new(source.tag.clone(), move |q| Ok(Content::new(JSON, q.kind_txs_json(source)?))).settled(settled))
            }).await
        },
        |op| op.id("get_kind_txs").tag(tags::TRANSACTIONS).summary("Transactions of a kind")
            .description(&format!("The confirmed transactions of one kind, such as `coinjoin` or `inscription`, in full, up to {KIND_TXS_PER_REQUEST} at a time. They are numbered from the oldest: `start` to `end` as in a series, the latest {KIND_TXS_PER_REQUEST} without them. A kind is any the series both flag on each transaction (`has_{{kind}}` or `is_{{kind}}`, by `tx_index`) and count (`{{kind}}_tx_count_cumulative`, by `height`), such as `post_quantum_script`, `p2pk`, `inscription` or `coinjoin`; an unknown one answers 404, with a message that lists every kind. That count is also each block's place in the list: a block's transactions are numbered from the count through the block before it to its own."))
            .json_response::<KindTxs>().not_modified().not_found(),
    )).api_route("/api/v1/cpfp/{txid}", get_with(
        async |headers: HeaderMap, Path(param): Path<TxidParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_resolved(
                &headers,
                JSON,
                Answer::settled,
                move |q| {
                    let source = q.resolve_cpfp(&param.txid)?;
                    let (identity, settled) = (source.identity(), source.is_settled());
                    Ok((source, identity, settled))
                },
                |q, source| q.cpfp_json_resolved(source),
            ).await
        },
        |op| op.id("get_cpfp").tag(tags::TRANSACTIONS).summary("CPFP info")
            .description("A transaction's ancestors and descendants, waiting with it or mined in its block, and the effective fee rate they give it (CPFP, child pays for parent: a child paying more lifts its parent). A mempool transaction answers its live package; a confirmed one its package among its block's transactions; an unknown transaction, or a confirmed one without relatives in its block, `{\"ancestors\":[]}`.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-children-pay-for-parent)*")
            .json_response::<Cpfp>().not_modified(),
    )).api_route("/api/v1/tx/{txid}/rbf", get_with(
        async |headers: HeaderMap, Path(TxidParam { txid }): Path<TxidParam>, _: Empty, RequestState(state): RequestState| {
            match state.query.sync(|q| q.empty_rbf_json(&txid)) {
                Ok(Some((bytes, identity))) => {
                    state.respond_now(&headers, Answer::identified(bytes, identity))
                }
                Err(error) => Error::from(error).into_response(),
                Ok(None) => {
                    state
                        .respond_built(&headers, state.chain(), move |q| {
                            q.tx_rbf_json_resolved(q.resolve_rbf(&txid)?)
                        })
                        .await
                }
            }
        },
        |op| op.id("get_tx_rbf").tag(tags::TRANSACTIONS).summary("RBF replacement history")
            .description("The versions of a transaction that replaced one another before confirming (RBF, replace-by-fee), as a tree. Both `replacements` and `replaces` are null when the server knows of no replacement within the time it keeps them. A history past 63 versions or 4,096 transactions comes cut to its newest part, its root marked `\"truncated\": true`.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-rbf-history)*")
            .json_response::<RbfResponse>().not_modified().not_found(),
    )).api_route("/api/tx/{txid}", get_with(
        async |headers: HeaderMap, Path(param): Path<TxidParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_transaction(
                &headers, param.txid, JSON, Answer::settled, Query::transaction_json_resolved,
            ).await
        },
        |op| op.id("get_tx").tag(tags::TRANSACTIONS).summary("Transaction information")
            .description("Full details of a transaction by txid: inputs, outputs, fee, size, and confirmation status.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction)*")
            .json_response::<Transaction>().not_modified().not_found(),
    )).api_route("/api/tx/{txid}/hex", get_with(
        async |headers: HeaderMap, Path(param): Path<TxidParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_transaction(
                &headers, param.txid, TEXT, Answer::committed, Query::transaction_hex_resolved,
            ).await
        },
        |op| op.id("get_tx_hex").tag(tags::TRANSACTIONS).summary("Transaction hex")
            .description("The raw transaction, as hex text.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-hex)*")
            .text_response::<Hex>().not_modified().not_found(),
    )).api_route("/api/tx/{txid}/merkleblock-proof", get_with(
        async |headers: HeaderMap, Path(param): Path<TxidParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_proof(&headers, param.txid, TEXT, Query::merkleblock_proof_resolved).await
        },
        |op| op.id("get_tx_merkleblock_proof").tag(tags::TRANSACTIONS).summary("Transaction merkleblock proof")
            .description("Proof that a transaction is in its block, as a `merkleblock` message in hex (BIP 37).\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-merkleblock-proof)*")
            .text_response::<Hex>().not_modified().not_found(),
    )).api_route("/api/tx/{txid}/merkle-proof", get_with(
        async |headers: HeaderMap, Path(param): Path<TxidParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_proof(&headers, param.txid, JSON, |q, tx| {
                Ok(to_vec(&q.merkle_proof_resolved(tx)?)?)
            }).await
        },
        |op| op.id("get_tx_merkle_proof").tag(tags::TRANSACTIONS).summary("Transaction merkle proof")
            .description("Proof that a confirmed transaction is in its block: the hashes that link it to the block's merkle root. With them come the block's height and the transaction's position in it.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-merkle-proof)*")
            .json_response::<MerkleProof>().not_modified().not_found(),
    )).api_route("/api/tx/{txid}/outspend/{vout}", get_with(
        async |headers: HeaderMap, Path(TxidVout { txid, vout }): Path<TxidVout>, _: Empty, RequestState(state): RequestState| {
            state.respond_outspends(&headers, move |q| q.outspend_json(&txid, vout)).await
        },
        |op| op.id("get_tx_outspend").tag(tags::TRANSACTIONS).summary("Output spend status")
            .description("Whether one output of a transaction has been spent and, if so, by which transaction. An output no known transaction holds is unspent.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspend)*")
            .json_response::<TxOutspend>().not_modified(),
    )).api_route("/api/tx/{txid}/outspends", get_with(
        async |headers: HeaderMap, Path(TxidParam { txid }): Path<TxidParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_outspends(&headers, move |q| q.outspends_json(&txid)).await
        },
        |op| op.id("get_tx_outspends").tag(tags::TRANSACTIONS).summary("All output spend statuses")
            .description("Whether each of a transaction's outputs has been spent and, if so, by which transaction, in output order.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspends)*")
            .json_response::<Vec<TxOutspend>>().not_modified().not_found(),
    )).api_route("/api/tx/{txid}/progress", get_with(
        async |headers: HeaderMap, Path(param): Path<TxidParam>, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.chain(), move |q| {
                let (progress, settled) = q.transaction_progress(&param.txid)?;
                Ok(Answer::built(Content::json(&progress)?).settled(settled))
            }).await
        },
        |op| op.id("get_transaction_progress").tag(tags::TRANSACTIONS).summary("Where a payment stands")
            .description("Whether a payment waits, is in a block, was replaced or was dropped, and what that means for it: its place in the line, when it should be in a block, what a new version of it would have to pay, the block it is in, or what replaced it.\n\n`minutes` is a range first, `early` to `late`, then the `likely` time. It is given for the next three blocks only (`position.block` 0 to 2): further back there is just the place. Of 21,000 payments first seen from 4 to 17 December 2026, 78% were given a time, and 88% of those were in a block within it; most of the rest came later or never. The other 22% stood further back, or their range was over 6 hours wide. Asked while they wait, the times hold less often: of all that waited in the next three blocks at any hour from 4 to 16 December 2026, however long already, 61% were given a time, and 79% of those were in a block within it. A payment that ten blocks have passed over, taking others as cheap or cheaper, is given none: a time told then was wrong more often than right. It can still be mined. The times are weakest for payments under 0.21 sat/vB that stand in the second or third block: 76% of those were in a block within theirs. Those days held no jam. None is given either until the server has followed the mempool for an hour.\n\n`fee` and the amounts in `bump` are whole fees in sats, not rates: over `vsize` they are sat/vB. Only whoever sent the payment can make a new version.\n\nThe chain comes first: a payment replaced in the mempool but mined after all is `mined`. One this server hasn't seen yet, or no longer remembers, is `unknown`: it remembers a payment for an hour after it left the mempool, and a replaced one for a day after its last version did.")
            .json_response::<TxProgress>().not_modified(),
    )).api_route("/api/txs/outspends", get_with(
        async |headers: HeaderMap, UrlQuery(TxsOutspendsQuery { txids }): UrlQuery<TxsOutspendsQuery>,
               RequestState(state): RequestState| {
            state.respond_outspends(&headers, move |q| q.txs_outspends_json(&txids)).await
        },
        |op| op.id("get_txs_outspends").tag(tags::TRANSACTIONS).summary("Output spend statuses of several transactions")
            .description(&format!("Whether each output of up to {MAX_OUTSPENDS_TXIDS} transactions has been spent and, if so, by which transaction: one array per transaction, in the order asked, each as `GET /api/tx/{{txid}}/outspends` answers it. A transaction not found, or a value that isn't a transaction ID, gets an empty array. Together they may have {BATCH_OUTSPENDS} outputs.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspends)*"))
            .json_response::<Vec<Vec<TxOutspend>>>().not_modified(),
    )).api_route("/api/tx/{txid}/raw", get_with(
        async |headers: HeaderMap, Path(param): Path<TxidParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_transaction(
                &headers, param.txid, "application/octet-stream", Answer::committed, Query::transaction_raw_resolved,
            ).await
        },
        |op| op.id("get_tx_raw").tag(tags::TRANSACTIONS).summary("Transaction raw")
            .description("The raw transaction, as binary data.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-raw)*")
            .binary_response().not_modified().not_found(),
    )).api_route("/api/tx/{txid}/status", get_with(
        async |headers: HeaderMap, Path(param): Path<TxidParam>, _: Empty, RequestState(state): RequestState| {
            let txid = param.txid;
            state.respond(&headers, state.chain(), move |q| {
                let (status, settled) = q.transaction_status(&txid)?;
                Ok(Answer::built(Content::json(&status)?).settled(settled))
            }).await
        },
        |op| op.id("get_tx_status").tag(tags::TRANSACTIONS).summary("Transaction status")
            .description("Whether a transaction is confirmed and, if so, its block's height, hash and time. A transaction not in the chain, pending or unknown, is `{\"confirmed\":false}`.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-status)*")
            .json_response::<TxStatus>().not_modified(),
    )).api_route("/api/v1/transaction-times", get_with(
        async |headers: HeaderMap, params: TxidsParam, RequestState(state): RequestState| {
            state.respond(&headers, state.mempool(), move |q| {
                let (times, hash) = q.transaction_times_with_hash(&params.txids)?;
                Ok(Answer::ready(Etag::content(hash), Content::json(&times)?))
            }).await
        },
        |op| op.id("get_transaction_times").tag(tags::TRANSACTIONS).summary("Transaction first-seen times")
            .description("When each of the given transactions was first seen in the mempool, as UNIX times in seconds, in the order asked. Known for those in the mempool and those that recently left it other than by replacement (mined ones included); 0 otherwise.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-times)*")
            .json_response::<Vec<Timestamp>>().not_modified(),
    ))
    .api_route(
        "/api/tx",
        post_with(
            broadcast::serve,
            |op| {
                op.id("post_tx")
                    .tag(tags::TRANSACTIONS)
                    .summary("Broadcast transaction")
                    .description(&format!("Sends a signed transaction to the Bitcoin network, through the server's node, and answers its ID as plain text. The body is the raw transaction as hexadecimal text (at most {} request bytes, including whitespace: a standard transaction's largest size). No responses are cached. Cancellation or a transport error after dispatch may leave the submission outcome unknown; do not automatically retry.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#post-transaction)*", broadcast::MAX_BODY_BYTES))
                    .text_response::<Txid>()
                    .error_response::<413>("Request body too large")
            },
        )
        .layer((
            RequestBodyLimitLayer::new(broadcast::MAX_BODY_BYTES),
            DefaultBodyLimit::disable(),
        )),
    )
}
