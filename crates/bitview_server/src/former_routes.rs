//! What `/api/metric`, `/api/metrics`, `/api/vecs` and `/api/mempool/price`, gone since v0.13.0, are now. Programs
//! written for them asked over 12,000 times a day in December 2026: where a route of today gives the answer in the form
//! the old one had, the old address answers it as a [`RouteAlias`]; where the form differs, the 404 names the request to
//! make instead.

use axum::http::Uri;

use crate::{former_names, route_alias::RouteAlias};

pub const ROUTE_ALIASES: &[RouteAlias] = &[
    RouteAlias { earlier: "/api/metrics", current: same_answer },
    RouteAlias { earlier: "/api/metrics/{*rest}", current: same_answer },
    RouteAlias { earlier: "/api/metric/{*rest}", current: same_answer },
    RouteAlias { earlier: "/api/vecs/{*rest}", current: same_answer },
    RouteAlias { earlier: "/api/mempool/price", current: same_answer },
];

fn same_answer(uri: &Uri) -> Option<String> {
    let (address, same_form) = today(uri)?;
    same_form.then_some(address)
}

/// What the 404 of a gone route asks for in its place, by today's names; `None` for any other address.
pub fn instead(uri: &Uri) -> Option<Uri> {
    let address = Uri::try_from(today(uri)?.0).ok()?;
    Some(former_names::current(&address).unwrap_or(address))
}

/// The same request to today's route, and whether its answer has the form the gone one gave: values alone, a list for
/// each of several series, and one value outside any list.
fn today(uri: &Uri) -> Option<(String, bool)> {
    let mut query = uri.query().unwrap_or_default().split('&').filter(|pair| !pair.is_empty()).collect::<Vec<_>>();
    // (CSV had the form it has now.)
    let csv = query.contains(&"format=csv");
    let end = find(&query, &["end", "to", "t", "e"]).map(|(_, end)| end);
    // The gone routes read no limit beside an end. Today's apply the tighter of the two, by the former parameter names
    // too: a rule for `/api/series` alone, and on purpose not this one.
    if end.is_some() {
        while take(&mut query, LIMIT).is_some() {}
    }
    // (By its numbers alone: that a date's range holds one row, only the read could tell.)
    let start = find(&query, &["start", "from", "f", "s"]).map_or("0", |(_, start)| start);
    let one_apart = |end: &str| Some(end.parse::<i64>().ok()?.checked_sub(1)? == start.parse::<i64>().ok()?);
    let one_row = start == "-1"
        || find(&query, LIMIT).is_some_and(|(_, limit)| limit == "1")
        || end.and_then(one_apart).unwrap_or(false);
    let data = |series: &str, index: &str| {
        (format!("/api/series/{series}/{index}/data"), csv || !one_row)
    };
    let (route, same_form) = match uri.path().strip_prefix("/api/")?.split('/').collect::<Vec<_>>()[..] {
        ["mempool", "price"] => ("/api/oracle/price".to_owned(), true),
        ["metrics"] => ("/api/series".to_owned(), true),
        ["metrics", route @ ("count" | "list" | "search")] => (format!("/api/series/{route}"), true),
        // (v0.1's search, gone since v0.2.0: its words in the path.)
        ["metrics", "search", words] => (format!("/api/series/search?q={}", words.replace('&', "%26")), true),
        ["metrics", "indexes"] => ("/api/series/indexes".to_owned(), false),
        ["metric", series] => (format!("/api/series/{}", names(series)), true),
        ["metric", series, index] | ["metric", series, index, "data"] => data(&names(series), index),
        ["metric", series, index, route @ ("latest" | "len" | "version")] => {
            (format!("/api/series/{}/{index}/{route}", names(series)), true)
        }
        ["metrics", "bulk"] | ["vecs", "query"] => {
            let index = take(&mut query, &["index", "i"])?;
            let series = names(take(&mut query, &["series", "metrics", "m", "ids", "v"])?);
            if series.contains(',') {
                (format!("/api/series/bulk?series={series}&index={index}"), csv)
            } else {
                data(&series, index)
            }
        }
        ["vecs", variant] => {
            let (index, series) = variant.split_once("-to-").or_else(|| variant.split_once("_to_"))?;
            data(&names(series), index)
        }
        _ => return None,
    };
    let mut address = route;
    for pair in query {
        address.push(if address.contains('?') { '&' } else { '?' });
        address.push_str(pair);
    }
    Some((address, same_form))
}

const LIMIT: &[&str] = &["limit", "count", "l", "c"];

/// The first parameter under one of `names`: its place and its value.
fn find<'a>(query: &[&'a str], names: &[&str]) -> Option<(usize, &'a str)> {
    query.iter().enumerate().find_map(|(at, pair)| {
        let (name, value) = pair.split_once('=')?;
        names.contains(&name).then_some((at, value))
    })
}

fn take<'a>(query: &mut Vec<&'a str>, names: &[&str]) -> Option<&'a str> {
    let (at, value) = find(query, names)?;
    query.remove(at);
    Some(value)
}

/// Series names as today's routes read them: `-` was read as `_`, and a list was split on spaces as on commas, empty names
/// left out.
fn names(names: &str) -> String {
    let names = names.replace('-', "_").replace("%2C", ",").replace("%2c", ",").replace("%20", ",").replace('+', ",");
    names.split(',').filter(|name| !name.is_empty()).collect::<Vec<_>>().join(",")
}
