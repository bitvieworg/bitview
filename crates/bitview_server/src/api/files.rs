//! `GET /api/files/{name}`: the operator's own files, in `<bitviewdir>/files/`. Read at each request, so one written
//! beside and renamed into place is served whole from then on. Not in the API's documents, which are every server's.

use std::{
    fs,
    io::{self, ErrorKind},
    path::Path,
};

use axum::{
    http::{HeaderMap, HeaderValue, Method, Uri, header},
    response::{IntoResponse, Response},
};
use bitview_query::Error as QueryError;

use super::unknown_endpoint;
use crate::{
    Error,
    answer::{Answer, Content},
    request_state::RequestState,
};

pub const ROUTE: &str = "/api/files/{name}";

/// The largest file served: the most the budget of large bodies counts one as.
const MAX_BYTES: u64 = 8 * 1024 * 1024;

/// What is no regular file standing in the folder (a link, a folder, no such name) is an unknown address, as is any
/// for another method: routed by its method, the refusal would have an `Allow` header no unknown address has.
pub async fn get(method: Method, headers: HeaderMap, uri: Uri, RequestState(state): RequestState) -> Response {
    let unknown = unknown_endpoint(&uri);
    let Some(name) = name(&uri).filter(|_| matches!(method, Method::GET | Method::HEAD)) else {
        return Error::not_found(unknown).into_response();
    };
    let path = state.files_path.join(name);
    state
        .respond(&headers, state.chain(), move |_| {
            // (Not followed: a link's target may be anywhere.)
            let Some(file) = path.symlink_metadata().ok().filter(fs::Metadata::is_file) else {
                return Err(QueryError::NotFound(unknown));
            };
            if file.len() > MAX_BYTES {
                return Err(io::Error::other(format!("{} is over {MAX_BYTES} bytes: not served", path.display())).into());
            }
            let bytes = fs::read(&path).map_err(|error| match error.kind() {
                ErrorKind::NotFound => QueryError::NotFound(unknown),
                _ => error.into(),
            })?;
            let content = Content::new(bitview_website::content_type(&path), bytes)
                .with(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
            Ok(Answer::built(content))
        })
        .await
}

/// The file's name, from the address as sent: with no `/`, `%` or leading dot, it can't leave the folder. With no query
/// and no capital (which a Mac's disk reads as its small letter), a file has one address, so a CDN one copy.
fn name(uri: &Uri) -> Option<&Path> {
    let name = uri.path_and_query()?.as_str().strip_prefix("/api/files/")?;
    let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_' | b'.');
    (!name.starts_with('.') && name.bytes().all(plain)).then(|| Path::new(name))
}
