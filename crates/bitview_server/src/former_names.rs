//! A request that names an index or a query parameter as an earlier release documented it is
//! answered as the same request by today's names, plus `Link: <current>; rel="canonical"`, as a
//! series alias and a route alias are. Its address is rewritten before the route reads it, so a
//! former name beside the current one is a parameter given twice, which every route refuses.

use std::{
    collections::HashMap,
    sync::{Arc, LazyLock},
};

use axum::{
    extract::Request,
    http::{StatusCode, Uri},
    middleware::Next,
    response::Response,
};
use bitview_primitives::Index;
use bitview_query::{Error as QueryError, FormerIs, FormerSeries};

use crate::{canonical_url::{canonical, linked}, former_routes::ROUTE_ALIASES};

/// The query parameters v0.11 and v0.12 also read under another name in `/api/{area}/`, with the
/// name read now; a parameter renamed later adds its former name here.
fn former_params(area: &str) -> &'static [(&'static str, &'static str)] {
    match area {
        "series" => &[
            ("from", "start"), ("f", "start"), ("s", "start"),
            ("to", "end"), ("t", "end"), ("e", "end"),
            ("count", "limit"), ("c", "limit"), ("l", "limit"),
            ("metrics", "series"), ("m", "series"),
            ("i", "index"),
            ("p", "page"),
        ],
        "urpd" => &[("bucket", "agg")],
        _ => &[],
    }
}

/// The series ids of the releases since v0.12.2 that are another id now, from the record the Changes page reads: one with
/// the same unit and calculation answers, the others are refused with today's id and what changed, or with the request that
/// computes one that is gone.
pub fn former_series() -> Vec<FormerSeries> {
    let is_id = |name: &str| name.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_');
    let record = bitview_website::former_names();
    // (A few dozen different ones.)
    let mut changes = HashMap::<(&str, &str), Arc<str>>::new();
    (record.lines().skip(1))
        .filter_map(|line| {
            let mut columns = line.split('\t');
            let mut next = || columns.next();
            let (was, now, todo, multiply, _since, note) = (next()?, next()?, next()?, next()?, next()?, next()?);
            // (The record holds addresses and parameters too.)
            if was == now || !is_id(was) {
                return None;
            }
            let is = if now == "-" {
                (!note.is_empty()).then(|| FormerIs::Gone(note.into()))?
            } else if !is_id(now) {
                return None;
            } else if multiply.is_empty() && matches!(todo, "rename" | "nothing") {
                FormerIs::Renamed(now.into())
            } else {
                let change = changes.entry((multiply, note)).or_insert_with(|| change_in_words(multiply, note));
                FormerIs::Changed(now.into(), change.clone())
            };
            Some(FormerSeries { was: was.into(), is })
        })
        .collect()
}

/// What sets a series apart from its former id, in words: a note begins with the units where they differ, "cents to
/// dollars; computed another way".
fn change_in_words(multiply: &str, note: &str) -> Arc<str> {
    let (units, rest) = note.split_once("; ").map_or((note, None), |(units, rest)| (units, Some(rest)));
    match units.split_once(" to ") {
        Some((from, to)) if !multiply.is_empty() => {
            let rest = rest.map(|rest| format!(", and {rest}")).unwrap_or_default();
            format!("in {to}, not {from} (the old number times {multiply}){rest}").into()
        }
        _ => note.into(),
    }
}

/// The series that were another one by one index alone, `total_size/tx_index`, each with what that request is told.
static BY_INDEX: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    (bitview_website::former_names().lines())
        .filter_map(|line| {
            let mut columns = line.split('\t');
            let (was, now, note) = (columns.next()?, columns.next()?, columns.nth(3)?);
            // (Addresses begin with the `/`. An index that is gone is `-`: the error lists those left.)
            if was.starts_with('/') || !was.contains('/') || now == "-" {
                return None;
            }
            let note = if note.is_empty() { String::new() } else { format!(", {note}") };
            Some((was.to_owned(), format!("by this index is another series now{note}: /api/series/{now}")))
        })
        .collect()
});

/// The error of a read by an index the series isn't served at, saying so where that was another series.
pub fn by_index(error: QueryError, name: &str, index: Index) -> QueryError {
    match (error, BY_INDEX.get(&format!("{name}/{}", index.name()))) {
        (QueryError::SeriesUnsupportedIndex { series, .. }, Some(answer)) => {
            QueryError::SeriesUnsupportedIndex { series, answer: answer.clone() }
        }
        (error, _) => error,
    }
}

/// The addresses the record holds as gone, each with what its 404 says to ask now. Those of a route alias aren't here: they
/// answer, or say what to ask by the request's own values.
pub fn gone_addresses() -> Vec<(String, String)> {
    let answered = |was: &str| ROUTE_ALIASES.iter().any(|alias| was.starts_with(alias.earlier.trim_end_matches("/{*rest}")));
    (bitview_website::former_names().lines())
        .filter_map(|line| {
            let mut columns = line.split('\t');
            let (was, now, note) = (columns.next()?, columns.next()?, columns.nth(3)?);
            if !was.starts_with('/') || was == now || answered(was) {
                return None;
            }
            let ask = match (now, note) {
                ("-", "") => return None,
                ("-", note) => note.to_owned(),
                (now, "") => now.to_owned(),
                (now, note) => format!("{now} ({note})"),
            };
            Some((was.to_owned(), format!("This URL is gone. Instead: {ask}")))
        })
        .collect()
}

/// On a refused request, the address it was read as: its error quotes it (`json_error`), since the
/// error speaks of today's names alone.
#[derive(Clone)]
pub struct ReadAs(pub String);

pub async fn answer(mut request: Request, next: Next) -> Response {
    let Some(uri) = current(request.uri()) else {
        return next.run(request).await;
    };
    let address = uri.to_string();
    *request.uri_mut() = uri;
    let mut response = linked(next.run(request).await, Some(canonical(&address)));
    if response.status() == StatusCode::BAD_REQUEST {
        response.extensions_mut().insert(ReadAs(address));
    }
    response
}

/// The same request's address by today's names, if it has a former one and its area ever had any.
/// The router has already read the path's index: `SeriesNameWithIndex` takes its former names itself.
pub fn current(uri: &Uri) -> Option<Uri> {
    let area = uri.path().strip_prefix("/api/")?.split('/').next()?;
    let params = former_params(area);
    if params.is_empty() {
        return None;
    }
    let url = uri.path_and_query()?.as_str();
    let mut target = String::with_capacity(url.len() + 16);
    for (at, segment) in uri.path().split('/').enumerate() {
        if at > 0 {
            target.push('/');
        }
        // `/api/series/{series}/{index}`, and the routes under it.
        target.push_str(if at == 4 && area == "series" { index_now(segment) } else { segment });
    }
    for (at, pair) in uri.query().into_iter().flat_map(|query| query.split('&')).enumerate() {
        target.push(if at == 0 { '?' } else { '&' });
        let (name, value) = pair.split_at(pair.find('=').unwrap_or(pair.len()));
        let name = params
            .iter()
            .find(|(former, _)| *former == name)
            .map_or(name, |&(_, now)| now);
        target.push_str(name);
        match value.strip_prefix('=') {
            Some(index) if name == "index" => {
                target.push('=');
                target.push_str(index_now(index));
            }
            _ => target.push_str(value),
        }
    }
    // Longer names can take an address past the longest a URI may be: it is then left as it came,
    // and refused.
    if target == url { None } else { Uri::try_from(target).ok() }
}

fn index_now(name: &str) -> &str {
    Index::from_former(name).map_or(name, |index| index.name())
}
