//! One spelling per answer. A CDN keys on a URL's text, so a respelling that changes nothing
//! would reach the server every time. Refused before any work: a `?` or `&` with nothing to
//! separate, a `%XX` written where it needn't be or in another case than the URL's others, and a hash
//! or key that isn't in lowercase. A lone `?` at the end, as a form sent empty leaves, is answered as the address without
//! it: one spelling more. Escapes all in lowercase pass, as curl writes them: one spelling
//! more, never one per escape. Numbers and lists hold to one spelling in their own types. A released
//! name that keeps answering (a series alias, a route alias, a former name of an index or a
//! parameter) answers as the current one and links it.

use std::{borrow::Cow, iter};

use axum::{
    extract::Request,
    http::Uri,
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::Error;

/// Hex at least this long is a hash or a public key.
const MIN_HEX_KEY: usize = 64;

pub async fn refuse_respelled(mut request: Request, next: Next) -> Response {
    let link = without_lone_mark(request.uri()).map(|uri| {
        let link = canonical(uri.path());
        *request.uri_mut() = uri;
        link
    });
    match respelling(request.uri()) {
        None => linked(next.run(request).await, link),
        Some(fix) => Error::bad_request(format!(
            "this spelling of the URL isn't accepted: {fix}"
        ))
        .into_response(),
    }
}

/// The address before a `?` with nothing after it.
fn without_lone_mark(uri: &Uri) -> Option<Uri> {
    if uri.query() == Some("") { Uri::try_from(uri.path()).ok() } else { None }
}

/// How to write a URL that isn't in its one spelling.
fn respelling(uri: &Uri) -> Option<Cow<'static, str>> {
    let query = uri.query();
    let texts = || iter::once(uri.path()).chain(query);
    let escapes = || texts().flat_map(escapes_in);
    let has_digit = |case: fn(&u8) -> bool| escapes().flatten().any(|digit| case(&digit));
    if let Some(query) = query && query.split('&').any(str::is_empty) {
        let pairs = query.split('&').filter(|pair| !pair.is_empty()).collect::<Vec<_>>().join("&");
        let separator = if pairs.is_empty() { "" } else { "?" };
        let address = format!("{}{separator}{pairs}", uri.path());
        Some(format!("remove the `?` or `&` that separates nothing, and ask `{address}`").into())
    } else if escapes().any(is_needless) {
        Some("write `%XX` only for a character that needs it".into())
    } else if has_digit(u8::is_ascii_lowercase) && has_digit(u8::is_ascii_uppercase) {
        Some("write every `%XX` in uppercase".into())
    } else if texts().any(has_uppercase_hex_key) {
        Some("write hashes and keys in lowercase".into())
    } else {
        None
    }
}

/// The two hex digits of each `%XX`.
fn escapes_in(text: &str) -> impl Iterator<Item = [u8; 2]> {
    text.as_bytes().windows(3).filter_map(|window| match *window {
        [b'%', high, low] => Some([high, low]),
        _ => None,
    })
}

/// `~` isn't counted: browsers' `URLSearchParams` always writes it as `%7E`.
fn is_needless(escape: [u8; 2]) -> bool {
    let [high, low] = escape.map(|digit| (digit as char).to_digit(16).unwrap_or(0) as u8);
    let byte = high << 4 | low;
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_')
}

fn has_uppercase_hex_key(text: &str) -> bool {
    text.split(['/', '=', '&']).any(|part| {
        part.len() >= MIN_HEX_KEY
            && part.bytes().all(|byte| byte.is_ascii_hexdigit())
            && part.bytes().any(|byte| byte.is_ascii_uppercase())
    })
}

/// `Link: <url>; rel="canonical"`, naming the request by the current name.
pub fn canonical(url: &str) -> axum::http::HeaderValue {
    axum::http::HeaderValue::try_from(format!("<{url}>; rel=\"canonical\""))
        .expect("a URL that parsed is a header value")
}

/// The answer to a request by a released name, with `link` ([`canonical`]) to the same request by
/// the current one. An error names no canonical URL: only an answer does, its 304 included. A link
/// the answer already has stays: it was made last, from an address with the other names current.
pub fn linked(mut response: Response, link: Option<axum::http::HeaderValue>) -> Response {
    let status = response.status();
    if let Some(link) = link
        && !status.is_client_error()
        && !status.is_server_error()
    {
        response.headers_mut().entry(axum::http::header::LINK).or_insert(link);
    }
    response
}
