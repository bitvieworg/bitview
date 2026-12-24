use std::{sync::Arc, time::Instant};

use axum::{
    body::Body,
    extract::{OriginalUri, State},
    http::{Method, Request, Response},
    middleware::Next,
};
use bitview_http::CachePolicy;
use bitview_error::Updating;
use tracing::{error, info};

use crate::served::Answers;

/// On a bulk answer, how many of its series are an error in their place: the request log counts them, as it does a request
/// refused whole by its status.
#[derive(Clone, Copy)]
pub(crate) struct RefusedSeries(pub usize);

/// (The address asked for, not the one a route alias made of it: the log then says which old ones are still in use.)
pub(crate) async fn respond(
    State(answers): State<Arc<Answers>>,
    OriginalUri(uri): OriginalUri,
    request: Request<Body>,
    next: Next,
) -> Response<Body> {
    let method = request.method().clone();
    let start = Instant::now();
    let mut response = next.run(request).await;
    let latency = start.elapsed();
    let status_code = response.status();
    let status = status_code.as_u16();
    answers.count(status_code.is_server_error());

    // A client's mistake (4xx) is no fault of ours: at error, a client sending bad requests would use up the error
    // lines' per-second cap in the log file and drop the server's own faults.
    if let Some(at) = response.extensions().get::<Updating>() {
        let at = at.location();
        error!(%method, status, %uri, ?latency, %at);
    } else if status_code.is_server_error() {
        error!(%method, status, %uri, ?latency);
    } else {
        let refused = response.extensions().get::<RefusedSeries>().map(|refused| refused.0);
        info!(%method, status, %uri, ?latency, refused);
    }

    response.headers_mut().insert(
        "X-Response-Time",
        format!("{}us", latency.as_micros()).parse().unwrap(),
    );
    // A POST's answer, its errors too, is an action's: never stored. Set here, the one layer that
    // sees every API and website answer with its request's method. `/mcp`, outside it, sets no
    // freshness, and no cache stores a POST's answer without it.
    if method == Method::POST {
        CachePolicy::NoStore.apply(response.headers_mut());
    }
    response
}
