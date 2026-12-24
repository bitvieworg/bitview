//! `/api/series/{series}/{index}/ranking`: a series' highest or lowest rows.

use aide::axum::{ApiRouter, routing::get_with};
use axum::{
    extract::{Path, Query},
    http::{HeaderMap, Uri},
    response::Response,
};
use bitview_api::{Format, SeriesNameWithIndex, SeriesRanking, SeriesRankingQuery, SeriesSelection};
use serde_json::to_vec;

use super::serve;
use crate::{
    AppState,
    api::tags,
    error::Result,
    extended::TransformResponseExtended,
    request_state::RequestState,
};

async fn serve_ranking(
    state: AppState,
    headers: &HeaderMap,
    uri: &Uri,
    SeriesNameWithIndex { series, index }: SeriesNameWithIndex,
    asked: SeriesRankingQuery,
) -> Result<Response> {
    let rows = SeriesSelection {
        series: series.clone().into(),
        index,
        start: asked.start,
        end: asked.end,
        limit: None,
        format: Format::JSON,
    };
    // (No weight: the values are read, not sent. The ranking has its own bound.)
    serve(&state, headers, uri, state.series_ranking(), rows, usize::MAX.into(), move |q, resolved| {
        Ok(to_vec(&q.ranking(&resolved, &series, &asked)?)?.into())
    })
    .await
}

pub fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/series/{series}/{index}/ranking", get_with(
        async |headers: HeaderMap, uri: Uri, Path(path): Path<SeriesNameWithIndex>, Query(asked): Query<SeriesRankingQuery>, RequestState(state): RequestState| {
            serve_ranking(state, &headers, &uri, path, asked).await
        },
        |op| op.id("get_series_ranking").tag(tags::SERIES).summary("Get a series' highest or lowest rows")
            .description("The most ever, and the least: a series' highest rows, or with `order=lowest` its lowest, each with its \
                rank and when it was. The largest fee ever paid is the first of `tx_fee_max` by `height`, with its \
                transaction; the longest wait for a block, of `block_interval` by `height` with `start=2011-01-01`, as \
                block times before 2011 are too rough to rank waits by; the day with the most transactions, of `tx_count` \
                by `day1`. With `at`, also where one row stands among all: `start=2011-01-01&end=977699&at=977698` says \
                that the wait for block 977,698 was the 68th longest from 2011 up to that block. Of equal values the \
                earlier comes first, and they share a rank. By day or longer, a row is what `unit` says. A block with only \
                its coinbase has 0 as its highest and its lowest fee, though nobody paid one. Three kinds of row are left out: rows \
                without a value; without a `start`, the zeros at the beginning, before what is counted existed; and a \
                last period that isn't over, when its value depends on all its blocks. A running total, a series whose `accumulation` is \
                `cumulative`, has no ranking: most only grow, so their highest rows are their latest. Up to 1.5 million \
                rows a call.")
            .json_response::<SeriesRanking>().not_modified().not_found(),
    ))
}
