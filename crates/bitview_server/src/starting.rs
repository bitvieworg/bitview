//! What the address answers until the site is there: what the server waits for or is busy with, in the words of its own
//! log. A browser's request waits a little for the site, then gets a page that turns into it; a program gets, at once, the
//! API's error for a state that isn't there yet.

use std::{env::home_dir, path::Path, sync::Arc, time::Duration};

use axum::{
    Router,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Response},
};
use bitview_api::ErrorCode;
use bitview_logger::Now;
use bitview_website::LOGO;
use tokio::{sync::SetOnce, time::timeout};
use tower::ServiceExt;

use crate::error::Error;

/// Asks again at once, by itself: that request waits in its turn, the page still showing.
const PAGE: &str = include_str!("starting.html");

/// How long a browser's request waits for the site: a short start shows no page, and a long one's page is this old at
/// most. Far below what a proxy waits for an answer (nginx 60 s), which past it shows an error page of its own that never
/// asks again.
const HOLD: Duration = Duration::from_secs(2);

pub fn app(site: Arc<SetOnce<Router>>) -> Router {
    Router::new().fallback(answer).with_state(site)
}

async fn answer(State(site): State<Arc<SetOnce<Router>>>, request: Request) -> Response {
    let browser = request
        .headers()
        .get(header::ACCEPT)
        .is_some_and(|accept| accept.to_str().is_ok_and(|accept| accept.contains("text/html")));
    let hold = if browser { HOLD } else { Duration::ZERO };
    let mut response = match timeout(hold, site.wait()).await {
        Ok(site) => site.clone().oneshot(request).await.unwrap_or_else(|never| match never {}),
        Err(_) => progress(browser),
    };
    // The next request comes on a connection of its own, which the site may answer.
    response.headers_mut().insert(header::CONNECTION, HeaderValue::from_static("close"));
    response
}

fn progress(browser: bool) -> Response {
    // Whoever reaches the address reads it: the home folder is often its owner's name.
    let Now { text: mut now, share } = bitview_logger::now();
    // (A service's may be `/`.)
    if let Some(home) = home_dir().as_deref().and_then(Path::to_str).filter(|home| home.len() > 1) {
        now = now.replace(home, "~");
    }
    let mut response = if browser {
        let now = now.replace('&', "&amp;").replace('<', "&lt;");
        let bar = share.map_or_else(String::new, |share| {
            format!(r#"<progress value="{share:.4}" aria-label="Done so far"></progress>"#)
        });
        let page = PAGE.replace("{logo}", LOGO).replace("{bar}", &bar).replace("{now}", &now);
        (StatusCode::SERVICE_UNAVAILABLE, Html(page)).into_response()
    } else {
        Error::new(StatusCode::SERVICE_UNAVAILABLE, ErrorCode::StateUpdating, now).into_response()
    };
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
