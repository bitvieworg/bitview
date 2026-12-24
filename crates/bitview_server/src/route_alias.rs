//! A renamed route keeps answering at its released path: the same request to its current path,
//! the same answer, plus `Link: <current>; rel="canonical"`, as a series alias does. The module
//! owning a route declares its aliases beside it; `app` answers each module's table in one call,
//! over every router (API, site and MCP), so every layer of the current path runs once.

use axum::{
    Router,
    extract::Request,
    http::Uri,
    routing::any,
};
use tower::ServiceExt;

use crate::canonical_url::{canonical, linked};

/// A route's released path, and what a request to it is now; `None` for one that has no such answer, which goes on as it
/// came.
pub struct RouteAlias {
    pub earlier: &'static str,
    pub current: fn(&Uri) -> Option<String>,
}

/// `router` with each alias's earlier path answered by `router` at its current one.
/// Routing stops the start on an earlier path that is a route or two aliases sharing one.
pub fn answer(router: Router, aliases: &[RouteAlias]) -> Router {
    aliases.iter().fold(router.clone(), |routes, &RouteAlias { earlier, current }| {
        let router = router.clone();
        routes.route(
            earlier,
            any(move |mut request: Request| {
                // (An address longer than a URI may be isn't one: the request then goes on as it came.)
                let link = current(request.uri()).and_then(|target| Uri::try_from(target).ok()).map(|uri| {
                    let link = canonical(&uri.to_string());
                    *request.uri_mut() = uri;
                    link
                });
                let response = router.clone().oneshot(request);
                async move { linked(response.await.unwrap_or_else(|never| match never {}), link) }
            }),
        )
    })
}
