use aide::axum::{ApiRouter, routing::get_with};
use axum::{
    body::Bytes,
    extract::{Path, Query},
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use bitview_primitives::{BlockHashPrefix, Index};
use bitview_query::{CoinRule, Formula, Result as QueryResult, UtxoSetPoint};
use bitview_api::{Coins, CoinsSelection, HeightOrDate, UtxoSet, UtxoSetDiff, UtxoSetFlows};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::to_vec;

use super::AppState;
use crate::{
    Error,
    answer::{Answer, Content, JSON},
    api::tags,
    error::Result,
    extended::TransformResponseExtended,
    gates::Gate,
    params::{Empty, HeightOrDateParam},
    request_state::RequestState,
};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct UtxoSetQuery {
    /// Sums `origins` by the period each coin was created in, numbered as the series at this index
    /// are: a time period (`day1`, `week1`, `month1`, `year1`, ...), `halving_epoch` or
    /// `difficulty_epoch`. Without it, one entry per block.
    #[serde(default)]
    index: Option<Index>,
}

impl AppState {
    async fn respond_utxo_set(
        &self,
        headers: &HeaderMap,
        point: Option<HeightOrDate>,
        UtxoSetQuery { index }: UtxoSetQuery,
    ) -> Response {
        if let Some(index) = index.filter(|index| !index.is_period()) {
            return Error::bad_request(format!(
                "`index` sums the set by period, and `{index}` isn't one: use a time period such as `day1`, \
                 `halving_epoch` or `difficulty_epoch`, or leave `index` out for one entry per block"
            ))
            .into_response();
        }
        let name = index.map_or_else(|| "a".to_owned(), |index| format!("a-{index}"));
        self.respond_utxo_set_point(headers, self.utxo_set(), point, name, move |q, point| point.set_json(q, index)).await
    }

    /// What `build` reads at a point, named by `name` and the point's block
    /// (`{name}-{block hash prefix:x}`) before any of it is built.
    async fn respond_utxo_set_point(
        &self,
        headers: &HeaderMap,
        gate: Gate<'_>,
        point: Option<HeightOrDate>,
        name: String,
        build: impl FnOnce(&bitview_query::Query, &UtxoSetPoint) -> QueryResult<Bytes> + Clone + Send + 'static,
    ) -> Response {
        self.respond(headers, gate, move |q| {
            let point = q.utxo_set_point(point)?;
            let tag = format!("{name}-{:x}", *BlockHashPrefix::from(point.hash()));
            let (last, settled) = (point.last(), point.is_settled());
            let answer = Answer::new(tag, move |q| Ok(Content::new(JSON, build(q, &point)?)));
            Ok(answer.settled(settled).at_height(Some(last)))
        })
        .await
    }
}

/// A wrong rule is refused before it waits.
async fn serve_coins(state: AppState, headers: &HeaderMap, params: CoinsSelection) -> Result<Response> {
    let rule = state.query.sync(|q| CoinRule::parse(q, params.rule))?;
    let build = move |q: &bitview_query::Query, point: &UtxoSetPoint| point.coins_json(q, rule);
    Ok(state.respond_utxo_set_point(headers, state.utxo_set(), params.at, "a".to_owned(), build).await)
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/utxo-set", get_with(
        async |headers: HeaderMap, Query(query): Query<UtxoSetQuery>, RequestState(state): RequestState| {
            state.respond_utxo_set(&headers, None, query).await
        },
        |op| op.id("get_utxo_set_latest").tag(tags::UTXO_SET).summary("Latest UTXO set")
            .description("What is still unspent of each block's outputs (the UTXO set), how many and how much bitcoin, as of the \
                latest block. The layout is that of `GET /api/utxo-set/{point}`. `?index=day1` gives it by the UTC day \
                the coins last moved, each day named in `origins.date`, about 200 KB instead of 12.6 MB.")
            .json_response::<UtxoSet>().not_modified().not_found(),
    )).api_route("/api/utxo-set/{point}", get_with(
        async |headers: HeaderMap, Path(path): Path<HeightOrDateParam>, Query(query): Query<UtxoSetQuery>, RequestState(state): RequestState| {
            state.respond_utxo_set(&headers, Some(path.point), query).await
        },
        |op| op.id("get_utxo_set").tag(tags::UTXO_SET).summary("UTXO set at block height or date")
            .description("What was still unspent of each block's outputs (the UTXO set), how many and how much bitcoin, after a \
                given block or day. The point is a block (`840000`) or a UTC day (`YYYY-MM-DD`), read after its last \
                published block. Returns `{ height, hash, date, count, supply, origins }`; entry `i` of `origins.count` \
                and `origins.supply` (BTC) is what remains unspent of block `i`'s outputs: about 12.6 MB. With `index`, \
                entry `i` is what remains of the outputs created in period `i` instead, 0 for a period without any, and \
                entry `i` of `origins.date` is that period's first day (UTC): at `day1` (about 200 KB), 1 January 2009 \
                first, two days before the first block, and last the point's own day so far. Epochs are numbered from 0 \
                and have no `date`, nor do periods shorter than a day, counted from 1 January 2009, 00:00 UTC. Two dates \
                at the same `index` show what a rise or fall is made of: between 22 December 2024 and 23 December 2026 the set \
                fell from 188.0 to 161.0 million outputs. At `year1`, those made in 2023 and 2024 fell by 63.2 million, those of \
                earlier years by 8.1 million, and 44.3 million made in 2025 and 2026 are still there.")
            .json_response::<UtxoSet>().not_modified().not_found(),
    )).api_route("/api/utxo-set/{point}/diff", get_with(
        async |headers: HeaderMap, Path(path): Path<HeightOrDateParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_utxo_set_point(&headers, state.utxo_set(), Some(path.point), "a".to_owned(), |_, point| point.diff_json()).await
        },
        |op| op.id("get_utxo_set_diff").tag(tags::UTXO_SET).summary("UTXO set changes of a block or date")
            .description("The outputs a block or a UTC day created and spent: what it changed in the UTXO set, the outputs still \
                unspent. The point is a block (`840000`) or a day's published blocks (`YYYY-MM-DD`). Returns `{ first, \
                last, hash, date, created, spent }`: `created` has one row per block, `spent` one row per creation \
                height, each as columnar `height`, `count` and `supply` (BTC). The set after block `first - 1` plus \
                `created` minus `spent` is the set after block `last`.")
            .json_response::<UtxoSetDiff>().not_modified().not_found(),
    )).api_route("/api/utxo-set/{point}/flows", get_with(
        async |headers: HeaderMap, Path(path): Path<HeightOrDateParam>, _: Empty, RequestState(state): RequestState| {
            // A long read: a day has up to a million transactions.
            state.respond_utxo_set_point(&headers, state.long_read(|lines| &lines.utxo_flows), Some(path.point), "a".to_owned(), |q, point| {
                Ok(to_vec(&point.flows(q)?)?.into())
            }).await
        },
        |op| op.id("get_utxo_set_flows").tag(tags::UTXO_SET).summary("Where the coins of a block or date went, by type")
            .description("Which types of output (such as Taproot) the spent coins came from and which they went to, the same type \
                included, for a block (`840000`) or a UTC day (`YYYY-MM-DD`), in BTC. Do coins leave Taproot, and for what? What went back to an address it \
                was spent from is apart, in `returned`, and is often most of the money. Change sent to a new address can't be told \
                from a payment, so it counts in `to`. Fees have a line of their own, and `coinbase` is what miners were paid.\n\n\
                A payment of several types of input doesn't say which of them paid which output: what each gives is shared \
                among all it pays, in proportion. A type's `spent` is its `*_transfer_volume`. Its `*_output_value` is its \
                own `returned`, plus every type's `to` for it, plus `coinbase` for it (`op_return_value` for `op_return`). A closed \
                day always gives the same answer; the last day is its blocks so far.")
            .json_response::<UtxoSetFlows>().not_modified().not_found(),
    )).api_route("/api/coins", get_with(
        async |headers: HeaderMap, Query(params): Query<CoinsSelection>, RequestState(state): RequestState| -> Response {
            serve_coins(state, &headers, params).await.into_response()
        },
        |op| op.id("get_coins").tag(tags::UTXO_SET).summary("Coins that match a rule")
            .description(&format!("How much bitcoin matches a rule of your own, by when it last moved and the price then, at any block or \
                day. A rule compares, for each coin still unspent, {}. `age >= 210 and paid > 2 * price` is the coins \
                that haven't moved for 210 days and are worth less than half of what was paid. In profit is `paid < \
                price`, in loss `paid > price`, every coin `age >= 0`. `paid` is 0 for coins that last moved before \
                the first price, 16 August 2010. It is a formula as `GET /api/series/compute` \
                takes: numbers, `+ - * / ^`, comparisons `< > <= >= == !=`, `and`, `or`, parentheses, `abs`, `log`, \
                `log10`, `sqrt`, `exp`, `min(a, b)`, `max(a, b)` and `mod(a, b)`. Returns the rule and the block with the matching \
                BTC, its share of all bitcoin, the average price paid, its cost, worth and profit in dollars, the number \
                of outputs, and `undecided_btc`: the BTC the rule has no answer for, such as where it divides by a \
                price of 0, in none of the sums. For a share of a group, ask twice and divide. To see how much of an \
                old group has moved since, ask for the same blocks at two dates: `block <= 209581` is the bitcoin \
                that had lain still for five years on 25 November 2017, 2,807,015 BTC `at=2017-11-25` and 2,373,382 \
                `at=2026-12-23`, so 433,634 (15.4%) moved in between. Moving proves a coin wasn't lost; lying still \
                proves nothing. A rule takes {}.", CoinRule::fields(), Formula::rule_bounds()))
            .json_response::<Coins>().not_modified().not_found(),
    ))
}
