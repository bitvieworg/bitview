use aide::axum::{ApiRouter, routing::get_with};
use axum::{extract::Path, http::HeaderMap};
use bitview_api::{DayTxs, HeightOrDate};
use bitview_primitives::Date;
use bitview_query::Query;
use schemars::JsonSchema;
use serde::Deserialize;

use super::AppState;
use crate::{
    answer::Answer, api::tags, extended::TransformResponseExtended, params::Empty,
    request_state::RequestState,
};

#[derive(Deserialize, JsonSchema)]
struct DayTxsParam {
    /// UTC day, on the running maximum of block times, as the series by day have it
    date: Date,
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/txs/day/{date}", get_with(
        async |headers: HeaderMap, Path(DayTxsParam { date }): Path<DayTxsParam>, _: Empty, RequestState(state): RequestState| {
            // A long read: a day has up to a million transactions.
            state.respond(&headers, state.long_read(|lines| &lines.day_txs), move |q| {
                Ok(Answer::of_point("day-txs", q.resolve_point(Some(HeightOrDate::Date(date)))?, Query::day_txs))
            }).await
        },
        |op| op.id("get_day_txs").tag(tags::TRANSACTIONS).summary("A day's transactions")
            .description("What a UTC day's transactions were for and what they sent at most: totals of four kinds (tokens, inscriptions, \
                other `OP_RETURN` data, plain ones), an even sample of up to 4,000, and the 150 whose `sent_least` is largest, each with \
                the others of them it spends from. `sent` is an upper limit: all that didn't go back to an address the \
                transaction spent from, so change to a new address counts too, as the chain doesn't tell it from a \
                payment. It can be most of the figure. \
                Only where several people spend in one transaction can it be too low: what comes back to any address spent \
                from is left out, also when another of them paid it. `sent_least` is a careful low figure: if at most a \
                hundredth of what addresses received came back and two or more others got something, the largest share is left out \
                too, as it may be the sender's change. It isn't a guarantee, as the chain doesn't say who owns an address. \
                `all_to_one_address` marks those that sent everything to one address: the sender may be moving their own.\n\n\
                Days are on the running maximum of block times, as in the series by day, so a block's own `time` can fall in the \
                day before, or be earlier than the block before it. A closed day always gives the same rows; while a day isn't \
                over, `last` is the latest block and the sample changes with each one. Coinbases are left out. Each kind is \
                counted after the ones before it, so `inscription` and `op_return` can be below `inscription_tx_count` and \
                `op_return_tx_count`, which counts coinbases too, while `plain` equals `plain_tx_count` over the day. \
                Planned for January 2027: the kind `inscription` splits into `inscription_token` (an inscription that is text \
                with the keys `p` and `tick`, as BRC-20's are) and `inscription_other`, and `inscription` goes away. 404 for \
                a day without a block yet.")
            .json_response::<DayTxs>().not_modified().not_found(),
    ))
}
