use aide::axum::{ApiRouter, routing::get_with};
use axum::{extract::Query, http::HeaderMap};
use bitview_api::{Currency, DifficultyAdjustment, HistoricalPrice, PricePoint};
use bitview_primitives::Timestamp;
use schemars::JsonSchema;
use serde::Deserialize;

use super::historical_price;
use crate::{
    AppState,
    answer::{Answer, Content},
    api::tags,
    extended::TransformResponseExtended,
    params::Empty,
    request_state::RequestState,
};

/// Historical price query parameters, as mempool.space's
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct HistoricalPriceParam {
    /// UNIX timestamp: the latest close at or before it
    #[serde(default, deserialize_with = "bitview_api::de_plain")]
    timestamp: Option<Timestamp>,
    /// Quote currency: USD, the only one served
    #[allow(dead_code, reason = "deserializing it is the check")]
    currency: Option<Currency>,
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/v1/difficulty-adjustment", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_tip(&headers, state.chain(), |q, at| q.difficulty_adjustment(at)).await
        },
        |op| op.id("get_difficulty_adjustment").tag(tags::GENERAL).summary("Difficulty adjustment")
            .description("Progress toward the next mining difficulty adjustment, with its estimated size and date. Every field is computed from the chain alone, so the answer changes only with a new block: elapsed time is measured to the tip block, and `estimatedRetargetDate` is the tip block's time plus `remainingTime`, where mempool.space counts both from its clock. That date is early by the tip's age and, with a block or two left in the epoch, can be before now; add `remainingTime` to your own clock for a date counted from now.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-difficulty-adjustment)*")
            .json_response::<DifficultyAdjustment>().not_modified(),
    )).api_route("/api/v1/prices", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.chain(), |q| {
                Ok(Answer::built(Content::json(&q.live_price()?)?))
            }).await
        },
        |op| op.id("get_prices").tag(tags::GENERAL).summary("Current BTC price")
            .description("The current price of one bitcoin in US dollars, derived from the chain itself. It rests on the payments of the last 12 blocks, the newest counting most (the mempool's waiting ones take the oldest block's place), so after a sudden jump it can trail the exchanges by a few percent for 20 minutes or more. `time` is when the mempool was last read (without one, the tip block's time), not the age of those payments. No other currency is served; `USD` is null on a chain without prices, as off mainnet.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-price)*")
            .json_response::<PricePoint>().not_modified(),
    )).api_route("/api/v1/historical-price", get_with(
        async |headers: HeaderMap, Query(params): Query<HistoricalPriceParam>, RequestState(state): RequestState| {
            historical_price::serve(state, &headers, params.timestamp).await
        },
        |op| op.id("get_historical_price").tag(tags::GENERAL).summary("Historical price")
            .description("The price of one bitcoin in US dollars every four hours since 16 August 2010, newest first. Each is the last price of a completed four-hour interval, stamped with the interval's end; intervals without a price are left out, the current one too. With a UNIX timestamp, the answer is the one price at or before it, or an empty list before the first. USD only (`currency` accepts `USD`); `exchangeRates` is empty.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-historical-price)*")
            .json_response::<HistoricalPrice>().not_modified(),
    ))
}
