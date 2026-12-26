//! One way to answer a read. A route resolves an [`Answer`]: the tag naming what it would send,
//! how long its bytes stay what they are, and how to build it. The `304`, the body budget and the
//! cache class follow from it here, so no route chooses them.

use std::sync::Arc;

#[cfg(feature = "full-api")]
use axum::{BoxError, body::HttpBody};
use axum::{
    body::{Body, Bytes},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use bitview_http::{BITVIEW_HEIGHT, IMMUTABLE, REVALIDATE};
#[cfg(feature = "full-api")]
use bitview_primitives::BlockHashPrefix;
use bitview_primitives::{Height, tag_hash};
#[cfg(feature = "full-api")]
use bitview_query::{RepresentationId, ResolvedPoint};
use bitview_query::{Error as QueryError, Query, Result};
use serde::Serialize;
use serde_json::to_vec;
use tokio::{
    sync::Semaphore,
    time::{Instant, timeout_at},
};

use crate::{
    AppState, Error,
    etag::Etag,
    gates::{Bodies, Gate},
    raw_body::RawBodyPermit,
};

/// What a route answers with, resolved before any of the body is built.
pub struct Answer {
    tag: Etag,
    kind: Kind,
    build: Build,
    /// The last block the answer holds data of, sent as `Bitview-Height` with the `304` too, so a
    /// cache revalidating a body that didn't change learns the block it is now as of.
    as_of: Option<Height>,
}

/// Runs on the worker that resolved the answer, so it may hold what that pinned.
type Build = Box<dyn FnOnce(&Query) -> Result<Built>>;

/// How long the bytes at an answer's URL stay what they are: all its cache class follows from.
#[derive(Clone, Copy)]
enum Kind {
    /// They change at any time: the tip, the mempool, whatever the URL doesn't pin.
    Live,
    /// Derived from chain data the URL pins below the reorg window (JSON, CSV, the hash at a
    /// height), or prepared at startup from what only a release changes (catalogs,
    /// specifications): a release may reshape them, a deeper reorg replace them.
    Settled,
    /// Bytes permanently fixed at this URL: hash-committed chain data. No release changes them.
    Immutable,
}

impl Kind {
    /// The browser's policy, then the CDN's. Browsers are never purged, so only what no release
    /// changes is immutable for them; a second's reuse otherwise, which lets readers polling
    /// together share one answer. The CDN of a server run with `--cdn` is purged by its operator
    /// on every release and on a reorg deeper than the reorg window, so it keeps every settled
    /// answer until then.
    fn policies(self, cdn_cache_mode: CdnCacheMode) -> (&'static str, &'static str) {
        match (self, cdn_cache_mode) {
            (Self::Immutable, _) => (IMMUTABLE, IMMUTABLE),
            (Self::Settled, CdnCacheMode::Aggressive) => (REVALIDATE, IMMUTABLE),
            (Self::Settled, CdnCacheMode::Live) | (Self::Live, _) => (REVALIDATE, REVALIDATE),
        }
    }
}

/// What the CDN is told about settled answers (those a URL pins below the reorg window). Live
/// answers get one second of freshness either way.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CdnCacheMode {
    /// One second of CDN freshness, then revalidation. No stale-on-error reuse.
    #[default]
    Live,
    /// The CDN holds settled answers for up to a year as `immutable` (RFC 8246). The operator
    /// must purge it on every release, and on a reorg deeper than the reorg window.
    Aggressive,
}

/// Declares an answer's kind from whether what its URL pins is settled: [`Answer::settled`] or
/// [`Answer::committed`], for a helper several routes answer through.
#[cfg(feature = "full-api")]
pub type Settle = fn(Answer, bool) -> Answer;

impl Answer {
    /// An answer `tag` names: a request holding the tag gets `304`, and `build` never runs. The
    /// build prefix covers code changes. The rest must change whenever the bytes at this URL
    /// do, so it names what `build` reads under the same pin.
    pub fn new<B: Into<Built>>(
        tag: impl Into<Etag>,
        build: impl FnOnce(&Query) -> Result<B> + 'static,
    ) -> Self {
        Self {
            tag: tag.into(),
            kind: Kind::Live,
            build: Box::new(move |q| build(q).map(Into::into)),
            as_of: None,
        }
    }

    /// [`Self::new`] for the JSON of the value `value` reads.
    pub fn json<T: Serialize>(
        tag: impl Into<Etag>,
        value: impl FnOnce(&Query) -> Result<T> + 'static,
    ) -> Self {
        Self::new(tag, move |q| Content::json(&value(q)?))
    }

    /// An answer about a point's blocks, named by the last of them; `name` tells apart those about the
    /// same point.
    #[cfg(feature = "full-api")]
    pub fn of_point<T: Serialize>(
        name: &str,
        point: ResolvedPoint,
        value: impl FnOnce(&Query, &ResolvedPoint) -> Result<T> + 'static,
    ) -> Self {
        let (last, settled) = (point.last(), point.is_settled());
        let tag = format!("{name}-{:x}", *BlockHashPrefix::from(point.hash()));
        Self::json(tag, move |q| value(q, &point)).settled(settled).at_height(Some(last))
    }

    /// An answer whose content came with its name: `tag` saves a request holding it the
    /// transfer, not the work.
    pub fn ready(tag: impl Into<Etag>, content: Content) -> Self {
        Self::new(tag, move |_| Ok(content))
    }

    /// An answer only its own bytes name: for what is as cheap to build as to name, or has no
    /// cheaper identity.
    pub fn built(content: Content) -> Self {
        Self::ready(Etag::content(tag_hash(&content.bytes)), content)
    }

    /// JSON the query hands over with what names it. A body the pool keeps isn't copied.
    #[cfg(feature = "full-api")]
    pub fn identified(
        bytes: impl AsRef<[u8]> + Send + 'static,
        identity: RepresentationId,
    ) -> Self {
        Self::ready(
            Etag::representation(identity),
            Content::new(JSON, Bytes::from_owner(bytes)),
        )
    }

    /// For an answer the server shapes: whether what its URL pins lies below the reorg window,
    /// so that only a release or a deeper reorg changes the bytes at it.
    pub fn settled(mut self, settled: bool) -> Self {
        if settled {
            self.kind = Kind::Settled;
        }
        self
    }

    /// For an answer the hash in its URL commits to, byte for byte: whether its block lies below
    /// the reorg window, so that nothing short of a deeper reorg changes the bytes at it.
    pub fn committed(mut self, settled: bool) -> Self {
        if settled {
            self.kind = Kind::Immutable;
        }
        self
    }

    /// The last block the answer holds data of.
    pub fn at_height(mut self, height: Option<Height>) -> Self {
        self.as_of = height;
        self
    }
}

pub const JSON: &str = "application/json";

/// A built body and the headers describing it.
pub struct Content {
    status: StatusCode,
    content_type: &'static str,
    bytes: Bytes,
    header: Option<(HeaderName, HeaderValue)>,
}

impl Content {
    pub fn new(content_type: &'static str, bytes: impl Into<Bytes>) -> Self {
        Self {
            status: StatusCode::OK,
            content_type,
            bytes: bytes.into(),
            header: None,
        }
    }

    pub fn json(value: &impl Serialize) -> Result<Self> {
        Ok(Self::new(JSON, to_vec(value)?))
    }

    pub fn text(text: impl Into<Bytes>) -> Self {
        Self::new("text/plain", text)
    }

    pub fn with_status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    /// One more header describing the body (a file name, a `HEAD`'s length).
    pub fn with(mut self, name: HeaderName, value: HeaderValue) -> Self {
        self.header = Some((name, value));
        self
    }
}

/// What an answer's build makes.
pub enum Built {
    /// A body built whole, sent with its length.
    Whole(Content),
    /// A body written as it is sent.
    #[cfg(feature = "full-api")]
    Streamed(Streamed),
}

impl From<Content> for Built {
    fn from(content: Content) -> Self {
        Self::Whole(content)
    }
}

#[cfg(feature = "full-api")]
impl From<Streamed> for Built {
    fn from(streamed: Streamed) -> Self {
        Self::Streamed(streamed)
    }
}

impl Built {
    /// The bytes it keeps in memory until sent.
    fn held(&self) -> usize {
        match self {
            Self::Whole(content) => content.bytes.len(),
            #[cfg(feature = "full-api")]
            Self::Streamed(streamed) => streamed.held,
        }
    }

    /// The response sending it, `permit` held until its last byte is sent.
    fn into_response(self, permit: Option<RawBodyPermit>) -> Response {
        let (status, content_type, body, header) = match self {
            Self::Whole(Content {
                status,
                content_type,
                bytes,
                header,
            }) => (status, content_type, Body::from(bytes), header),
            #[cfg(feature = "full-api")]
            Self::Streamed(Streamed {
                content_type,
                body,
                held: _,
            }) => (StatusCode::OK, content_type, body, None),
        };
        let body = match permit {
            Some(permit) => permit.hold(body),
            None => body,
        };
        let mut response = Response::new(body);
        *response.status_mut() = status;
        let headers = response.headers_mut();
        headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
        if let Some((name, value)) = header {
            headers.insert(name, value);
        }
        response
    }
}

/// A body of no known length, written as the client reads it.
#[cfg(feature = "full-api")]
pub struct Streamed {
    content_type: &'static str,
    body: Body,
    held: usize,
}

#[cfg(feature = "full-api")]
impl Streamed {
    /// `body`, holding `held` bytes in memory until its last frame is sent.
    pub fn new<B>(content_type: &'static str, body: B, held: usize) -> Self
    where
        B: HttpBody<Data = Bytes> + Send + 'static,
        B::Error: Into<BoxError>,
    {
        Self {
            content_type,
            body: Body::new(body),
            held,
        }
    }

    /// No body and no `Content-Length`: a `HEAD` whose length isn't known before it is written.
    pub fn lengthless(content_type: &'static str) -> Self {
        Self {
            content_type,
            body: bitview_http::empty_lengthless(),
            held: 0,
        }
    }
}

/// What every attempt at an answer needs of its request and of the server.
struct Asked {
    /// The request's `If-None-Match` fields alone.
    validators: HeaderMap,
    cdn_cache_mode: CdnCacheMode,
}

impl Asked {
    fn new(state: &AppState, headers: &HeaderMap) -> Self {
        let mut validators = HeaderMap::new();
        for value in headers.get_all(header::IF_NONE_MATCH) {
            validators.append(header::IF_NONE_MATCH, value.clone());
        }
        Self {
            validators,
            cdn_cache_mode: state.cdn_cache_mode,
        }
    }

    /// The response `answer` makes: `304` for a request holding its tag, else the one `send`
    /// makes of its build, both under the answer's cache class.
    fn respond<E>(
        &self,
        answer: Answer,
        send: impl FnOnce(Build) -> std::result::Result<Response, E>,
    ) -> std::result::Result<Response, E> {
        let Answer { tag, kind, build, as_of } = answer;
        let mut response = if tag.matches(&self.validators) {
            bitview_http::not_modified()
        } else {
            send(build)?
        };
        let headers = response.headers_mut();
        tag.insert(headers);
        if let Some(height) = as_of {
            headers.insert(BITVIEW_HEIGHT, HeaderValue::from(u32::from(height)));
        }
        let (browser, cdn) = kind.policies(self.cdn_cache_mode);
        bitview_http::insert_cache_policy(headers, browser, cdn);
        Ok(response)
    }
}

/// Why a body wasn't built, or was dropped once built.
enum Refused {
    /// It needs `units` permits of this budget and not enough are free.
    Waits(Arc<Semaphore>, u32),
    Error(QueryError),
}

impl From<QueryError> for Refused {
    fn from(error: QueryError) -> Self {
        Self::Error(error)
    }
}

impl Bodies {
    /// The response sending what `build` makes, within the budget: a body holding 256 KiB and
    /// more keeps its permit until its last byte is sent. `held` is the permit an earlier
    /// attempt, finding none free, was made to wait for.
    fn send(
        &self,
        q: &Query,
        build: Build,
        held: Option<RawBodyPermit>,
    ) -> std::result::Result<Response, Refused> {
        let take = |budget: &Arc<Semaphore>, units: u32| {
            RawBodyPermit::try_acquire(budget, units)
                .ok_or_else(|| Refused::Waits(Arc::clone(budget), units))
        };
        let held = match (held, self) {
            (None, Self::Reserved(budget)) => Some(take(budget, 1)?),
            (held, _) => held,
        };
        let built = build(q)?;
        let size = built.held();
        let permit = match (held, self) {
            _ if !RawBodyPermit::retains(size) => None,
            (None, Self::WhenLarge(budget)) => Some(take(budget, RawBodyPermit::units(size))?),
            // A reserved budget's permit is taken above.
            (held, _) => held,
        };
        Ok(built.into_response(permit))
    }
}

impl AppState {
    /// Answers a read. `resolve` runs on a worker once admitted by `gate` and within the read
    /// deadline, and whatever it pins, the answer's `build` reads under. An answer whose body
    /// finds no permit free is dropped, waits for one off the worker, then is resolved again: any
    /// number can wait, so none holds a body meanwhile, and nothing resolved before the wait is
    /// sent after it.
    pub async fn respond(
        &self,
        headers: &HeaderMap,
        gate: Gate<'_>,
        resolve: impl FnOnce(&Query) -> Result<Answer> + Clone + Send + 'static,
    ) -> Response {
        self.try_respond(headers, gate, resolve)
            .await
            .unwrap_or_else(|error| Error::from(error).into_response())
    }

    async fn try_respond(
        &self,
        headers: &HeaderMap,
        gate: Gate<'_>,
        resolve: impl FnOnce(&Query) -> Result<Answer> + Clone + Send + 'static,
    ) -> Result<Response> {
        let asked = Arc::new((Asked::new(self, headers), gate.bodies));
        let deadline = self.query.read_deadline();
        let query = self.query.with_deadline(deadline);
        let mut held = None;
        // Twice at most: an attempt holding a permit asks for none.
        loop {
            let (asked, resolve) = (Arc::clone(&asked), resolve.clone());
            let attempt = query
                .read(Some(gate.admission), move |q| {
                    let (asked, bodies) = &*asked;
                    let answer = resolve(q)?;
                    Ok(asked.respond(answer, |build| bodies.send(q, build, held)))
                })
                .await?;
            let (budget, units) = match attempt {
                Ok(response) => return Ok(response),
                Err(Refused::Error(error)) => return Err(error),
                Err(Refused::Waits(budget, units)) => (budget, units),
            };
            let permit = timeout_at(
                Instant::from_std(deadline),
                RawBodyPermit::acquire(&budget, units),
            )
            .await
            .map_err(|_| QueryError::ReadTimeout)??;
            held = Some(permit);
        }
    }

    /// A chain answer that names itself once resolved: `resolve` finds its source and says what
    /// identifies the representation (the block that fixes it, or its content while it can
    /// still change) and whether that is settled, which `settle` makes its kind; `build` then
    /// reads the source.
    #[cfg(feature = "full-api")]
    pub async fn respond_resolved<S: 'static, B: Into<Bytes>>(
        &self,
        headers: &HeaderMap,
        content_type: &'static str,
        settle: Settle,
        resolve: impl FnOnce(&Query) -> Result<(S, RepresentationId, bool)>
        + Clone
        + Send
        + 'static,
        build: impl FnOnce(&Query, S) -> Result<B> + Clone + Send + 'static,
    ) -> Response {
        self.respond(headers, self.chain(), move |q| {
            let (source, identity, settled) = resolve(q)?;
            let tag = Etag::representation(identity);
            let answer = Answer::new(tag, move |q| {
                Ok(Content::new(content_type, build(q, source)?))
            });
            Ok(settle(answer, settled))
        })
        .await
    }

    /// An answer the query hands over as JSON with what names it: nothing cheaper does.
    #[cfg(feature = "full-api")]
    pub async fn respond_built<B: AsRef<[u8]> + Send + 'static>(
        &self,
        headers: &HeaderMap,
        gate: Gate<'_>,
        built: impl FnOnce(&Query) -> Result<(B, RepresentationId)> + Clone + Send + 'static,
    ) -> Response {
        self.respond(headers, gate, move |q| {
            let (bytes, identity) = built(q)?;
            Ok(Answer::identified(bytes, identity))
        })
        .await
    }

    /// [`Self::respond_built`] from memory on the caller's thread: only for a small pre-built
    /// answer that reads no disk.
    #[cfg(feature = "full-api")]
    pub fn respond_built_now<B: AsRef<[u8]> + Send + 'static>(
        &self,
        headers: &HeaderMap,
        built: impl FnOnce(&Query) -> Result<(B, RepresentationId)>,
    ) -> Response {
        match self.query.sync(built) {
            Ok((bytes, identity)) => self.respond_now(headers, Answer::identified(bytes, identity)),
            Err(error) => Error::from(error).into_response(),
        }
    }

    /// Answers a read whose tag is known before it runs (made as the server starts, so only a
    /// release changes the bytes and the answer is settled): a request holding the tag gets its
    /// `304` here, on its own thread, where it would otherwise queue for `gate` behind the bodies
    /// being built; any other is built on a worker once admitted.
    pub async fn respond_named(
        &self,
        headers: &HeaderMap,
        gate: Gate<'_>,
        tag: Etag,
        build: impl FnOnce(&Query) -> Result<Content> + Clone + Send + 'static,
    ) -> Response {
        let matches = tag.matches(headers);
        let answer = move || Answer::new(tag, build).settled(true);
        if matches {
            return self.respond_now(headers, answer());
        }
        self.respond(headers, gate, move |_| Ok(answer())).await
    }

    /// Answers from memory on the caller's thread: only for an answer that reads no disk.
    pub fn respond_now(&self, headers: &HeaderMap, answer: Answer) -> Response {
        self.query
            .sync(|q| {
                Asked::new(self, headers)
                    .respond(answer, |build| Ok(build(q)?.into_response(None)))
            })
            .unwrap_or_else(|error: QueryError| Error::from(error).into_response())
    }
}
