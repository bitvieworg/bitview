use aide::axum::{ApiRouter, routing::get_with};
use std::{
    pin::Pin,
    task::{Context, Poll, ready},
};

use axum::{
    body::Bytes,
    extract::{Path, Query},
    http::{HeaderMap, HeaderName, HeaderValue, Method},
    response::Response,
};
use bitview_primitives::BlockHashPrefix;
use bitview_query::{
    AddrHistoryRange, NextAddrTxs, PreparedAddrTxs, Query as BitviewQuery, ReadMode, ResolvedAddrChainTxs,
    Result as QueryResult,
};
use bitview_api::{
    AddressBalances, AddressBreakdown, AddressExposed, AddressHashPrefixMatches, AddressHistory, AddressStats,
    AddressTxBrief, AddressTxSummary, AddressValidation, ErrorCode, ExposedBalances, Format, HeightOrDate, HistoryOrder, RangeIndex, Utxo,
};
use bitview_primitives::{Address, Transaction, Txid, notes::PER_ADDRESS, tag_hash};
use bitview_api::AddressOutputType;
use http_body::Frame;
use schemars::JsonSchema;
use serde::Deserialize;
use tokio::{
    sync::{Semaphore, mpsc},
    task::{JoinError, JoinHandle, spawn_blocking},
};
use tracing::debug;

use crate::{
    AppState, Error,
    answer::{Answer, Built, Content, JSON, Streamed},
    api::tags,
    etag::Etag,
    extended::TransformResponseExtended,
    gates::Gate,
    params::{Empty, HeightOrDateParam},
    request_state::RequestState,
};

/// Esplora's page sizes, defaults and maxima of `max_txs`, as mempool.space's: `/txs`, our own
/// `/txs/brief` and `/txs/mempool` return up to `TXS_PAGE` (on the first two mempool entries first,
/// the chain filling the rest), `/txs/chain` up to `CHAIN_PAGE`, `/txs/summary` up to `SUMMARY_PAGE`.
const TXS_PAGE: usize = 50;
const CHAIN_PAGE: usize = 25;
const SUMMARY_PAGE: usize = 5_000;

/// Closes the descriptions of the three lists of whole transactions (`/txs`, `/txs/chain` and its next pages).
const LIGHTER_LISTS: &str = "Two lists are far smaller, about 140 bytes a transaction, because they leave out inputs, outputs and fees. \
    `GET /api/address/{address}/txs/brief` gives only the latest 50, those waiting in the mempool included: each one's ID, \
    `value` (the satoshis the address received less those it spent), any look-alike addresses and, once it is in a block, the \
    block's height and time. `GET /api/address/{address}/txs/summary` gives the whole confirmed history, up to 5,000 a page, \
    without those waiting: each one's ID, `value`, block height and time, and place in the block.";

/// How many payments not in a block yet a history leaves out, when it does.
const WAITING_LEFT_OUT: HeaderName = HeaderName::from_static("bitview-waiting-left-out");

/// Pages whose JSON is estimated past this are written as the client reads them, so a slow
/// reader holds what its page is built from, not the page's JSON.
const STREAMED_FROM: usize = 512 * 1024;

/// A streamed page's chunks are whole transactions, written until one passes this.
const PAGE_CHUNK: usize = 256 * 1024;

/// Chunks a streamed page's writer may be ahead of the one being sent.
const CHUNKS_AHEAD: usize = 2;

/// Pages read ahead at once. One more is dropped, not queued: its request reads it then.
static READS_AHEAD: Semaphore = Semaphore::const_new(2);

/// Reads the page a client walking a history asks for next, while this one is sent. Only the
/// system's file cache keeps it, and nothing notes who asked.
fn read_ahead(q: &BitviewQuery, next: Option<NextAddrTxs>) {
    let Some(next) = next else { return };
    let Ok(permit) = READS_AHEAD.try_acquire() else {
        return;
    };
    let q = q.clone();
    spawn_blocking(move || {
        let _permit = permit;
        // (Its request answers with the error, if it still stands.)
        if let Err(error) = q.read_ahead(next) {
            debug!("Address page not read ahead: {error}");
        }
    });
}

/// A transactions page: none for a `HEAD`, whose length isn't known before the page is written.
fn txs_page(
    is_head: bool,
    prepare: impl FnOnce() -> QueryResult<PreparedAddrTxs>,
) -> QueryResult<Built> {
    if is_head {
        return Ok(Streamed::lengthless(JSON).into());
    }
    let mut page = prepare()?;
    if page.estimated_json_bytes() < STREAMED_FROM {
        let mut json = Vec::with_capacity(page.estimated_json_bytes());
        page.write_next(&mut json, usize::MAX);
        // The budget charges a body by its length: an estimate missed either way is given back.
        json.shrink_to_fit();
        return Ok(Content::new(JSON, json).into());
    }
    // The chunks queued, the one being written and the one being sent: never more than the
    // page's JSON, which a page of a few large transactions fills in fewer chunks.
    let chunks = (CHUNKS_AHEAD + 2) * (PAGE_CHUNK + page.largest_tx_json_bytes());
    let held = page.held_bytes() + chunks.min(page.estimated_json_bytes());
    let body = PageBody {
        page: Some(page),
        writer: None,
    };
    Ok(Streamed::new(JSON, body, held).into())
}

/// A streamed transactions page. One blocking thread writes its chunks while they are sent, so
/// writing overlaps sending and never holds a worker (one transaction's JSON reaches 16 MB); a
/// client that stops reading stops the writer `CHUNKS_AHEAD` chunks on, and one that leaves
/// ends it.
struct PageBody {
    /// Until the first poll starts its writer.
    page: Option<PreparedAddrTxs>,
    writer: Option<(mpsc::Receiver<Bytes>, JoinHandle<()>)>,
}

fn write_chunks(mut page: PreparedAddrTxs) -> (mpsc::Receiver<Bytes>, JoinHandle<()>) {
    let (chunks, received) = mpsc::channel(CHUNKS_AHEAD);
    let writer = spawn_blocking(move || {
        let mut more = true;
        while more {
            let mut chunk = Vec::with_capacity(PAGE_CHUNK);
            more = page.write_next(&mut chunk, PAGE_CHUNK);
            // Refused once the client is gone.
            if chunks.blocking_send(chunk.into()).is_err() {
                return;
            }
        }
    });
    (received, writer)
}

impl http_body::Body for PageBody {
    type Data = Bytes;
    type Error = JoinError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, JoinError>>> {
        if let Some(page) = self.page.take() {
            self.writer = Some(write_chunks(page));
        }
        let Some((chunks, writer)) = &mut self.writer else {
            return Poll::Ready(None);
        };
        if let Some(chunk) = ready!(chunks.poll_recv(cx)) {
            return Poll::Ready(Some(Ok(Frame::data(chunk))));
        }
        // Every chunk is sent: a writer that stopped short (it panicked) fails the response.
        let ended = ready!(Pin::new(writer).poll(cx));
        self.writer = None;
        Poll::Ready(ended.err().map(Err))
    }

    fn is_end_stream(&self) -> bool {
        self.page.is_none() && self.writer.is_none()
    }
}

#[derive(Deserialize, JsonSchema)]
struct AddressAfterTxidParam {
    #[serde(rename = "address")]
    addr: Address,

    /// Last txid from the previous page (return transactions strictly older than this)
    after_txid: Txid,
}

#[derive(Deserialize, JsonSchema)]
struct AddressHashPrefixParam {
    address_type: AddressOutputType,
    /// First 1–16 hexadecimal nibbles of the RapidHash v3 hash over the raw
    /// address payload bytes.
    #[schemars(extend("pattern" = "^[0-9a-f]{1,16}$"), example = &"0a1b")]
    prefix: String,
}

#[derive(Deserialize, JsonSchema)]
struct AddressParam {
    #[serde(rename = "address")]
    addr: Address,
}

/// A page of an address's transactions, mempool ones first.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AddressTxsQuery {
    /// Continue after this transaction, a mempool or a confirmed one: the older ones (a confirmed
    /// cursor skips the mempool). One that is neither answers 422.
    after_txid: Option<Txid>,
    /// Transactions to return, at most 50 (the default); larger values return 50.
    #[serde(default, deserialize_with = "bitview_api::de_plain")]
    max_txs: Option<usize>,
}

/// A page of an address's confirmed transactions.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AddressChainTxsQuery {
    /// Transactions to return, at most 25 (the default); larger values return 25.
    #[serde(default, deserialize_with = "bitview_api::de_plain")]
    max_txs: Option<usize>,
}

/// A page of an address's mempool transactions.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AddressMempoolTxsQuery {
    /// Transactions to return, at most 50 (the default); larger values return 50.
    #[serde(default, deserialize_with = "bitview_api::de_plain")]
    max_txs: Option<usize>,
}

/// The transactions before one to summarise.
#[derive(Deserialize, JsonSchema)]
struct AddressSummaryAfterParam {
    #[serde(rename = "address")]
    addr: Address,

    /// Last txid from the previous page (return transactions strictly older than this). A value
    /// that isn't a txid is ignored, as mempool.space does.
    #[schemars(example = &"4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b")]
    last_seen_txid: String,
}

/// How many of an address's confirmed transactions to summarise.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AddressSummaryQuery {
    /// Transactions to return, at most 5000 (the default); larger values return 5000, as does
    /// anything but a whole number, as mempool.space answers.
    max_txs: Option<String>,
}

/// What to read of an address's history.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AddressHistoryQuery {
    /// From this block on: a height, a date (its first block, UTC) or a UTC time; a negative number counts back from the
    /// last block.
    start: Option<RangeIndex>,
    /// Up to this block, not included, written as `start`: `end=2026-01-01` ends with the last block of 2025. Payments not
    /// in a block yet are then left out.
    end: Option<RangeIndex>,
    /// `newest` (default) or `oldest` first.
    #[serde(default)]
    order: HistoryOrder,
    /// Only the payments older than this transaction, or with `order=oldest` the newer ones: one of the address's in a
    /// block, the last row's `txid` for the next page. Any other answers 422.
    after_txid: Option<Txid>,
    /// Rows to return, from the first in the order asked, at most 100, beside those of payments not in a block yet.
    /// Without it, everything asked for has to fit in 100, or the request is refused.
    #[serde(default, deserialize_with = "bitview_api::de_plain")]
    limit: Option<usize>,
    #[serde(default)]
    format: Format,
}

/// `max_txs` within `page`, the route's default and maximum, as mempool.space's Esplora caps it.
fn page_size(max_txs: Option<usize>, page: usize) -> usize {
    max_txs.map_or(page, |max_txs| max_txs.min(page))
}

#[derive(Deserialize, JsonSchema)]
struct ValidateAddressParam {
    /// Bitcoin address to validate: 2 to 130 letters and digits (a P2PK public key in hex is 130);
    /// anything else answers 400, as mempool.space does
    #[schemars(
        example = &"04678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5f",
        example = &"1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa",
        example = &"notavalidaddr",
        example = &"bc1qinvalid"
    )]
    #[serde(rename = "address")]
    addr: String,
}

impl ValidateAddressParam {
    /// The address when it could be one by its characters, as mempool.space checks before asking
    /// its node; 400 otherwise.
    fn checked(&self) -> Result<&str, Error> {
        let len = self.addr.len();
        if (2..=130).contains(&len) && self.addr.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            Ok(&self.addr)
        } else {
            Err(Error::new(
                axum::http::StatusCode::BAD_REQUEST,
                ErrorCode::InvalidAddress,
                "Invalid address",
            ))
        }
    }
}

impl AppState {
    async fn respond_address_balances(&self, headers: &HeaderMap, point: Option<HeightOrDate>) -> Response {
        self.respond(headers, self.chain(), move |q| {
            let (json, identity, settled) = q.address_balances(point)?;
            Ok(Answer::identified(json, identity).settled(settled))
        })
        .await
    }

    /// A page of an address's confirmed transactions.
    async fn respond_addr_chain_txs(
        &self,
        method: Method,
        headers: &HeaderMap,
        addr: Address,
        after_txid: Option<Txid>,
        max_txs: Option<usize>,
    ) -> Response {
        let is_head = method == Method::HEAD;
        let limit = page_size(max_txs, CHAIN_PAGE);
        self.respond_addr_history(
            headers,
            self.chain(),
            move |q| q.resolve_addr_chain_txs(&addr, after_txid, limit),
            move |q, page| {
                txs_page(is_head, || {
                    let next = page.next();
                    let ready = q.prepare_addr_chain_txs(page)?;
                    read_ahead(q, next);
                    Ok(ready)
                })
            },
        )
        .await
    }

    /// A summary of an address's confirmed transactions, among the long reads: a page of 5,000 can
    /// take tenths of a second.
    async fn respond_addr_summary(
        &self,
        headers: &HeaderMap,
        addr: Address,
        last_seen: Option<Txid>,
        query: AddressSummaryQuery,
    ) -> Response {
        let max_txs = query.max_txs.and_then(|max_txs| max_txs.parse().ok());
        let limit = page_size(max_txs, SUMMARY_PAGE);
        self.respond_addr_history(
            headers,
            self.long_read(|lines| &lines.address_summary),
            move |q| q.resolve_addr_summary(&addr, last_seen, limit),
            |q, page| Ok(Content::json(&q.addr_txs_summary(page)?)?.into()),
        )
        .await
    }

    /// What `build` makes of the page of confirmed transactions `resolve` selects: named by the
    /// newest block holding one of them (`a-{block hash prefix:x}`; `a-empty` while it has none).
    async fn respond_addr_history(
        &self,
        headers: &HeaderMap,
        gate: Gate<'_>,
        resolve: impl FnOnce(&BitviewQuery) -> QueryResult<ResolvedAddrChainTxs>
        + Clone
        + Send
        + 'static,
        build: impl FnOnce(&BitviewQuery, ResolvedAddrChainTxs) -> QueryResult<Built>
        + Clone
        + Send
        + 'static,
    ) -> Response {
        self.respond(headers, gate, move |q| {
            let page = resolve(q)?;
            let settled = page.is_settled();
            let tag = page.activity_anchor().map_or_else(
                || "a-empty".to_owned(),
                |hash| format!("a-{:x}", *BlockHashPrefix::from(&hash)),
            );
            Ok(Answer::new(tag, move |q| build(q, page)).settled(settled))
        })
        .await
    }
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/address/balances", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_address_balances(&headers, None).await
        },
        |op| op.id("get_address_balances_latest").tag(tags::ADDRESSES).summary("Latest addresses by balance")
            .description("How many addresses hold 1 BTC or more, or 0.1, 10, 100 or any power of ten, how much bitcoin that is \
                and what share of the supply, as of the latest block. The layout is that of \
                `GET /api/address/balances/{point}`.")
            .json_response::<AddressBalances>().not_modified().not_found(),
    )).api_route("/api/address/balances/{point}", get_with(
        async |headers: HeaderMap, Path(path): Path<HeightOrDateParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_address_balances(&headers, Some(path.point)).await
        },
        |op| op.id("get_address_balances").tag(tags::ADDRESSES).summary("Addresses by balance at block height or date")
            .description("How many addresses held 1 BTC or more, or any other power of ten, how much bitcoin that was and what \
                share of the supply, after a block (`840000`) or the last block of a UTC day (`YYYY-MM-DD`). Returns \
                `{ height, hash, date, count, supply, bands }`: `count` funded addresses hold `supply`, and `bands` has a \
                row per band of balances, `{ min, max, within, at_least }`, from the lowest. `within` is the addresses \
                holding `min` up to, not including, `max`; `at_least` those holding `min` or more, so the row whose `min` \
                is 1 answers for 1 BTC or more. Each is `{ count, count_share, supply, supply_share }`, the shares in \
                percent of all funded addresses and of what they hold. That is a little less than the circulating \
                supply (99.99% of it at block 981,000): coins in outputs without an address, and pay-to-anchor ones, are \
                left out. Pay-to-key outputs are counted, each public key as an address. The first row, `min` 0, is the \
                addresses holding only zero-value outputs. Amounts are BTC. An address isn't a person: an exchange keeps \
                many people's coins at one address, and one person can use many. Each band's history is in the series \
                `balance_1_to_10_btc_address_count`, `balance_1_to_10_btc_supply` and so on.")
            .json_response::<AddressBalances>().not_modified().not_found(),
    )).api_route("/api/address/breakdown", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built(&headers, state.chain(), |q| q.address_breakdown()).await
        },
        |op| op.id("get_address_breakdown").tag(tags::ADDRESSES).summary("Funded addresses by type, exposure, last signed year and balance")
            .description(&format!("How many addresses hold bitcoin and how much they hold, split by address type, by whether their public \
                key is exposed, by the year they last signed and by balance. It covers every address of the types below \
                holding unspent outputs after the latest published block (pay-to-anchor ones are left out); each cell \
                has its address count, the BTC and the unspent outputs these addresses hold. Summed, the cells give the \
                funded address count, the bitcoin and the outputs addresses hold, overall or along any of these. Returns \
                `{{ height, hash, date, count, supply, outputs, edges, groups }}`. `edges` are the balance bins' edges: bin `i` holds balances from `edges[i]` up to, not \
                including, `edges[i + 1]`; bin 0 is a zero balance (only zero-value outputs held), the others cover 1 \
                satoshi to the 21M BTC cap, 16 a decade: edges at 10^(k/16) satoshis rounded, each listed once, so every \
                power of ten is one and the lowest bins are a satoshi or two wide. `groups` has one entry per type, \
                exposure and year holding any address, `{{ type, exposed, last_signed_year, count, supply, outputs, bins }}`, its \
                `bins` columns `{{ bin, count, supply, outputs }}` from the lowest balances. Types are p2pk (33- and 65-byte keys \
                together), p2pkh, p2sh, p2wpkh, p2wsh and p2tr. An address is exposed once the chain shows its public \
                key: a pay-to-key or Taproot address from its funding, any other once it spent. {PER_ADDRESS} The \
                last-signed year is the UTC calendar year of the address's last spend, or of its first funding if it never spent: funding it more keeps the year, and an address emptied and \
                funded again counts from that funding. Amounts are BTC."))
            .json_response::<AddressBreakdown>().not_modified(),
    )).api_route("/api/address/exposed-balances", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built(&headers, state.chain(), |q| q.exposed_balances()).await
        },
        |op| op.id("get_exposed_balances").tag(tags::ADDRESSES).summary("Exposed addresses by balance")
            .description(&format!("How many addresses with a public key visible on the chain hold bitcoin, and how much, by balance. These \
                are the pay-to-key and Taproot addresses, and any address once it spent, that hold more than zero after \
                the latest published block. Returns `{{ height, hash, date, count, supply, bins }}` where `bins` is \
                columns, `{{ min, max, count, supply }}`, one entry per balance bin holding any, from the lowest balances: \
                each bin holds balances from `min` up to, not including, `max`, 1/64 of a decade (3.7%) wide, its edges \
                10^(i/64) satoshis rounded, from 1 satoshi to the 21M BTC cap. Amounts are BTC. {PER_ADDRESS}"))
            .json_response::<ExposedBalances>().not_modified(),
    )).api_route("/api/address/hash-prefix/{address_type}/{prefix}", get_with(
        async |headers: HeaderMap, Path(path): Path<AddressHashPrefixParam>, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.chain(), move |q| {
                let matches = q.addr_hash_prefix_matches(path.address_type, &path.prefix)?;
                Ok(Answer::built(Content::json(&matches)?))
            }).await
        },
        |op| op.id("get_address_hash_prefix_matches").tag(tags::ADDRESSES).summary("Address hash-prefix matches")
            .description("The addresses whose hash starts with the given characters, so a wallet can look up its own without revealing them. The hash is RapidHash v3 over the raw address payload bytes, the prefix its first 1 to 16 hex characters, among addresses of one type: no raw address or xpub is sent. At most 100 are listed, and `truncated` says whether more match. Each match's balance is at `GET /api/address/{address}`.")
            .json_response::<AddressHashPrefixMatches>().not_modified(),
    )).api_route("/api/address/{address}", get_with(
        async |headers: HeaderMap, Path(path): Path<AddressParam>, _: Empty, RequestState(state): RequestState| {
            let answer = move |q: &BitviewQuery, mode| {
                Ok(Answer::built(Content::json(&q.addr(path.addr.clone(), mode)?)?))
            };
            // Everything in memory: answered here, without a blocking thread's wakeup. The rest,
            // errors included, is that thread's.
            if let Ok(answer) = state.query.sync(|q| answer(q, ReadMode::Resident)) {
                return state.respond_now(&headers, answer);
            }
            state.respond(&headers, state.chain(), move |q| answer(q, ReadMode::Blocking)).await
        },
        |op| op.id("get_address").tag(tags::ADDRESSES).summary("Address information")
            .description("An address's balance and transaction counts, confirmed and pending. Supports P2PKH, P2SH, P2WPKH, P2WSH, P2TR and P2A addresses, and P2PK public keys in hex (33 or 65 bytes). An output paid straight to a public key, as most block rewards of 2009 were, is listed under that key and not under the address made from it: the first block's 50 BTC are under its miner's key, not under `1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa`. Whether the address's public key is on show: `GET /api/address/{address}/exposed`.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-address)*")
            .json_response::<AddressStats>().not_modified(),
    )).api_route("/api/address/{address}/exposed", get_with(
        async |headers: HeaderMap, Path(path): Path<AddressParam>, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.chain(), move |q| {
                Ok(Answer::built(Content::json(&q.addr_exposed(path.addr)?)?))
            }).await
        },
        |op| op.id("get_address_exposed").tag(tags::ADDRESSES).summary("Address exposure")
            .description("Whether an address's public key has been shown, on the chain or in the mempool, and why. The \
                answer is `{\"exposed\": true, \"by\": \"type\", \"unchecked\": []}`, or `{\"exposed\": false, \"by\": \
                null, \"unchecked\": [\"addresses\", ...]}`. `by` is the first reason that applies, in this order: \
                `type`, the address holds the key (`p2pk33`, `p2pk65` and `p2tr`); `spent`, a confirmed transaction \
                spent from it (`p2pkh`, `p2sh`, `p2wpkh` and `p2wsh` show their key, or script, when they spend); \
                `pending`, a transaction in the mempool spends from it; `sibling`, another address of the same key or \
                script shows it. Siblings are every address that can be worked out from this one. For `p2pkh` and \
                `p2wpkh`, which share their 20 bytes: each other, the `p2sh` address around the `p2wpkh` one (a \
                \"nested SegWit\" address, starting with 3), the `p2sh` and `p2wsh` addresses of the `p2pkh` script, and \
                a confirmed `p2pk33` or `p2pk65` output of the key, compressed or uncompressed. For `p2wsh`: the two \
                `p2sh` addresses of its script. A `p2sh` address gives no other. A sibling's spend counts confirmed or \
                pending.\n\n\
                `exposed: false` is never a promise that the key is secret: it says Bitview found it in none of the \
                places it looks. `unchecked` names the places it doesn't look, where the key may be on show all the \
                same: `addresses`, spends from an address of the key that can't be worked out from this one (its other \
                encoding's or, for `p2sh` and `p2wsh`, any other address of the key); `outputs`, bare multisig outputs \
                listing the key and, for `p2sh` and `p2wsh`, pay-to-key ones; `scripts`, a multisig, Lightning or \
                other script holding the key, shown by another address's spend; `taproot`, a Taproot address or spend \
                using the key; `mempool`, transactions replaced or dropped before they confirmed, and keys in the \
                outputs and scripts of waiting ones; `offchain`, an extended public key given to an app, a signed \
                message, another chain, Lightning announcements. The list is empty when `exposed` is `true`, and for a \
                `p2a` address, which has no key. An address that isn't valid answers as it does for \
                `GET /api/address/{address}`.")
            .json_response::<AddressExposed>().not_modified(),
    )).api_route("/api/address/{address}/history", get_with(
        async |headers: HeaderMap, Path(path): Path<AddressParam>, Query(query): Query<AddressHistoryQuery>,
               RequestState(state): RequestState| {
            let AddressHistoryQuery { start, end, order, after_txid, limit, format } = query;
            state.respond(&headers, state.chain(), move |q| {
                let range = AddrHistoryRange { start, end, order, after_txid, limit };
                let history = q.addr_history(path.addr, range, format)?;
                let kind = match format {
                    Format::JSON => JSON,
                    Format::CSV => "text/csv",
                };
                // (In the tag too: a CSV's bytes don't change with it.)
                let left_out = history.waiting_left_out;
                let tag = format!("h-{left_out}-{:x}", tag_hash(&history.bytes));
                let mut content = Content::new(kind, history.bytes);
                if left_out > 0 {
                    content = content.with(WAITING_LEFT_OUT, HeaderValue::from(left_out));
                }
                Ok(Answer::ready(tag, content).settled(history.settled).at_height(history.height))
            }).await
        },
        |op| op.id("get_address_history").tag(tags::ADDRESSES).summary("Address history")
            .description("Every payment to and from an address, newest first, a row each: when, by which transaction, how much \
                its balance changed, the balance after it, and what that change was worth in dollars by Bitview's own \
                estimate of the price. For a year: `?start=2025-01-01&end=2026-01-01`; for a spreadsheet: `format=csv`, the \
                columns and rows alone. `opening_sat` plus every `change_sat` is `closing_sat`. An answer holds at most 100 \
                rows in blocks; more are read page by page with `limit=100`, then `after_txid`, the last row's `txid`, while `more` is \
                `true`. When was an address first paid? The first row of `order=oldest&limit=1`: the oldest come first, and \
                `after_txid` goes on to the newer ones. Newest first, the balance after a row is the balance after the row \
                above it, less the change of that row above: \
                further than about 200 payments from both ends of a long history, `balance_sat`, `opening_sat` and \
                `closing_sat` are `null`, which is not zero, and whoever reads from the newest page goes on from the last \
                balance they had by that sum; oldest first, by adding each row's own change. Payments not in a block yet \
                come first, all on the first page, without a time, \
                a height or dollars, and `unfinished` says how many; oldest first they come last, on the page whose `more` is \
                `false`, and only that one counts those left out; while what one of them spends is still being looked up, \
                its change and the balances from it on are `null`. Asking with an `end` leaves them out, and more than 100 \
                of them are left out too: `waiting_left_out` says how many, and beside a CSV the header \
                `Bitview-Waiting-Left-Out`. Dates pick blocks as they do in a \
                series, so a block's own time can lie a little outside them. An address never used answers no rows and a \
                balance of 0. Blockchain data only: which payments belong to one person, or what tax is due, it can't say.")
            .json_response::<AddressHistory>().csv_response().not_modified().unknown_cursor(),
    )).api_route("/api/address/{address}/txs", get_with(
        async |method: Method, headers: HeaderMap, Path(path): Path<AddressParam>, Query(query): Query<AddressTxsQuery>,
               RequestState(state): RequestState| {
            serve_txs(state, method, &headers, path.addr, query).await
        },
        |op| op.id("get_address_txs").tag(tags::ADDRESSES).summary("Address transactions")
            .description(&format!("An address's transactions, newest first: those waiting in the mempool, then the confirmed ones. Up to `max_txs` are answered (50 by default and at most). To continue, pass the last returned txid as `after_txid`, or request `GET /api/address/{{address}}/txs/chain/{{after_txid}}` for confirmed history. It gives no dollars: `GET /api/address/{{address}}/history` says what each payment was worth, and `GET /api/series/price_close/day1?start=2025-03-15&limit=1` a day's closing price. {LIGHTER_LISTS}\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions)*"))
            .json_response::<Vec<Transaction>>().not_modified().unknown_cursor(),
    )).api_route("/api/address/{address}/txs/chain", get_with(
        async |method: Method, headers: HeaderMap, Path(path): Path<AddressParam>, Query(query): Query<AddressChainTxsQuery>,
               RequestState(state): RequestState| {
            state.respond_addr_chain_txs(method, &headers, path.addr, None, query.max_txs).await
        },
        |op| op.id("get_address_confirmed_txs").tag(tags::ADDRESSES).summary("Address confirmed transactions")
            .description(&format!("An address's newest confirmed transactions, up to `max_txs` (25 by default and at most). For the next page, request `GET /api/address/{{address}}/txs/chain/{{after_txid}}` with the last returned txid. {LIGHTER_LISTS}\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-chain)*"))
            .json_response::<Vec<Transaction>>().not_modified(),
    )).api_route("/api/address/{address}/txs/chain/{after_txid}", get_with(
        async |method: Method, headers: HeaderMap, Path(path): Path<AddressAfterTxidParam>, Query(query): Query<AddressChainTxsQuery>,
               RequestState(state): RequestState| {
            state.respond_addr_chain_txs(method, &headers, path.addr, Some(path.after_txid), query.max_txs).await
        },
        |op| op.id("get_address_confirmed_txs_after").tag(tags::ADDRESSES).summary("Address confirmed transactions (paginated)")
            .description(&format!("An address's confirmed transactions older than `after_txid`, newest first: the next page of `GET /api/address/{{address}}/txs/chain`. Up to `max_txs` are answered (25 by default and at most); a txid outside the address's history answers `[]`. Esplora and mempool.space page the same way. {LIGHTER_LISTS}\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-chain)*"))
            .json_response::<Vec<Transaction>>().not_modified(),
    )).api_route("/api/address/{address}/txs/summary", get_with(
        async |headers: HeaderMap, Path(path): Path<AddressParam>, Query(query): Query<AddressSummaryQuery>,
               RequestState(state): RequestState| {
            state.respond_addr_summary(&headers, path.addr, None, query).await
        },
        |op| op.id("get_address_txs_summary").tag(tags::ADDRESSES).summary("Address transaction summary")
            .description("What each of an address's confirmed transactions did to its balance, newest first: the transaction's ID, its block's height and time, its place in the block, and `value`, the satoshis the address received less those it spent. Up to `max_txs` are answered (5,000 by default and at most). For the next page, request `GET /api/address/{address}/txs/summary/{last_seen_txid}` with the last returned txid. It gives no dollars: `GET /api/address/{address}/history` says what each payment was worth, and `GET /api/series/price_close/day1?start=2025-03-15&limit=1` a day's closing price.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-summary)*")
            .json_response::<Vec<AddressTxSummary>>().not_modified(),
    )).api_route("/api/address/{address}/txs/summary/{last_seen_txid}", get_with(
        async |headers: HeaderMap, Path(path): Path<AddressSummaryAfterParam>, Query(query): Query<AddressSummaryQuery>,
               RequestState(state): RequestState| {
            let last_seen = path.last_seen_txid.parse().ok();
            state.respond_addr_summary(&headers, path.addr, last_seen, query).await
        },
        |op| op.id("get_address_txs_summary_after").tag(tags::ADDRESSES).summary("Address transaction summary (paginated)")
            .description("What each of an address's confirmed transactions older than `last_seen_txid` did to its balance: the next page of `GET /api/address/{address}/txs/summary`. Up to `max_txs` are answered (5,000 by default and at most). A txid outside the address's history, or one waiting in the mempool, answers `[]`; one the server doesn't know answers 422.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-summary)*")
            .json_response::<Vec<AddressTxSummary>>().not_modified().unknown_cursor(),
    )).api_route("/api/address/{address}/txs/brief", get_with(
        async |headers: HeaderMap, Path(path): Path<AddressParam>, _: Empty, RequestState(state): RequestState| {
            serve_txs_brief(state, &headers, path.addr).await
        },
        |op| op.id("get_address_txs_brief").tag(tags::ADDRESSES).summary("Address transactions in brief")
            .description("An address's latest 50 transactions, usually in a few KB: those `GET /api/address/{address}/txs` answers whole, the ones waiting in the mempool first, then the confirmed ones, newest first. Each has its ID, its block's height and time, and `value`: the satoshis the address received less those it spent. A waiting one has no height or time, and no `value` while what it spends is still being looked up. `paid_itself` is `true` where the address only paid itself: all the transaction spends and pays is its own, so the fee is `-value`. For the whole confirmed history: `GET /api/address/{address}/txs/summary`.\n\n`look_alikes` helps against address poisoning: a small payment sent so that an address made to resemble a familiar one is copied by mistake. It lists the addresses in the transaction that look like the one asked for, or like an address in another of these transactions, and is mostly `[]`. Of two such others each is listed as like the other: which one is genuine can't be told from here, and a likeness can be chance. Two addresses look alike when their last 4 characters agree and so do the first ones, past what every address of their type begins with (`1`, `3`, `bc1q`, `bc1p`): 2 of them against the address asked for, 3 between two others. Upper and lower case count as the same. One further back in the history isn't looked for, nor are two others compared that first appear in the same transaction: whoever made it chose both.")
            .json_response::<Vec<AddressTxBrief>>().not_modified(),
    )).api_route("/api/address/{address}/txs/mempool", get_with(
        async |method: Method, headers: HeaderMap, Path(path): Path<AddressParam>, Query(query): Query<AddressMempoolTxsQuery>,
               RequestState(state): RequestState| {
            let is_head = method == Method::HEAD;
            state
                .respond(&headers, state.chain(), move |q| {
                    let resolved = q.resolve_addr_mempool_txs(
                        &path.addr,
                        page_size(query.max_txs, TXS_PAGE),
                    )?;
                    let identity = resolved.identity();
                    Ok(Answer::new(Etag::representation(identity), move |_| {
                        txs_page(is_head, || Ok(resolved.into_prepared()))
                    }))
                })
                .await
        },
        |op| op.id("get_address_mempool_txs").tag(tags::ADDRESSES).summary("Address mempool transactions")
            .description("An address's transactions still waiting in the mempool, newest first, up to `max_txs` (50 by default and at most).\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-mempool)*")
            .json_response::<Vec<Transaction>>().not_modified(),
    )).api_route("/api/address/{address}/utxo", get_with(
        async |headers: HeaderMap, Path(path): Path<AddressParam>, _: Empty, RequestState(state): RequestState| {
            serve_utxos(state, &headers, path.addr).await
        },
        |op| op.id("get_address_utxos").tag(tags::ADDRESSES).summary("Address UTXOs")
            .description("The outputs an address can still spend (UTXOs, unspent transaction outputs), unconfirmed ones included. Outputs that mempool transactions spend are left out. An address with more of them than `address_unspent_outputs` of `x-limits` (in `/openapi.json`; 500 by default) answers 400.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-utxo)*")
            .json_response::<Vec<Utxo>>().not_modified(),
    )).api_route("/api/v1/validate-address/{address}", get_with(
        async |headers: HeaderMap, Path(path): Path<ValidateAddressParam>, _: Empty,
               RequestState(state): RequestState| -> crate::error::Result<Response> {
            let validation = AddressValidation::from_addr(path.checked()?);
            // The URL fixes the address and the build prefix covers changes to validation.
            let answer = Answer::ready("d".to_owned(), Content::json(&validation)?).settled(true);
            Ok(state.respond_now(&headers, answer))
        },
        |op| op.id("validate_address").tag(tags::ADDRESSES).summary("Validate address")
            .description("Whether a string is a valid Bitcoin address and, if so, its type and scriptPubKey. An invalid address answers `isvalid: false` with an error message; a string that isn't 2 to 130 letters and digits answers 400.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-validate)*")
            .json_response::<AddressValidation>().not_modified(),
    ))
}

async fn serve_txs(
    state: AppState,
    method: Method,
    headers: &HeaderMap,
    addr: Address,
    query: AddressTxsQuery,
) -> Response {
    let is_head = method == Method::HEAD;
    state
        .respond(headers, state.chain(), move |q| {
            let resolved = q.resolve_addr_txs(
                &addr,
                query.after_txid,
                page_size(query.max_txs, TXS_PAGE),
            )?;
            let (identity, settled) = (resolved.identity(), resolved.is_settled());
            Ok(Answer::new(Etag::representation(identity), move |q| {
                txs_page(is_head, || {
                    let next = resolved.next();
                    let ready = q.prepare_addr_txs(resolved)?;
                    read_ahead(q, next);
                    Ok(ready)
                })
            })
            .settled(settled))
        })
        .await
}

/// Named as the page of whole transactions it reads is.
async fn serve_txs_brief(state: AppState, headers: &HeaderMap, addr: Address) -> Response {
    state
        .respond(headers, state.chain(), move |q| {
            let resolved = q.resolve_addr_txs(&addr, None, TXS_PAGE)?;
            let tag = Etag::representation(resolved.identity());
            Ok(Answer::json(tag, move |q| q.addr_txs_brief(&addr, resolved)))
        })
        .await
}

/// Validate policy and select the representation in one admitted worker.
async fn serve_utxos(state: AppState, headers: &HeaderMap, addr: Address) -> Response {
    let max_utxos = state.max_utxos;
    state
        .respond(headers, state.chain(), move |q| {
            let resolved = q.resolve_addr_utxos(&addr, max_utxos)?;
            let tag = format!("addr-utxos-{}", resolved.representation());
            Ok(Answer::json(tag, move |q| q.addr_utxos_resolved(resolved)))
        })
        .await
}
