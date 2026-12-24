use aide::axum::{ApiRouter, routing::get_with};
use axum::{extract::Path, http::HeaderMap, response::Response};
use bitview_api::{OldCoins, OldestCoins};
use bitview_primitives::{BlockHashPrefix, Date};
use bitview_query::{old_coins_ages, old_coins_still};
use schemars::JsonSchema;
use serde::Deserialize;

use super::AppState;
use crate::{
    answer::Answer, api::tags, extended::TransformResponseExtended, params::Empty,
    request_state::RequestState,
};

#[derive(Deserialize, JsonSchema)]
struct OldCoinsParam {
    /// How long the coins had been still, at least: an age the `age_*` series start at, such as `10y`, `1y` or `6m`; `0` for every coin
    #[schemars(example = &"10y")]
    age: String,
}

#[derive(Deserialize, JsonSchema)]
struct OldCoinsDayParam {
    /// How long the coins had been still, at least: an age the `age_*` series start at, such as `10y`, `1y` or `6m`; `0` for every coin
    #[schemars(example = &"10y")]
    age: String,
    /// UTC day, on the running maximum of block times, as the series by day have it
    date: Date,
}

impl AppState {
    /// At the gate of long reads, as an answer reads a day of blocks: a client looping on days waits
    /// behind itself, not ahead of every block and address.
    async fn respond_old_coins(&self, headers: &HeaderMap, age: String, date: Option<Date>) -> Response {
        self.respond(headers, self.history(), move |q| {
            let still = old_coins_still(&age)?;
            let point = q.old_coins_point(date)?;
            let tag = format!("old-coins-{:x}", *BlockHashPrefix::from(point.hash()));
            let (last, settled) = (point.last(), point.is_settled());
            Ok(Answer::json(tag, move |q| q.old_coins(&point, still)).settled(settled).at_height(Some(last)))
        })
        .await
    }
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/old-coins/days", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.history(), |q| {
                let tip = q.pin_tip()?;
                let tag = format!("oldest-coins-{:x}", *BlockHashPrefix::from(&tip.hash()));
                let height = tip.height();
                Ok(Answer::json(tag, move |q| q.oldest_coins(&tip)).at_height(Some(height)))
            }).await
        },
        |op| op.id("get_oldest_coins").tag(tags::TRANSACTIONS).summary("The oldest coin that moved each day")
            .description("For every UTC day since 1 January 2009, the oldest coin that moved: the block it moved in, the block it \
                had last moved in and when, how much it held, and how much of that had never moved since it was mined (all or \
                nothing). A coin is a transaction output, and the oldest is the one created first. Entries line up with the series at `day1`; the \
                last is today's so far, and the `Bitview-Height` header is the last block read. The largest gap between the two blocks is, \
                to within a day, the longest any coin was ever still. How much moved each day by age is in the \
                `age_*_transfer_volume` series.")
            .json_response::<OldestCoins>().not_modified(),
    )).api_route("/api/old-coins/{age}", get_with(
        async |headers: HeaderMap, Path(OldCoinsParam { age }): Path<OldCoinsParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_old_coins(&headers, age, None).await
        },
        |op| op.id("get_old_coins_latest").tag(tags::TRANSACTIONS).summary("Old coins that moved lately")
            .description("The coins that moved in the past 24 hours (the blocks the `_24h` series cover) after staying still \
                for at least an age. The layout is that of `GET /api/old-coins/{age}/{date}`.")
            .json_response::<OldCoins>().not_modified(),
    )).api_route("/api/old-coins/{age}/{date}", get_with(
        async |headers: HeaderMap, Path(OldCoinsDayParam { age, date }): Path<OldCoinsDayParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_old_coins(&headers, age, Some(date)).await
        },
        |op| op.id("get_old_coins").tag(tags::TRANSACTIONS).summary("Old coins that moved on a day")
            .description(&format!("The coins that moved on a UTC day after staying still for at least an age, such as 10 years, by the \
                block each had last moved in. An entry is the coins that had come in with one block and moved that day, in \
                whichever payments; `origins` counts them. `longest` has the 100 oldest, oldest first; when `origins` is more, \
                the rest are left out. `largest_by_month` has the largest of each month they had last moved in, oldest month \
                first. `value` and `coins` are the totals of every entry, listed or not, and equal the sums of the day's \
                `age_*` series from that age up.\n\n\
                Each entry says how much of it had never moved since it was mined (the block's coinbase), and what it was \
                worth in US dollars then and on moving (null before the first price). A coin is a transaction output. One made \
                and spent on the same day counts if it was still for the age asked, at `0` even within one block; bitcoin that \
                moves twice counts each time.\n\n\
                The ages are {}, in years of 365 days. Days and ages are on the running maximum of block times, as in the \
                series, since a block can be dated before the one it follows; `last_moved_time` is the block's own date. For a day \
                not over, `last` is the latest block. The chain shows that coins moved, not who moved them or why, nor that \
                they were sold. 404 for a day without a block yet.",
                old_coins_ages().map(|age| format!("`{age}`")).collect::<Vec<_>>().join(", ")))
            .json_response::<OldCoins>().not_modified().not_found(),
    ))
}
