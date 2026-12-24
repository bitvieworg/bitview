//! A request that names an index or a query parameter as an earlier release documented it is
//! answered as the same request by today's names, plus `Link: <current>; rel="canonical"`, as a
//! series alias and a route alias are. Its address is rewritten before the route reads it, so a
//! former name beside the current one is a parameter given twice, which every route refuses.

use axum::{
    extract::Request,
    http::{StatusCode, Uri},
    middleware::Next,
    response::Response,
};
use bitview_primitives::Index;

use crate::canonical_url::{canonical, linked};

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
