use std::path::Path;

use axum::{
    body::{Body, Bytes},
    http::{HeaderMap, HeaderName, HeaderValue, Response, StatusCode, Uri, header},
    response::{IntoResponse, Redirect},
};
use bitview_http::{CDN_CACHE_CONTROL, CachePolicy, IMMUTABLE, REVALIDATE};

use crate::{
    Error,
    page_info::{self, Form, Listed, Listing, explorer::Placed},
    router::Site,
    said::Said,
    website::{self, File, RELEASES, Routes, WORKERS},
};

/// Addresses served elsewhere on the site, each old folder (a path from the root) with where its addresses go now: a
/// link or a search result to the old address still arrives, and so does one written for another explorer's addresses.
/// The first that fits an address wins. Each goes to a page the site serves (`check_moved`), under a folder that lists
/// its addresses (page info) only to one it lists or one its rename record (moved.txt) sends on to; or to a site of its
/// own.
const MOVED: &[(&str, To)] = &[
    ("series", To::Page("/catalog/")),
    ("api-changes", To::Page("/changes/")),
    // The page's first name (29 October to 18 December 2026); its sections' addresses and its query (`?coins=awake`)
    // go along.
    ("compass", To::Under("pendulum")),
    // The same: its first name (24 to 29 December 2026).
    ("any-second-now", To::Under("soon")),
    // The two pages' first release cards, which posts from then name. (`/card/compass/`, a card made on demand, goes
    // where its page did.)
    ("assets/cards/compass.jpg", To::Replaced("/assets/cards/pendulum.jpg")),
    ("assets/cards/any-second-now.jpg", To::Replaced("/assets/cards/soon.jpg")),
    // The explorer's places (`page_info/explorer.rs`), at the root on mempool.space and the explorers that copy its
    // addresses.
    ("address", To::Under("explorer/address")),
    ("tx", To::Under("explorer/tx")),
    ("block", To::Under("explorer/block")),
    ("mempool-block", To::Under("explorer/mempool-block")),
    // The old charts' addresses name nothing in Studio, which replaced them, but for those we gave out that it has the
    // same chart of.
    ("charts/market/price", To::Replaced("/studio/presets/price/in-dollars")),
    ("charts/market/all-time-high/time-since", To::Replaced("/studio/presets/price/all-time-high-days-since")),
    ("charts", To::Replaced("/studio/")),
    // Studio's presets' first addresses (October 2026), each to its place now, written as listed. One that has been
    // renamed since is found as the address under the new folder, in the folder's rename record (moved.txt).
    ("studio/chart", To::Under("studio/presets")),
    // Calendar's part on the pools (until 23 December 2026) is Miners' subject now.
    ("calendar/pools", To::Page("/miners/")),
    // The page about the Rust crates, under the project's first name (until 27 December 2026).
    ("brk", To::Replaced("/dev/")),
    ("stats", To::Site("https://stats.bitview.space/")),
];

/// Where a moved folder's addresses go.
enum To {
    /// The same place under the new folder, the query kept: a folder whose page makes the addresses under it.
    Under(&'static str),
    /// The page now there, the query kept: the page reads the same one (Catalog's `?series=`, Changes' `?id=`).
    Page(&'static str),
    /// The page now there alone: nothing of the old address names anything in it.
    Replaced(&'static str),
    /// Another site, from the folder's own address alone.
    Site(&'static str),
}

/// Panics, naming the entry, unless each of `MOVED` goes to a page the site serves: an `Under`'s folder is answered by
/// a page that makes the addresses under it (`website::ROUTES`, its page info then saying which exist: `respond`), and
/// a `Page`'s or `Replaced`'s page answers 200. Checked once, as the router starts, so no request asks it.
pub(crate) fn check_moved(site: &Site) {
    let mut wrong = Vec::new();
    for (from, to) in MOVED {
        let (to, served, page) = match *to {
            To::Under(to) => (
                to,
                website::get_file(&format!("{to}/")).is_ok_and(|page| page.routes.is_some()),
                "a page that makes the addresses under it",
            ),
            To::Page(to) | To::Replaced(to) => (
                to,
                to.parse::<Uri>().is_ok_and(|uri| {
                    respond(site, &uri, &HeaderMap::new(), &Said::PLAIN).is_ok_and(|answer| answer.status() == StatusCode::OK)
                }),
                "a page",
            ),
            To::Site(_) => continue,
        };
        if !served {
            wrong.push(format!("MOVED /{from}/ goes to {to}, which the site doesn't answer with {page}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The site's page for an address that names nothing.
const NOT_FOUND_PAGE: &str = "404.html";

/// Any address on the site, `/` included: the file it names, else where it moved, else the page it names in lower case,
/// else the not-found answer. A file there always wins. Every answer is read as the type it declares, and another site
/// it links to learns at most that the visit came from this one (not which address: an explorer's names what was looked
/// up). `said` is what the server says of the address, one of Explorer's places.
pub(crate) fn file_handler(site: &Site, headers: &HeaderMap, uri: &Uri, said: &Said) -> Response<Body> {
    let mut response = match respond(site, uri, headers, said) {
        Err(error) if error.is_not_found() => match moved(uri.path(), uri.query()).or_else(|| in_lower_case(site, uri)) {
            Some(to) => permanent(&to),
            None => not_found(
                wants_page(headers)
                    .then(|| website::get_file(NOT_FOUND_PAGE).ok())
                    .flatten(),
            ),
        },
        // An app's own answer to a browser, at an address of its folder that names nothing (`missing`).
        Ok(page) if page.status() == StatusCode::NOT_FOUND => {
            in_lower_case(site, uri).map_or(page, |to| permanent(&to))
        }
        answer => answer.into_response(),
    };
    let headers = response.headers_mut();
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    response
}

/// Where a request under a moved page's old folder goes now: the new page whatever follows the folder, or the same
/// place under the new folder when the address is written the one way (no other spelling names anything there).
/// From the path as sent (still percent-encoded), so what it encodes stays encoded in `Location`.
pub fn moved(path: &str, query: Option<&str>) -> Option<String> {
    let (to, rest) = MOVED.iter().find_map(|(from, to)| {
        let rest = path.strip_prefix('/')?.strip_prefix(from)?;
        (rest.is_empty() || rest.starts_with('/'))
            .then(|| (to, rest.strip_prefix('/').unwrap_or(rest)))
    })?;
    match to {
        // A rest with an extension names no place: the target's fallback skips those too (`website::get_file`).
        To::Under(to) => (is_one_address(path) && Path::new(rest).extension().is_none())
            .then(|| with_query(&format!("/{to}/{rest}"), query)),
        To::Page(to) => Some(with_query(to, query)),
        To::Replaced(to) => Some(to.to_string()),
        To::Site(to) => rest.is_empty().then(|| to.to_string()),
    }
}

/// The page an address with capitals names once written in lower case, as every page's is: a reader types "Exposed" as
/// they see or hear it. Where it moved, if that is where it is.
fn in_lower_case(site: &Site, uri: &Uri) -> Option<String> {
    let path = uri.path().to_ascii_lowercase();
    if path == uri.path() {
        return None;
    }
    [Some(with_query(&path, uri.query())), moved(&path, uri.query())]
        .into_iter()
        .flatten()
        .find_map(|address| page_at(site, address))
}

/// The address of the page `address` leads to. Only a page: a block explorer's place tells its capitals apart (an
/// address's), so none is guessed, the slash after it or not (`Said::Nothing`: no place is there).
fn page_at(site: &Site, address: String) -> Option<String> {
    let answer = respond(site, &address.parse().ok()?, &HeaderMap::new(), &Said::Nothing).ok()?;
    let named = |name| answer.headers().get(name).and_then(|value: &HeaderValue| value.to_str().ok());
    match named(header::LOCATION) {
        Some(to) => page_at(site, to.to_owned()),
        None => named(header::CONTENT_TYPE)?.starts_with("text/html").then_some(address),
    }
}

/// `path` with `query`, which a URL keeps before any fragment.
fn with_query(path: &str, query: Option<&str>) -> String {
    match (query, path.split_once('#')) {
        (Some(query), Some((place, fragment))) => format!("{place}?{query}#{fragment}"),
        (Some(query), None) => format!("{path}?{query}"),
        (None, _) => path.to_owned(),
    }
}

/// The address written with the slash the other way.
fn other_spelling(address: &str) -> String {
    address
        .strip_suffix('/')
        .map_or_else(|| format!("{address}/"), str::to_owned)
}

/// A file's version, its content hash; a page's, what a release alone changes of it.
const VERSION: HeaderName = HeaderName::from_static("bitview-version");

/// For an address that names nothing: a page with 404 to a browser (`wants_page`), else the plain message (made a
/// problem document by the API server's error layer). Neither is stored: which one comes depends on `Accept`, which a
/// CDN's cache key leaves out.
fn not_found(page: Option<File>) -> Response<Body> {
    let mut response = match page {
        Some(page) => {
            let mut response = file_response(page.contents(), page.content_type, page.policy);
            *response.status_mut() = StatusCode::NOT_FOUND;
            response
        }
        None => Error::not_found().into_response(),
    };
    CachePolicy::NoStore.mark(&mut response);
    response
}

/// A file's 200, with its page's `policy` (`website::policy`).
fn file_response(
    contents: Bytes,
    content_type: &'static str,
    policy: Option<HeaderValue>,
) -> Response<Body> {
    let mut response = Response::new(Body::from(contents));
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    if let Some(policy) = policy {
        headers.insert(header::CONTENT_SECURITY_POLICY, policy);
    }
    response
}

/// Whether a request asks for a page: a browser's navigation lists `text/html` in `Accept`.
fn wants_page(headers: &HeaderMap) -> bool {
    bitview_http::accepts(headers, "text/html")
}

/// A 308 to where an address is answered now, revalidated as the site's files are: without a lifetime a browser may
/// keep a permanent redirect as long as it likes, and where an address goes can change with a release (`MOVED`).
fn permanent(location: &str) -> Response<Body> {
    let mut response = Redirect::permanent(location).into_response();
    CachePolicy::Revalidate.apply(response.headers_mut());
    response
}

fn respond(site: &Site, uri: &Uri, request_headers: &HeaderMap, said: &Said) -> Result<Response<Body>, Error> {
    // The path as sent: written the one way, it has no escape to decode. The not-found page is
    // the answer to other addresses, not one of its own.
    let path = uri.path().strip_prefix('/').unwrap_or_default();
    if !is_one_address(uri.path()) || path == NOT_FOUND_PAGE {
        return Err(Error::not_found());
    }
    if let Some((asked, path)) = [RELEASES, WORKERS]
            .into_iter()
            .find_map(|folder| path.strip_prefix(folder))
            .and_then(|rest| rest.split_once('/'))
    {
        return released(site, path, asked == website::release(), uri, request_headers);
    }
    let found = match website::get_file(path) {
        // No file there: a listed page's Markdown twin, at an address of its own.
        Err(error) if error.is_not_found() => {
            return twin(site, uri, request_headers).ok_or(error);
        }
        found => found?,
    };
    let file = &found.path;
    let content_type = found.content_type;
    let has_slash = path.ends_with('/');
    // A folder's page is at its address with the slash, the links' and the sitemap's.
    if !path.is_empty() && !has_slash && file.ends_with(Path::new(path).join("index.html")) {
        return Ok(permanent(&with_query(
            &format!("{}/", uri.path()),
            uri.query(),
        )));
    }
    // No slash after a file's name. A query only for a page, whose script reads it, or a file's version (`?v=`, as
    // pages name files): its own is held for good; another (an open page's from before a release) gets the current
    // file, revalidated, as only the current version is served.
    if has_slash && file.ends_with(Path::new(path)) {
        return Err(Error::not_found());
    }
    let kept = match uri.query().filter(|_| content_type != "text/html") {
        None => Kept::Document,
        Some(query) => match query.strip_prefix("v=") {
            Some(version) if version == website::version(found.hash) => Kept::Versioned,
            Some(_) => Kept::Document,
            None => return Err(Error::not_found()),
        },
    };
    match site.pages.find(&found.path, uri.path()) {
        Listing::Listed(listed) => {
            listed_answer(site, &listed, Form::Html, uri.path(), request_headers)
        }
        Listing::Placed(_) if matches!(said, Said::Nothing) => missing(found, request_headers),
        Listing::Placed(placed) => Ok(placed_answer(site, &placed, said, request_headers)),
        Listing::Unlisted => Ok(answer(found, site.kept(kept), request_headers)),
        // Not one of an app's addresses. One it once had: where it opens now. One of them written the slash the other
        // way (its letters or digits too, in Explorer), or under a folder that moved (`MOVED`), or both: there, the
        // folder's old addresses too, so one answer whatever the address has been through.
        Listing::Unknown => {
            let rewritten = moved(uri.path(), None);
            let to = [Some(uri.path()), rewritten.as_deref()]
                .into_iter()
                .flatten()
                .flat_map(|address| [address.to_owned(), other_spelling(address)])
                .find_map(|address| site.pages.opens(&found.path, &address));
            match to {
                Some(to) => Ok(permanent(&with_query(&to, uri.query()))),
                None => missing(found, request_headers),
            }
        }
    }
}

/// A 404 for search engines at an address of `page`'s folder that names nothing; a browser still gets an app that reads
/// its own address, to say what's missing there (an address that never was), and the site's 404 for a page whose
/// addresses are its sections.
fn missing(page: File, request_headers: &HeaderMap) -> Result<Response<Body>, Error> {
    if page.routes == Some(Routes::Client) && wants_page(request_headers) {
        Ok(not_found(Some(page)))
    } else {
        Err(Error::not_found())
    }
}

/// The Markdown twin of a listed page, for an address that names no file: the page's address and `.md`
/// (`page_info::twin`), without a query. `None` when it is no listed page's.
fn twin(site: &Site, uri: &Uri, request_headers: &HeaderMap) -> Option<Response<Body>> {
    let page = page_info::twin_page(uri.path()).filter(|_| uri.query().is_none())?;
    let index = website::get_file(page.strip_prefix('/')?).ok()?;
    let Listing::Listed(listed) = site.pages.find(&index.path, page) else {
        return None;
    };
    listed_answer(site, &listed, Form::Markdown, page, request_headers).ok()
}

/// A listed page at `address`, or its Markdown twin: each names the other in `Link`, so a reader of one finds the
/// other, and a search engine the page.
fn listed_answer(
    site: &Site,
    listed: &Listed<'_>,
    form: Form,
    address: &str,
    request_headers: &HeaderMap,
) -> Result<Response<Body>, Error> {
    let kept = site.kept(Kept::Document);
    // Named as the site loaded: a request that has it costs no page.
    let tag = listed.tag(form);
    let mut response = tagged(tag, tag, kept, request_headers, || {
        file_response(listed.contents(form), form.content_type(), listed.policy(form))
    });
    let link = match form {
        Form::Html => format!(
            "<{}>; rel=\"alternate\"; type=\"text/markdown\"",
            page_info::twin(address)
        ),
        Form::Markdown => format!("<{address}>; rel=\"canonical\""),
    };
    let link = HeaderValue::try_from(link).map_err(|error| Error::internal(error.to_string()))?;
    response.headers_mut().insert(header::LINK, link);
    Ok(response)
}

/// A file at a release's address (`RELEASES`, or a worker's: `WORKERS`), by its path written the one way (no folder's
/// page, no slash after a file's name, no page: those have one address, outside any release). The current release's
/// never changes, so it's held for good; another's (asked by a page from before a release) is the current file,
/// revalidated, as only the current release is served.
fn released(
    site: &Site,
    path: &str,
    current: bool,
    uri: &Uri,
    request_headers: &HeaderMap,
) -> Result<Response<Body>, Error> {
    let found = website::get_file(path)?;
    if found.path.to_str() != Some(path)
        || found.content_type == "text/html"
        || uri.query().is_some()
    {
        return Err(Error::not_found());
    }
    let kept = site.kept(if current { Kept::Versioned } else { Kept::Document });
    Ok(answer(found, kept, request_headers))
}

/// How long an answer's bytes stay what they are at its address.
#[derive(Clone, Copy)]
enum Kept {
    /// At an address naming the version served (a file's, or the current release's): for good.
    Versioned,
    /// Anywhere else: until the next release.
    Document,
}

impl Site {
    /// The browser's policy for an answer, and the CDN's own where it differs. Browsers are never purged, so a
    /// document is asked for again each second. A CDN purged on every release (`cdn_purged`, the server's `--cdn`)
    /// keeps an embedded site's documents until then, as only a release changes them.
    fn kept(&self, kept: Kept) -> (&'static str, Option<&'static str>) {
        match kept {
            Kept::Versioned => (IMMUTABLE, None),
            Kept::Document => {
                (REVALIDATE, self.cdn_purged.then_some(IMMUTABLE))
            }
        }
    }
}

/// A file's 200, or its 304 to a request that has it.
fn answer(
    found: File,
    kept: (&'static str, Option<&'static str>),
    request_headers: &HeaderMap,
) -> Response<Body> {
    tagged(found.hash, found.hash, kept, request_headers, || {
        file_response(found.contents(), found.content_type, found.policy)
    })
}

/// One of Explorer's places, with what is said of it: until the next release where only that changes it, else asked
/// again each second. One the server couldn't tell of is kept by nobody.
fn placed_answer(site: &Site, placed: &Placed<'_>, said: &Said, request_headers: &HeaderMap) -> Response<Body> {
    let page = placed.page(said);
    let whole = || file_response(page.contents(), Form::Html.content_type(), page.policy());
    let kept = match said {
        Said::Sentences { settled: true, .. } => site.kept(Kept::Document),
        Said::Sentences { settled: false, .. } => (REVALIDATE, None),
        Said::Nothing | Said::Unknown => {
            let mut response = whole();
            response.headers_mut().insert(VERSION, HeaderValue::from_static(placed.version()));
            CachePolicy::NoStore.apply(response.headers_mut());
            return response;
        }
    };
    tagged(&page.tag, placed.version(), kept, request_headers, whole)
}

/// The answer `full` makes, or a 304 to a request that has it, with the validator and cache policy the two share, and
/// the version of the page: what a release alone changes of it, for an open page to tell a newer one is served
/// (`website/assets/version`). (Not told by the validator, which a CDN that rewrites pages drops: Cloudflare does.)
fn tagged(
    etag: &str,
    version: &str,
    (browser, cdn): (&'static str, Option<&'static str>),
    request_headers: &HeaderMap,
    full: impl FnOnce() -> Response<Body>,
) -> Response<Body> {
    let mut response = if bitview_http::if_none_match(request_headers, Some(etag.as_bytes())) {
        bitview_http::not_modified()
    } else {
        full()
    };
    let headers = response.headers_mut();
    // Weak: a CDN compressing the file serves other bytes under the same validator.
    headers.insert(header::ETAG, format!("W/\"{etag}\"").parse().unwrap());
    headers.insert(VERSION, version.parse().unwrap());
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(browser));
    if let Some(cdn) = cdn {
        headers.insert(CDN_CACHE_CONTROL, HeaderValue::from_static(cdn));
    }
    response
}

/// Whether the path as sent is written the one way: no escape, no empty, `.` or `..` segment, which
/// also keeps a request inside the website, and no `index.html`, as a folder's page is at the
/// folder's address.
fn is_one_address(path: &str) -> bool {
    let path = path.trim_prefix('/');
    !path.contains('%')
        && path
            .split_terminator('/')
            .all(|segment| !matches!(segment, "" | "." | ".." | "index.html"))
}
