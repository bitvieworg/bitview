//! `/api/series/last-time`: whether a series' value is unusual.

use std::result::Result as StdResult;

use aide::axum::{ApiRouter, routing::get_with};
use axum::{
    body::Bytes,
    extract::Query,
    http::{HeaderMap, Uri},
    response::Response,
};
use bitview_api::{
    Format, LastTimeItem, LastTimeQuery, RangeIndex, SeriesItemError, SeriesLastTime, SeriesSelection,
};
use bitview_primitives::{Index, SeriesName};
use bitview_query::Error as QueryError;
use serde_json::to_vec;

use super::{check_series, serve, validate_name};
use crate::{
    AppState, Error,
    api::tags,
    error::{Result, is_client_error, item_error},
    extended::TransformResponseExtended,
    request_state::RequestState,
};

/// The rows it reads are the days to the one asked for, so an old day's answer is as settled as they are. The series that
/// can't be read by day are left out of what names the answer: only a release changes what their items say. It waits with
/// the formulas, never the charts: any day or figure is an answer of its own, which no cache holds yet.
async fn serve_last_times(state: AppState, headers: &HeaderMap, uri: &Uri, asked: LastTimeQuery) -> Result<Response> {
    if asked.at.is_some() && asked.value.is_some() {
        return Err(Error::bad_request("`at` compares that day's own value and `value` a figure of yours: pick one"));
    }
    asked.series.iter().try_for_each(validate_name)?;
    let index = Index::Day1;
    let daily = state.query.sync(|q| {
        let is_daily = |name: &&SeriesName| matches!(q.find_version(name, index), Ok(Some(_)));
        asked.series.iter().filter(is_daily).map(|name| name.as_str()).collect::<Vec<_>>()
    });
    if daily.is_empty() {
        check_series(&state, uri, &asked.series, index)?;
    }
    let end = asked.at.map(|at| RangeIndex::Int(index.date_to_index(at).map_or(0, |row| row as i64 + 1)));
    let days = SeriesSelection { series: daily.into(), index, start: None, end, limit: None, format: Format::JSON };
    // (No weight: the values are read, not sent, each series' once however often it is named.)
    serve(&state, headers, uri, state.series_compute(), days, usize::MAX.into(), move |q, r| {
        last_times_json(&asked.series, q.last_times(&r, &asked)?)
    })
    .await
}

/// An item per name, one that can't be answered saying why. When none can, the first one's error, but for one that isn't
/// about what was asked: that fails any list.
fn last_times_json(
    names: &[SeriesName],
    answers: Vec<StdResult<SeriesLastTime, QueryError>>,
) -> StdResult<Bytes, QueryError> {
    if answers.iter().all(StdResult::is_err) {
        let errors = answers.into_iter().filter_map(StdResult::err);
        return Err(errors.min_by_key(is_client_error).unwrap_or(QueryError::NoSeries));
    }
    let items = names.iter().zip(answers).map(|(series, answer)| {
        Ok(match answer {
            Ok(answer) => LastTimeItem::LastTime(answer.into()),
            Err(error) => LastTimeItem::Error(SeriesItemError { series: series.clone(), error: item_error(error)? }),
        })
    });
    Ok(to_vec(&items.collect::<StdResult<Vec<_>, QueryError>>()?)?.into())
}

pub fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/series/last-time", get_with(
        async |headers: HeaderMap, uri: Uri, Query(asked): Query<LastTimeQuery>, RequestState(state): RequestState| {
            serve_last_times(state, &headers, &uri, asked).await
        },
        |op| op.id("get_series_last_time").tag(tags::SERIES).summary("Get the last time a series was like this")
            .description("Whether a value is unusual: the last day a series was as high and the last day it was as low, or \
                never, and what the 90 days before were like, with a sentence that says it. For one series or several \
                (comma-separated): `series=price,tx_count`. For the latest day (today so far, where a value is read at a \
                block); for another, `at=2026-12-18`; for a figure of your own, `value=100000`: when was the price last at \
                $100,000? The answer is a list, an item per series in the order asked. A series that can't be answered (no \
                value that day, not served by day, unknown) has an `error` in its item and the others their answers; when \
                none can, the request fails with the first one's error. Days are compared: a series read at a day's last \
                block is compared there; where its days' highs and lows are series too, as the price's are, a figure is \
                looked for in those.")
            .json_response::<Vec<LastTimeItem>>().not_modified().not_found(),
    ))
}
