//! Bitview's MCP server at `/mcp`: stateless and read-only. `tools/list` names the designed tools, one per kind of
//! question, and `read_api`, which reaches every GET operation of the API by its id, but those marked out with a
//! reason. Each call reads the API from this server's own router: the same handlers, admission and answers as over
//! HTTP, without a socket. The sentence saying one value of a series is the query's, which no route answers.

use std::{future::ready, sync::Arc, time::Duration};

use axum::{
    Router,
    body::{Body, Bytes},
    http::{
        HeaderMap, Request, StatusCode,
        header::{ACCEPT, LINK},
    },
    middleware,
    response::Redirect,
    routing::{any, get, post},
};
use bitcoin::hex::DisplayHex;
use bitview_api::RangeIndex;
use bitview_http::BITVIEW_HEIGHT;
use bitview_primitives::{Index, SeriesName};
use bitview_query::Figure;
use serde_json::{
    Map, Value, json,
    value::{RawValue, to_raw_value},
};
use tower::ServiceExt;
use tower_http::cors::CorsLayer;

use catalog::Catalog;
use protocol::{Results, ToolResult, server_meta};
use transport::{BodyError, read_capped};

use crate::AppState as ServerState;

mod catalog;
mod cite;
mod designed;
mod discovery;
mod guide;
mod logo;
mod page;
mod protocol;
mod size;
mod tools;
mod transport;

pub use discovery::{DESCRIPTION, ROUTE_ALIASES};
pub use protocol::SUPPORTED_PROTOCOL_VERSIONS;

/// Where the server is mounted. `/mcp/` is not a second spelling: it redirects here.
pub const PATH: &str = "/mcp";
/// The name the server goes by on its page, its card and in its info.
const DISPLAY_NAME: &str = "Bitview";
/// The most a call reads from the API, all its reads together: every default answer fits (the largest, a raw URPD of
/// all coins, is 1.3 MB). What it answers is far less: `size` cuts it to pages.
const MAX_ANSWER_BYTES: usize = 2 * 1024 * 1024;
const MAX_API_ERROR_BYTES: usize = 2_048;
/// The longest answer a citation repeats as its value: a number, a hash, a date.
const MAX_CITED_VALUE_BYTES: usize = 100;
/// How long browsers may reuse a CORS preflight.
const PREFLIGHT_MAX_AGE: Duration = Duration::from_secs(24 * 60 * 60);

pub struct AppState {
    catalog: Catalog,
    /// The API, with every layer it answers through.
    api: Router,
    /// The public origin, which answers cite.
    site_url: String,
    server_meta: Map<String, Value>,
    results: Results,
    /// The server's own state, for the one thing no route answers: a figure's sentence.
    server: ServerState,
}

/// The MCP routes, for `site_url` (the public origin, no trailing slash), calling `api`.
pub fn router(api: Router, server: ServerState, site_url: &str) -> Router {
    let catalog = Catalog::embedded(site_url);
    let public_url = format!("{site_url}{PATH}");
    let logo_url = format!("{public_url}/{}", logo::PATH);
    let server_name = discovery::server_name(DISPLAY_NAME, site_url);
    let server_info = json!({
        "name": server_name,
        "title": DISPLAY_NAME,
        "version": env!("CARGO_PKG_VERSION"),
        "icons": [{ "src": logo_url, "mimeType": "image/png", "sizes": ["512x512"] }],
        "websiteUrl": public_url,
    });
    let server_meta = server_meta(&server_name);
    let results = Results::new(server_info, &server_meta, catalog.instructions(), catalog.tools_json(), catalog.skill());
    let home = page::route(page::render(DISPLAY_NAME, &public_url, &logo_url, site_url), site_url);
    // One privacy policy, one set of terms and one support page cover every Bitview service: the site's.
    let site_pages = ["privacy", "terms", "support"]
        .into_iter()
        .fold(Router::new(), |router, page| {
            let to = Redirect::permanent(&format!("{site_url}/{page}/"));
            router.route(&format!("{PATH}/{page}"), get(move || ready(to.clone())))
        });
    let state = Arc::new(AppState {
        catalog,
        api,
        site_url: site_url.to_owned(),
        server_meta,
        results,
        server,
    });

    Router::new()
        .route(PATH, home.merge(post(transport::post).with_state(state)))
        .route(&format!("{PATH}/"), any(|| ready(Redirect::permanent(PATH))))
        .route(&format!("{PATH}/logo.png"), get(logo::get))
        .merge(site_pages)
        .merge(discovery::router(DISPLAY_NAME, site_url, &public_url, &logo_url))
        .layer(middleware::from_fn(transport::page_guard))
        // Any page may call and read any route: the data is public and the server takes no credentials.
        .layer(CorsLayer::permissive().max_age(PREFLIGHT_MAX_AGE))
}

impl AppState {
    /// The value of `series` in row `row` of `index` (from the end when negative), and its sentence.
    async fn figure(&self, series: &str, index: Index, row: i64) -> Result<Figure, String> {
        let series = SeriesName::from(series);
        let admission = self.server.series_data().admission;
        self.server
            .query
            .read(Some(admission), move |query| query.figure(&series, index, RangeIndex::Int(row)))
            .await
            .map_err(|error| error.to_string())
    }

    /// Calls a tool; `None` for a name `tools/list` doesn't have.
    async fn call(&self, name: &str, arguments: &Map<String, Value>) -> Option<ToolResult> {
        let tool = designed::find(name)?;
        Some(match tool.call(self, arguments).await {
            Ok(text) => self.tool_text(text),
            Err(error) => self.tool_error(error),
        })
    }

    /// Reads `path` from this server's own API, as an HTTP client would.
    async fn get(&self, path: &str) -> Result<Got, String> {
        self.answer(path, MAX_ANSWER_BYTES).await?.success()
    }

    /// `path`'s answer whatever its status, refused past `max_bytes`.
    async fn answer(&self, path: &str, max_bytes: usize) -> Result<Got, String> {
        let request = Request::get(path)
            .header(ACCEPT, "application/json, text/plain, text/csv")
            .body(Body::empty())
            .expect("a percent-encoded path makes a request");
        let response = self.api.clone().oneshot(request).await.unwrap_or_else(|never| match never {});
        let status = response.status();
        let headers = response.headers();
        let content_type = headers
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .split(';')
            .next()
            .unwrap()
            .trim()
            .to_ascii_lowercase();
        let canonical = canonical_request(headers);
        let as_of = headers
            .get(BITVIEW_HEIGHT)
            .and_then(|value| value.to_str().ok()?.parse().ok());
        let body = match read_capped(response.into_body(), max_bytes).await {
            Ok(body) => body,
            Err(BodyError::TooLarge) => return Err(too_large()),
            Err(BodyError::Failed(error)) => return Err(format!("Bitview API response read failed: {error}")),
        };
        Ok(Got { status, content_type, canonical, as_of, body })
    }

    fn tool_text(&self, text: String) -> ToolResult {
        ToolResult {
            content: Value::Array(vec![text_block(text)]),
            is_error: false,
            meta: self.server_meta.clone(),
        }
    }

    fn tool_error(&self, message: impl Into<String>) -> ToolResult {
        ToolResult {
            content: Value::Array(vec![text_block(message.into())]),
            is_error: true,
            meta: self.server_meta.clone(),
        }
    }
}

/// An API answer.
struct Got {
    status: StatusCode,
    content_type: String,
    /// The same request by current names, when it used an earlier one.
    canonical: Option<String>,
    /// The last block a series answer holds data of.
    as_of: Option<u32>,
    body: Bytes,
}

/// A text content block, taking `text` as it is: `json!` would copy it.
fn text_block(text: String) -> Value {
    Value::Object(Map::from_iter([
        ("type".to_owned(), Value::from("text")),
        ("text".to_owned(), Value::String(text)),
    ]))
}

impl Got {
    /// The answer, or what its error status says.
    fn success(self) -> Result<Self, String> {
        if self.status.is_success() {
            return Ok(self);
        }
        let detail = String::from_utf8_lossy(&self.body[..self.body.len().min(MAX_API_ERROR_BYTES)]);
        let detail = detail.trim();
        let status = self.status.as_u16();
        Err(if detail.is_empty() {
            format!("Bitview API returned HTTP {status}")
        } else {
            format!("Bitview API returned HTTP {status}: {detail}")
        })
    }

    fn is_json(&self) -> bool {
        self.content_type == "application/json" || self.content_type.ends_with("+json")
    }

    /// Bytes: a raw block or transaction, a stored block audit.
    fn is_binary(&self) -> bool {
        self.content_type == "application/octet-stream"
    }

    fn utf8(self) -> Result<String, String> {
        String::from_utf8(self.body.into()).map_err(|_| "Bitview API returned invalid UTF-8 text".to_owned())
    }

    /// The answer as text, trimmed in place.
    fn text(self) -> Result<String, String> {
        let mut text = self.utf8()?;
        text.truncate(text.trim_end().len());
        text.drain(..text.len() - text.trim_start().len());
        Ok(text)
    }

    /// The answer as JSON, its bytes as the API wrote them, so every number stays exact (an f64 holds fewer digits
    /// than a BTC amount past 2^53 sats): `null` for no content, text as a string, and bytes as a hex string, as
    /// Bitcoin writes raw blocks and transactions (a model reads text only).
    fn json(self) -> Result<Box<RawValue>, String> {
        if self.status == StatusCode::NO_CONTENT {
            return Ok(RawValue::NULL.to_owned());
        }
        if self.is_json() {
            return RawValue::from_string(self.utf8()?).map_err(invalid_json);
        }
        if self.is_binary() {
            return Ok(to_raw_value(&self.body.to_lower_hex_string()).expect("a string serializes"));
        }
        Ok(to_raw_value(&self.text()?).expect("a string serializes"))
    }

    /// The answer parsed, for a caller reading its fields: `null` for no content, and text as a string.
    fn value(self) -> Result<Value, String> {
        if self.status == StatusCode::NO_CONTENT {
            return Ok(Value::Null);
        }
        if self.is_json() {
            return serde_json::from_slice(&self.body).map_err(invalid_json);
        }
        self.text().map(Value::String)
    }
}

/// Past [`MAX_ANSWER_BYTES`].
fn too_large() -> String {
    format!(
        "This answer is over {} MiB, the most a call reads: ask for less, with fewer parts, a shorter range, a \
         smaller limit or a coarser resolution",
        MAX_ANSWER_BYTES / (1024 * 1024)
    )
}

fn invalid_json(error: serde_json::Error) -> String {
    format!("Bitview API returned invalid JSON: {error}")
}

/// The request a `Link: <…>; rel="canonical"` header names, if the response has one.
fn canonical_request(headers: &HeaderMap) -> Option<String> {
    let link = headers.get(LINK)?.to_str().ok()?;
    let url = link.strip_suffix(r#">; rel="canonical""#)?.strip_prefix('<')?;
    Some(url.to_owned())
}
