//! What the address answers until the site is there: what the server waits for or is busy with, in the words of its own
//! log. A browser gets a page that turns into the site; a program, the API's error for a state that isn't there yet.

use std::{env::home_dir, path::Path};

use axum::{
    Router,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Response},
};
use bitview_api::ErrorCode;
use bitview_logger::Now;
use bitview_website::LOGO;

use crate::error::Error;

/// Asks again every two seconds, by itself.
const PAGE: &str = include_str!("starting.html");

pub fn app() -> Router {
    Router::new().fallback(answer)
}

async fn answer(headers: HeaderMap) -> Response {
    // Whoever reaches the address reads it: the home folder is often its owner's name.
    let Now { text: mut now, share } = bitview_logger::now();
    // (A service's may be `/`.)
    if let Some(home) = home_dir().as_deref().and_then(Path::to_str).filter(|home| home.len() > 1) {
        now = now.replace(home, "~");
    }
    let browser = headers
        .get(header::ACCEPT)
        .is_some_and(|accept| accept.to_str().is_ok_and(|accept| accept.contains("text/html")));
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
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    // The next request comes on a connection of its own, which the site may answer.
    headers.insert(header::CONNECTION, HeaderValue::from_static("close"));
    response
}
