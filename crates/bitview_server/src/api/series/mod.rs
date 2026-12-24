//! Live `/api/series/*` API: catalog, search, info, single-series, bulk.

use std::{fmt::Write, result::Result as StdResult, slice};

use aide::axum::{ApiRouter, routing::get_with};
use axum::{
    body::Bytes,
    extract::{Path, Query},
    http::{HeaderMap, HeaderValue, Uri, header},
    response::{IntoResponse, Response},
};
use bitview_catalog::TreeNode;
use bitview_primitives::{Index, SeriesName};
use bitview_query::{
    Error as QueryError, Formula, Query as BrkQuery, ResolvedQuery, SeriesAnchor,
    WeightLimit, row_key_weight,
};
use bitview_api::{
    Catalog, CatalogSheet, ComputeSelection, DataRangeFormat, DetailedSeriesCount, Format, PaginatedSeries, SearchLatest,
    SearchLatestQuery, SearchQuery, SeriesData, SeriesDataItem, SeriesInfo, SeriesItemError, SeriesList, SeriesListQuery,
    SeriesNameWithIndex,
    SeriesSelection, SeriesTable,
};
use bitview_primitives::Version;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, to_vec};

use crate::{
    AppState, Error,
    answer::{Answer, Content, JSON},
    api::tags,
    canonical_url::{canonical, linked},
    error::{Result, item_error},
    extended::TransformResponseExtended,
    former_names::by_index,
    gates::Gate,
    params::Empty,
    request_state::RequestState,
    response_time::RefusedSeries,
};

#[cfg(feature = "full-api")]
pub mod last_time;
#[cfg(feature = "full-api")]
pub mod ranking;

#[derive(Deserialize, JsonSchema)]
struct SeriesParam {
    series: SeriesName,
}

#[derive(Deserialize, JsonSchema)]
struct SeriesNamesWithIndex {
    series: SeriesList,
    #[serde(deserialize_with = "Index::deserialize_requested")]
    index: Index,
}

#[derive(Deserialize, JsonSchema)]
struct SheetParam {
    /// A sheet's name in lower case, such as `fees`
    sheet: String,
}

/// A page of the names, at most a thousand of them, from the registry in memory: settled, as only
/// a release changes it. Unfiltered pages slice the registry directly; filtered ones scan it on a
/// blocking worker so they never stall the async reactor.
pub async fn serve_list(state: AppState, headers: &HeaderMap, query: SeriesListQuery) -> Response {
    if query.q.len() > MAX_INPUT_BYTES {
        return Error::bad_request(format!("list filter exceeds {MAX_INPUT_BYTES} UTF-8 bytes"))
            .into_response();
    }
    let tag = state.series_bodies.list.clone();
    // Unfiltered avoids a `spawn_blocking` hop and search queue; filtered `?q=` scans all ~33k names via `respond_named` (304s stay instant).
    if query.q.is_empty() {
        return state.respond_now(
            headers,
            Answer::json(tag, move |q| Ok(q.series_list(&query))).settled(true),
        );
    }
    state
        .respond_named(headers, state.series_search(), tag, move |q| {
            Content::json(&q.series_list(&query))
        })
        .await
}

fn check_search(q: &str) -> Result<()> {
    if q.len() > MAX_INPUT_BYTES {
        return Err(Error::bad_request(format!(
            "search query exceeds {MAX_INPUT_BYTES} UTF-8 bytes"
        )));
    }
    Ok(())
}

pub async fn serve_search(state: AppState, headers: &HeaderMap, search: SearchQuery) -> Result<Response> {
    check_search(&search.q)?;
    Ok(state
        .respond(headers, state.series_search(), move |q| {
            Ok(Answer::built(Content::json(&q.search_series(&search))?).settled(true))
        })
        .await)
}

/// Its values change with the block, so nothing but its bytes names it.
pub async fn serve_search_latest(
    state: AppState,
    headers: &HeaderMap,
    search: SearchLatestQuery,
) -> Result<Response> {
    check_search(&search.q)?;
    Ok(state
        .respond(headers, state.series_search(), move |q| {
            let found = q.search_latest(&search)?;
            Ok(Answer::built(Content::json(&found)?).at_height(Some(found.height)))
        })
        .await)
}

/// The most decoded bytes of one series name, a search query or a list filter, served as `x-limits.series_name_bytes`.
pub(crate) const MAX_INPUT_BYTES: usize = 1024;

pub async fn serve_series_info(
    state: AppState,
    headers: &HeaderMap,
    uri: &Uri,
    series: SeriesName,
) -> Result<Response> {
    validate_name(&series)?;
    let Some(found) = state.query.sync(|q| q.series(&series)) else {
        return Err(missing_series(&state, &series));
    };
    // Registry facts only, so only a release changes them.
    let tag = state.series_bodies.info.clone();
    let response =
        state.respond_now(headers, Answer::json(tag, move |_| Ok(found.info())).settled(true));
    Ok(linked(response, canonical_link(&state, uri, slice::from_ref(&series))))
}

/// For a request naming an alias, the same request by the ids the aliases answer as:
/// `Link: <…>; rel="canonical"`. Only the header tells: the body is the alias's own.
fn canonical_link(state: &AppState, uri: &Uri, names: &[SeriesName]) -> Option<HeaderValue> {
    let renames: Vec<(&str, &str)> = state.query.sync(|q| {
        (names.iter())
            .filter_map(|name| Some((name.as_str(), q.canonical_series(name)?)))
            .collect()
    });
    (!renames.is_empty()).then(|| canonical(&renamed(uri, &renames)))
}

/// The address with each first name of `renames` replaced by the second where it is a whole name in it, decoded or
/// percent-encoded around it.
fn renamed(uri: &Uri, renames: &[(&str, &str)]) -> String {
    let url = uri.path_and_query().map_or(uri.path(), |url| url.as_str());
    let bytes = url.as_bytes();
    let is_word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    let mut address = String::with_capacity(url.len() + 16);
    let mut at = 0;
    while at < url.len() {
        let start = at;
        if is_word(bytes[at]) {
            while at < url.len() && is_word(bytes[at]) {
                at += 1;
            }
            let word = &url[start..at];
            let id = renames.iter().find(|(name, _)| *name == word);
            address.push_str(id.map_or(word, |(_, id)| id));
        } else {
            // A percent-escape (`%2C` between bulk names) separates like the character it encodes.
            let escape = bytes[at] == b'%'
                && bytes
                    .get(at + 1..at + 3)
                    .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit));
            at += if escape {
                3
            } else {
                url[at..].chars().next().map_or(1, char::len_utf8)
            };
            address.push_str(&url[start..at]);
        }
    }
    address
}

fn validate_name(series: &SeriesName) -> Result<()> {
    if series.len() > MAX_INPUT_BYTES {
        return Err(Error::bad_request(format!(
            "series name exceeds {MAX_INPUT_BYTES} UTF-8 bytes"
        )));
    }
    Ok(())
}

/// The error for a name no series has, with its nearest names: read from the names alone, so it
/// waits behind nothing.
fn missing_series(state: &AppState, series: &SeriesName) -> Error {
    state.query.sync(|q| q.missing_series_error(series)).into()
}

/// Refuses a request with every series of it that can't be answered, a line each, under the first one's code, and with the
/// whole request to make instead where each of them is another series today. A malformed name takes precedence.
fn check_series(state: &AppState, uri: &Uri, names: &[SeriesName], index: Index) -> Result<()> {
    names.iter().try_for_each(validate_name)?;
    let refused = state.query.sync(|q| q.refused_series(names, index));
    refuse(state, uri, names, index, refused)
}

/// What a bulk request to `address` would say of the names it can't answer, with the request for the others; none where it
/// answers them all, or where `address` is another route's.
pub fn refused_bulk(state: &AppState, address: &Uri) -> Option<String> {
    if address.path() != "/api/series/bulk" {
        return None;
    }
    let Query(SeriesSelection { series: names, index, .. }) = Query::try_from_uri(address).ok()?;
    names.iter().try_for_each(validate_name).ok()?;
    let refused = state.query.sync(|q| q.refused_series(&names, index));
    let places = refused.iter().map(|&(place, _)| place).collect::<Vec<_>>();
    let error = refuse(state, address, &names, index, refused).err()?;
    let all_are_known = state.query.sync(|q| places.iter().all(|&place| q.changed_series(&names[place], index).is_some()));
    let list = |of: &dyn Fn(usize) -> bool| {
        let names = names.iter().enumerate().filter(|&(place, _)| of(place));
        names.map(|(_, name)| name.as_str()).collect::<Vec<_>>().join(",")
    };
    let served = list(&|place| !places.contains(&place));
    Some(if all_are_known || served.is_empty() {
        error.message().to_owned()
    } else {
        let address = address.to_string().replacen(&list(&|_| true), &served, 1);
        error.and(&format!("For the others, ask `{address}`.")).message().to_owned()
    })
}

/// [`check_series`]'s error for the `refused` ones of `names`, by their places; none for none.
fn refuse(
    state: &AppState,
    uri: &Uri,
    names: &[SeriesName],
    index: Index,
    refused: Vec<(usize, QueryError)>,
) -> Result<()> {
    let now = state.query.sync(|q| {
        let names = refused.iter().map(|&(place, _)| &names[place]);
        names.filter_map(|name| Some((name.as_str(), q.changed_series(name, index)?))).collect::<Vec<_>>()
    });
    let every_one_is_known = now.len() == refused.len();
    let refused = refused.into_iter().map(|(place, error)| Error::from(by_index(error, &names[place], index)));
    let Some(error) = Error::together(refused.collect()) else {
        return Ok(());
    };
    Err(if every_one_is_known {
        error.and(&format!("Ask `{}`.", renamed(uri, &now)))
    } else {
        error
    })
}

pub async fn serve_latest(
    state: AppState,
    headers: &HeaderMap,
    uri: &Uri,
    series: SeriesName,
    index: Index,
) -> Result<Response> {
    check_series(&state, uri, slice::from_ref(&series), index)?;
    let link = canonical_link(&state, uri, slice::from_ref(&series));
    let response = state
        .respond(headers, state.series_data(), move |q| {
            let (value, as_of) = q.latest_json(&series, index)?;
            Ok(Answer::built(Content::new(JSON, value)).at_height(as_of))
        })
        .await;
    Ok(linked(response, link))
}

pub async fn serve_len(
    state: AppState,
    headers: &HeaderMap,
    uri: &Uri,
    series: SeriesName,
    index: Index,
) -> Result<Response> {
    check_series(&state, uri, slice::from_ref(&series), index)?;
    let link = canonical_link(&state, uri, slice::from_ref(&series));
    let response = state
        .respond(headers, state.series_data(), move |q| {
            let length = q.len(&series, index)?;
            // The JSON number depends only on the length, not on the chain tip.
            Ok(Answer::ready(format!("len-{length}"), Content::json(&length)?))
        })
        .await;
    Ok(linked(response, link))
}

pub async fn serve_version(
    state: AppState,
    headers: &HeaderMap,
    uri: &Uri,
    series: SeriesName,
    index: Index,
) -> Result<Response> {
    validate_name(&series)?;
    let version = state.query.sync(|q| q.find_version(&series, index));
    let Some(version) = version.map_err(|error| by_index(error, &series, index))? else {
        return Err(missing_series(&state, &series));
    };
    let answer = Answer::ready(format!("sv-{version}"), Content::json(&version)?);
    let response = state.respond_now(headers, answer);
    Ok(linked(response, canonical_link(&state, uri, slice::from_ref(&series))))
}

/// What names resolved rows, and whether they are settled:
/// - historical: `s{v}-r{start}-{end}-{anchor:x}`, the anchor being the last block the rows
///   depend on (for calendar indexes, the following period's first block): stable across
///   appends, changed by any reorg replacing those rows. Settled.
/// - tip: `s{v}-t{tip_hash:x}`. Changes per block, reorg-safe.
fn series_tag(query: &ResolvedQuery) -> (String, bool) {
    let v = u32::from(query.version());
    let range = query.range();
    match query.anchor() {
        SeriesAnchor::Historical(hash) => (
            format!("s{v}-r{}-{}-{:x}", range.start, range.end, *hash),
            true,
        ),
        SeriesAnchor::Tip(hash) => (format!("s{v}-t{:x}", *hash), false),
    }
}

/// `Content-Disposition` for a download named `filename`.
fn attachment(filename: &str) -> HeaderValue {
    if filename.is_ascii() && !filename.contains('"') && !filename.contains('\\') {
        let quoted = format!("attachment; filename=\"{filename}\"");
        if let Ok(value) = HeaderValue::try_from(quoted) {
            return value;
        }
    }
    let mut value = String::from("attachment; filename*=UTF-8''");
    for byte in filename.bytes() {
        write!(value, "%{byte:02X}").unwrap();
    }
    HeaderValue::try_from(value).expect("ASCII attachment header")
}

/// Shared response pipeline for formatted series data.
///
/// One admitted blocking job keeps resolution and formatting under the same
/// pin. Matching validators skip filename and body preparation.
pub async fn serve(
    state: &AppState,
    headers: &HeaderMap,
    uri: &Uri,
    gate: Gate<'_>,
    params: SeriesSelection,
    limit: WeightLimit,
    to_bytes: impl FnOnce(&BrkQuery, ResolvedQuery) -> StdResult<Bytes, QueryError>
    + Clone
    + Send
    + 'static,
) -> Result<Response> {
    check_series(state, uri, &params.series, params.index)?;
    let link = canonical_link(state, uri, &params.series);
    let response = state
        .respond(headers, gate, move |q| {
            let resolved = q.resolve(params, limit)?;
            let (tag, settled) = series_tag(&resolved);
            let as_of = resolved.as_of();
            let answer = Answer::new(tag, move |q| {
                Ok(match resolved.format() {
                    Format::CSV => {
                        let filename = attachment(&resolved.csv_filename());
                        Content::new("text/csv", to_bytes(q, resolved)?)
                            .with(header::CONTENT_DISPOSITION, filename)
                    }
                    Format::JSON => Content::new(JSON, to_bytes(q, resolved)?),
                })
            });
            Ok(answer.settled(settled).at_height(as_of))
        })
        .await;
    Ok(linked(response, link))
}

/// Several series in one answer. In JSON, a name no series has gets its error in its place, as long as another is served.
/// (Only a release changes what those items say, as it does what names the answer.)
async fn serve_bulk(state: &AppState, headers: &HeaderMap, uri: &Uri, mut params: SeriesSelection) -> Result<Response> {
    let missing = missing_items(state, uri, &params)?;
    let refused = RefusedSeries(missing.len());
    if !missing.is_empty() {
        let is_served = |place: &usize| missing.iter().all(|(missing, _)| missing != place);
        let served = (params.series.iter().enumerate()).filter(|(place, _)| is_served(place));
        params.series = served.map(|(_, name)| name.as_str()).collect::<Vec<_>>().into();
    }
    let mut response = serve(state, headers, uri, state.series_data(), params, state.max_weight.into(), move |q, r| {
        q.format_bulk(r, &missing).map(Bytes::from)
    })
    .await?;
    if refused.0 > 0 {
        response.extensions_mut().insert(refused);
    }
    Ok(response)
}

/// The JSON of each name of a bulk request that no series has, by its place. The request is refused whole with no name left
/// to serve, with a series that isn't served at its index, or as CSV, which [`serve`] does.
fn missing_items(state: &AppState, uri: &Uri, params: &SeriesSelection) -> Result<Vec<(usize, Vec<u8>)>> {
    let names = &params.series;
    names.iter().try_for_each(validate_name)?;
    if params.format == Format::CSV {
        return Ok(Vec::new());
    }
    let refused = state.query.sync(|q| q.refused_series(names, params.index));
    let is_missing = |error: &QueryError| matches!(error, QueryError::SeriesNotFound(_) | QueryError::SeriesRetired { .. });
    if refused.len() == names.len() || !refused.iter().all(|(_, error)| is_missing(error)) {
        refuse(state, uri, names, params.index, refused)?;
        return Ok(Vec::new());
    }
    let items = refused.into_iter().map(|(place, error)| {
        let item = SeriesItemError { series: names[place].clone(), error: item_error(error)? };
        Ok((place, to_vec(&item)?))
    });
    Ok(items.collect::<StdResult<_, QueryError>>()?)
}

/// A formula's answer: one named by its bytes for numbers alone, else through [`serve`] over
/// the series it names behind its own gate, which checks its own bounds in place of the weight.
async fn serve_compute(
    state: AppState,
    headers: &HeaderMap,
    uri: &Uri,
    params: ComputeSelection,
) -> Result<Response> {
    let formula = Formula::parse(&params.formula)?;
    let max_rows = state.max_weight / size_of::<f64>();
    let Some(selection) = formula.selection(params)? else {
        let body = state.query.sync(|q| q.compute(&formula, None, max_rows))?;
        let answer = Answer::built(Content::new(JSON, body)).settled(true);
        return Ok(state.respond_now(headers, answer));
    };
    serve(&state, headers, uri, state.series_compute(), selection, usize::MAX.into(), move |q, r| {
        q.compute(&formula, Some(r), max_rows).map(Bytes::from)
    })
    .await
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/series", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_now(&headers, state.series_bodies.catalog.answer())
        },
        |op| op.id("get_series_tree").tag(tags::SERIES).summary("Series catalog")
            .mcp_out("Its answer, every series in one tree, is about 40 MB, more than one MCP call returns: `search` \
                finds series by words, and read_api's `list_series` lists them a page at a time")
            .description("The available series as a tree of categories and subcategories. A series renamed since a release sits at its released place too, under its released id, which answers as an alias: its description opens with `Earlier id of` and the current id.")
            .json_response::<TreeNode>().not_modified(),
    )).api_route("/api/catalog", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_now(&headers, state.series_bodies.front.answer())
        },
        |op| op.id("get_catalog").tag(tags::SERIES).summary("Catalog front")
            .description("The sheets the Catalog page sorts every series into, in its order, each with how many series it holds and the one that stands for it.")
            .json_response::<Catalog>().not_modified(),
    )).api_route("/api/catalog/{sheet}", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState, Path(path): Path<SheetParam>| -> Result<Response> {
            let sheets = &state.series_bodies.sheets;
            let sheet = sheets.get(&path.sheet).ok_or_else(|| {
                let names = sheets.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
                Error::not_found(format!("The Catalog has no such sheet. Its sheets: {names}"))
            })?;
            Ok(state.respond_now(&headers, sheet.answer()))
        },
        |op| op.id("get_catalog_sheet").tag(tags::SERIES).summary("Catalog sheet")
            .mcp_out("A sheet can be over 500 KB, more than one MCP call returns: `search` finds series by words")
            .description("Every series of one sheet, under the names their own descriptions open with. Series that measure the same thing are one figure, whose id is its first series': `series` gives each its id and the words that tell it apart, as places in the sheet's `choices` laid end to end, the plainest first. The figures people ask for most stand first in their group, as of the release.")
            .json_response::<CatalogSheet>().not_modified().not_found(),
    )).api_route("/api/series/count", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_now(&headers, state.series_bodies.count.answer())
        },
        |op| op.id("get_series_count").tag(tags::SERIES).summary("Series count")
            .description("How many series Bitview has: `distinct` counts each current series id once, whatever its indexes, and leaves out the earlier ids that renamed series still answer to. It is the number of names in `/api/series/list`, and of those in `/api/series` whose description doesn't open with `Earlier id of`.")
            .json_response::<DetailedSeriesCount>().not_modified(),
    )).api_route("/api/series/indexes", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_now(&headers, state.series_bodies.indexes.answer())
        },
        |op| op.id("list_indexes").tag(tags::SERIES).summary("List available indexes")
            .description("Every index a series can be read at, such as one row a day (`day1`) or one a block (`height`), by the name the series calls take.")
            .json_response::<Vec<Index>>().not_modified(),
    )).api_route("/api/series/list", get_with(
        async |headers: HeaderMap, RequestState(state): RequestState, Query(query): Query<SeriesListQuery>| {
            serve_list(state, &headers, query).await
        },
        |op| op.id("list_series").tag(tags::SERIES).summary("Series list")
            .description(&format!("The names of the available series, a page at a time: all of them, or with `q` only those that contain that text as written. `q` takes at most {MAX_INPUT_BYTES} UTF-8 bytes; to find series by words, use `GET /api/series/search`."))
            .json_response::<PaginatedSeries>().not_modified(),
    )).api_route("/api/series/search", get_with(
        async |headers: HeaderMap, RequestState(state): RequestState, Query(query): Query<SearchQuery>| {
            serve_search(state, &headers, query).await
        },
        |op| op.id("search_series").tag(tags::SERIES).summary("Search series")
            .description(&format!("The ids of the series that fit a question or a few plain words, best match first: those whose name, id or one sentence about them says every word (\"bitcoin\" goes without saying); when none fits them all, the closest. `GET /api/series/search/latest` says which they are, with what each is, its latest value and how much of the question it meets. A series is an on-chain metric: MVRV, realized price, SOPR, NUPL, supply held by long-term or short-term holders, coin age, addresses by balance, hashrate, fees, volume, and thousands more. Start here for any metric question, then read an id with `GET /api/series/{{series}}/{{index}}/latest` or `GET /api/series/{{series}}/{{index}}`. The first results are each of another figure, its series that fits the words best; the other series of those figures follow. A word counts for more in a name than in a description, and a rare word for more than a common one; a typing error and a word cut short are read as the nearest word there is. The decoded q parameter is limited to {MAX_INPUT_BYTES} UTF-8 bytes."))
            .json_response::<Vec<SeriesName>>().not_modified(),
    )).api_route("/api/series/search/latest", get_with(
        async |headers: HeaderMap, RequestState(state): RequestState, Query(query): Query<SearchLatestQuery>| {
            serve_search_latest(state, &headers, query).await
        },
        |op| op.id("search_series_latest").tag(tags::SERIES).summary("Search series, with their latest values")
            .description(&format!("What is MVRV now, in one call: the series closest to a question or to a few plain words, best first, each with what it is, its latest value and its unit. `match` says whether a series is what was asked: `full` when its name, its id or one sentence about it says every word, `closest` when none does, or the question has a date or a \"not\", with `met` for how much of it the series says; `series` is empty when nothing is close. `searched_for` gives the words as they were read when one was a typing error or cut short. Every value is as of one block, whose `height` and `time` come once. A series that has no value per block is read at its current day, and `unfinished` says that this day isn't over. `value` is `null` where the series has none at that block, never 0. The decoded q parameter is limited to {MAX_INPUT_BYTES} UTF-8 bytes."))
            .json_response::<SearchLatest>().not_modified(),
    )).api_route("/api/series/{series}", get_with(
        async |headers: HeaderMap, uri: Uri, _: Empty, RequestState(state): RequestState, Path(path): Path<SeriesParam>| -> Result<Response> {
            serve_series_info(state, &headers, &uri, path.series).await
        },
        |op| op.id("get_series_info").tag(tags::SERIES).summary("Get series info")
            .description(&format!("What a series measures and how it can be read: its description, unit and value type, how its values combine over time (the accumulation), the indexes it is served at, and those where values can be null. The description and the unit are left out when a series has none. The decoded series name is limited to {MAX_INPUT_BYTES} UTF-8 bytes."))
            .json_response::<SeriesInfo>().not_modified().not_found(),
    )).api_route("/api/series/{series}/{index}", get_with(
        async |headers: HeaderMap, uri: Uri, RequestState(state): RequestState, Path(path): Path<SeriesNameWithIndex>,
               Query(range): Query<DataRangeFormat>| -> Response {
            let params = SeriesSelection::from((path.index, path.series, range));
            serve(&state, &headers, &uri, state.series_data(), params, state.max_weight.into(), |q, r| q.format(r).map(Bytes::from))
                .await
                .into_response()
        },
        |op| op.id("get_series").tag(tags::SERIES).summary("Get series data")
            .description("The values of an on-chain metric (a series), all of them or a range, as JSON or CSV. The range is given as row numbers, dates (`2026-12-20`) or UTC times (`2026-12-20T00:00:00Z`), never as Unix seconds; `GET /api/series/search` finds the series' id. The values \
                come with no dates beside them: `GET /api/series/{series}/{index}/table` answers the same rows, \
                each with its date, and what the values measure. By a period of time (`day1`, `week1`, `month1`), the last \
                value is the current period's: it stands at the latest block and changes until the period is over. \
                `end=-1` leaves it out.")
            .json_response::<SeriesData>().csv_response().not_modified().not_found(),
    )).api_route("/api/series/{series}/{index}/table", get_with(
        async |headers: HeaderMap, uri: Uri, RequestState(state): RequestState, Path(path): Path<SeriesNamesWithIndex>,
               Query(range): Query<DataRangeFormat>| -> Response {
            let params = SeriesSelection::from((path.index, path.series, range));
            let limit = WeightLimit { max: state.max_weight, beside_values: row_key_weight(path.index) };
            serve(&state, &headers, &uri, state.series_data(), params, limit, |q, r| q.format_table(r).map(Bytes::from))
                .await
                .into_response()
        },
        |op| op.id("get_series_table").tag(tags::SERIES).summary("Get series as a table")
            .description("One or more series (comma-separated) as rows that can be read alone, each with its date: \
                `/api/series/price,mvrv/day1/table?start=-7` is the last seven days of both. Beside the rows, JSON says \
                what each column holds, which row isn't over yet (a week's total on its third day is not a fall), and, \
                for values made with Bitview's own price, how far off that can be. CSV is the columns and rows alone. \
                The range is given as row numbers, dates (`2026-12-20`) or UTC times (`2026-12-20T00:00:00Z`), `end` \
                not included; `GET /api/series/search` finds a series' id. `date` and `timestamp` needn't be asked for: \
                every row says its own.")
            .json_response::<SeriesTable>().csv_response().not_modified().not_found(),
    )).api_route("/api/series/{series}/{index}/data", get_with(
        async |headers: HeaderMap, uri: Uri, RequestState(state): RequestState, Path(path): Path<SeriesNameWithIndex>,
               Query(range): Query<DataRangeFormat>| -> Response {
            let params = SeriesSelection::from((path.index, path.series, range));
            serve(&state, &headers, &uri, state.series_data(), params, state.max_weight.into(), |q, r| q.format_raw(r).map(Bytes::from))
                .await
                .into_response()
        },
        |op| op.id("get_series_data").tag(tags::SERIES).summary("Get raw series data")
            .description("The values of a series with no object around them, as a plain JSON array or as CSV. `GET \
                /api/series/{series}/{index}` answers the same values inside an object that names their index, type and \
                range, and takes the same parameters. By a period of time (`day1`, `week1`, `month1`), the last value is \
                the current period's and changes until the period is over; `end=-1` leaves it out.")
            .json_response::<Vec<Value>>().csv_response().not_modified().not_found(),
    )).api_route("/api/series/{series}/{index}/latest", get_with(
        async |headers: HeaderMap, uri: Uri, _: Empty, RequestState(state): RequestState, Path(path): Path<SeriesNameWithIndex>| {
            serve_latest(state, &headers, &uri, path.series, path.index).await
        },
        |op| op.id("get_series_latest").tag(tags::SERIES).summary("Get latest series value")
            .description("The latest value of an on-chain metric (a series), alone rather than inside an object: a bare number has no unit, time or block beside it. By a period of time (`day1`, `week1`, `month1`), it is the current period's and changes until the period is over. The `unit` of `GET /api/series/{series}` says what it counts. `GET /api/series/search` finds the series' id.")
            .json_response::<Value>().not_modified().not_found(),
    )).api_route("/api/series/{series}/{index}/len", get_with(
        async |headers: HeaderMap, uri: Uri, _: Empty, RequestState(state): RequestState, Path(path): Path<SeriesNameWithIndex>| {
            serve_len(state, &headers, &uri, path.series, path.index).await
        },
        |op| op.id("get_series_len").tag(tags::SERIES).summary("Get series data length")
            .description("How many rows a series has at an index, the null ones included.")
            .json_response::<usize>().not_modified().not_found(),
    )).api_route("/api/series/{series}/{index}/version", get_with(
        async |headers: HeaderMap, uri: Uri, _: Empty, RequestState(state): RequestState, Path(path): Path<SeriesNameWithIndex>| -> Result<Response> {
            serve_version(state, &headers, &uri, path.series, path.index).await
        },
        |op| op.id("get_series_version").tag(tags::SERIES).summary("Get series version")
            .description("A number that changes when the way a series is computed or stored changes, not when it gets new values. New blocks and reorganizations don't by themselves change it.")
            .json_response::<Version>().not_modified().not_found(),
    )).api_route("/api/series/bulk", get_with(
        async |headers: HeaderMap, uri: Uri, Query(params): Query<SeriesSelection>, RequestState(state): RequestState| {
            serve_bulk(&state, &headers, &uri, params).await
        },
        |op| op.id("get_series_bulk").tag(tags::SERIES).summary("Bulk series data").not_found()
            .description("The values of several series at once, read at one index and over one range. JSON answers an array with \
                one `SeriesData` object per series, in the order asked, CSV one table. In JSON, a name no series has \
                gets `{\"series\", \"error\"}` in its place, and the others keep their values; CSV with such a name, or a \
                request with no other, is refused with a 404. For a single series, use `GET /api/series/{series}/{index}`. \
                For rows with their dates, use `GET /api/series/{series}/{index}/table`, which takes several series too. By a period of time (`day1`, `week1`, `month1`), \
                each series' last value is the current period's and changes until the period is over; `end=-1` leaves it out.")
            .json_response::<Vec<SeriesDataItem>>().csv_response().not_modified(),
    )).api_route("/api/series/compute", get_with(
        async |headers: HeaderMap, uri: Uri, Query(params): Query<ComputeSelection>, RequestState(state): RequestState| -> Response {
            serve_compute(state, &headers, &uri, params).await.into_response()
        },
        |op| op.id("compute_series").tag(tags::SERIES).summary("Compute a formula over series").not_found()
            .description(&format!("The result of a formula over series, such as `market_cap / realized_cap`, computed by the server: one \
                value, or one per row. It reads the series, by their ids from `GET /api/series/search`, at one index and \
                over one range (rows selected as `GET /api/series/{{series}}/{{index}}` selects them). Row by row: \
                numbers, `+ - * / ^`, comparisons `< > <= >= == !=` (true or false; arithmetic reads true as 1; they \
                don't chain: `(a < x) * (x < b)` is true where both hold), `abs`, `log`, `log10`, `sqrt`, `exp`, `min(a, \
                b)`, `max(a, b)`, `mod(a, b)` (what is left of `a` divided by `b`), `sma(x, n)`, `lag(x, n)`, `change(x, n)` (`n` rows back; earlier rows are read for \
                them), `cumsum(x)` (from the range's start), `cummax(x)` and `cummin(x)` (the highest or lowest since \
                the series began). Or one value over the range: `sum`, `mean`, `median`, `min`, `max`, `first`, `last`, \
                `count` (rows present and not false, so `count(x > 3)` counts the rows where it holds), `argmax` or \
                `argmin` (the highest or lowest value, its row, and on a calendar index its date, or its time where a row is \
                shorter than a day). Only the rows where a condition holds: `mean(x / (y > 3))`, as a division by false is \
                null. The last row where \
                a condition held: `argmax(cumsum(x > 3))`; its value is how many rows did, 0 for none. Nulls stay null and \
                are left out of reductions. Answers `{{\"value\": …}}`, or row by row `{{\"index\", \"start\", \"end\", \
                \"data\"}}`; with a `note` when the range starts after the latest block, so holds no row. Examples: `count(price_close < realized_price)` on `day1` over 2024; `argmax(fees)` over a \
                year of `height`; `market_cap / realized_cap` at a date; `mean(tx_count / (mod(timestamp - 172800, 604800) < \
                172800))` on `day1`, Saturdays and Sundays alone; `(5896.5 - 7037.9) / 7037.9 * 100` (numbers \
                alone need no index). The highest or lowest rows of one series, over every block too: `GET \
                /api/series/{{series}}/{{index}}/ranking`. Bounds: {}.", Formula::bounds()))
            .json_response::<Value>().not_modified(),
    ))
}
