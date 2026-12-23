use std::{
    fmt,
    io::ErrorKind,
    mem,
    result::Result as StdResult,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    thread::sleep,
    time::{Duration, Instant},
};

use bitview_error::{Error, Result, RpcError};
use bitview_primitives::Timestamp;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{
    from_str,
    value::{RawValue, to_raw_value},
};
use tracing::{debug, info, warn};

use super::{
    NOW,
    http::{Http, HttpError},
    rpc_call::RpcCall,
    wire::{CallError, Request, Response, in_request_order},
};
use crate::Auth;

/// Retries of a call or batch before it gives up: about 11.6 days at one per second.
const MAX_RETRIES: usize = 1_000_000;
const RETRY_DELAY: Duration = Duration::from_secs(1);
/// How long the node leaves every call unanswered before it counts as silent: a shorter gap is a full
/// queue or a slow call.
const SILENCE: Duration = Duration::from_secs(5);
/// Core's answer to every call while it loads.
const RPC_IN_WARMUP: i32 = -28;

#[derive(Debug)]
pub struct ClientInner {
    http: Http,
    /// The next request's id.
    next_id: AtomicU64,
    /// Whether a call that gets no answer is made again ([`super::Client::insist`]).
    insists: AtomicBool,
    answers: Mutex<Answers>,
}

/// What the node does with what it is asked, whoever asks.
#[derive(Debug, Default)]
struct Answers {
    /// When it was first asked something since its last answer.
    asked: Option<(Timestamp, Instant)>,
    /// Whether the log says it is waited for.
    said: bool,
}

impl Answers {
    /// (Counted from a question, not from the last answer: a server busy computing asks nothing.)
    fn silent_since(&self) -> Option<Timestamp> {
        let (time, asked) = self.asked?;
        (asked.elapsed() >= SILENCE).then_some(time)
    }
}

impl ClientInner {
    pub fn new(url: &str, auth: Auth) -> Result<Self> {
        Ok(Self {
            http: Http::new(url, &auth)?,
            next_id: AtomicU64::new(1),
            insists: AtomicBool::new(false),
            answers: Mutex::default(),
        })
    }

    pub fn insist(&self) {
        self.insists.store(true, Ordering::Relaxed);
    }

    fn request<'a>(&self, method: &'a str, params: &'a RawValue) -> Request<'a> {
        Request {
            method,
            params,
            id: self.next_id.fetch_add(1, Ordering::Relaxed),
            jsonrpc: "2.0",
        }
    }

    /// One call and its answer: on the pool, or, given `once_by`, on a socket of its own for a call
    /// that changes the node (see `Http::post_once`).
    fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        params: &RawValue,
        once_by: Option<Instant>,
    ) -> StdResult<T, CallError> {
        let request = self.request(method, params);
        let response = match once_by {
            None => self.http.post::<Response>(&request)?,
            Some(deadline) => self.http.post_once::<Response>(&request, deadline)?,
        };
        response.answering(&request)
    }

    pub fn call_with_retry<T, P>(&self, method: &str, args: &P) -> Result<T>
    where
        T: for<'de> Deserialize<'de>,
        P: Serialize + ?Sized,
    {
        let raw = to_raw_value(args)?;
        self.retrying(method, || self.call(method, &raw, None))
    }

    /// One call, never retried, given up at `deadline`.
    pub fn call_once<T, P>(&self, method: &str, args: &P, deadline: Instant) -> Result<T>
    where
        T: for<'de> Deserialize<'de>,
        P: Serialize + ?Sized,
    {
        Ok(self.call(method, &to_raw_value(args)?, Some(deadline))?)
    }

    /// One batch round-trip, responses in request order, retried as single calls are (lost
    /// connections, the node's warm-up): every batch only reads. Callers decide batch sizing and
    /// per-item failure semantics.
    fn send_batch<'a>(
        &self,
        label: &str,
        calls: impl IntoIterator<Item = (&'a str, &'a RawValue)>,
    ) -> Result<Vec<Option<Response>>> {
        let requests: Vec<Request> = calls
            .into_iter()
            .map(|(method, params)| self.request(method, params))
            .collect();
        debug_assert!(!requests.is_empty(), "an empty batch asks the node nothing");
        self.retrying(format_args!("batch {label}"), || {
            unless_warming_up(in_request_order(&requests, self.http.post(&requests)?)?)
        })
    }

    fn serialize_args<P: Serialize>(
        batch_args: impl IntoIterator<Item = P>,
    ) -> Result<Vec<Box<RawValue>>> {
        batch_args
            .into_iter()
            .map(|args| to_raw_value(&args).map_err(Error::from))
            .collect()
    }

    /// Send a batch of calls sharing `method`, one set of args per request.
    /// Any failed item fails the whole batch.
    pub fn call_batch<T, P>(
        &self,
        method: &str,
        batch_args: impl IntoIterator<Item = P>,
    ) -> Result<Vec<T>>
    where
        T: for<'de> Deserialize<'de>,
        P: Serialize,
    {
        let params = Self::serialize_args(batch_args)?;
        self.send_batch(method, params.iter().map(|p| (method, &**p)))?
            .into_iter()
            .map(|response| {
                raw_result(response)
                    .and_then(|raw| Ok(from_str(raw.get())?))
                    .map_err(|e| Error::Parse(format!("batch {method} result: {e}")))
            })
            .collect()
    }

    /// Like `call_batch`, but each item's raw result or RPC error (callers match on its code)
    /// comes back on its own; only a failed round trip fails the outer `Result`.
    pub fn call_batch_raw<P: Serialize>(
        &self,
        method: &str,
        batch_args: impl IntoIterator<Item = P>,
    ) -> Result<Vec<Result<Box<RawValue>>>> {
        let params = Self::serialize_args(batch_args)?;
        Ok(self
            .send_batch(method, params.iter().map(|p| (method, &**p)))?
            .into_iter()
            .map(raw_result)
            .collect())
    }

    /// Mixed-method batch: each `(method, args)` pair becomes one request
    /// in a single round-trip. Each result is independently parsed by the
    /// caller using its own `T`. Outer `Result` fails on transport errors;
    /// inner `Result`s fail on per-item RPC errors.
    pub fn call_mixed_batch(&self, calls: &[RpcCall]) -> Result<Vec<Result<Box<RawValue>>>> {
        Ok(self
            .send_batch(
                "mixed",
                calls.iter().map(|call| (call.method, &*call.params)),
            )?
            .into_iter()
            .map(raw_result)
            .collect())
    }

    /// Runs `op` until it answers, one second apart while it fails in a way that can pass
    /// (`is_retriable`); once, as long as the client doesn't insist.
    fn retrying<T>(
        &self,
        label: impl fmt::Display,
        mut op: impl FnMut() -> StdResult<T, CallError>,
    ) -> Result<T> {
        let began = Instant::now();
        let mut alone = false;
        for attempt in 0..=MAX_RETRIES {
            if attempt > 0 {
                debug!("Retrying Bitcoin Core RPC {label} (attempt {attempt}/{MAX_RETRIES})");
                sleep(RETRY_DELAY);
            }
            self.answers.lock().asked.get_or_insert_with(|| (Timestamp::now(), Instant::now()));
            match op() {
                Err(e) if is_retriable(&e) => {
                    if !self.insists.load(Ordering::Relaxed) {
                        return Err(self.unanswered(&e));
                    }
                    // (Twice the silence: a node that stopped has left everyone unanswered by then.)
                    if !self.is_silent(&e) && !alone && began.elapsed() >= 2 * SILENCE {
                        warn!("Bitcoin Core RPC {label} failed: {e}; retrying");
                        alone = true;
                    }
                }
                answer => {
                    self.answered();
                    if alone {
                        info!("Bitcoin Core RPC {label} succeeded after {attempt} retries");
                    }
                    return Ok(answer?);
                }
            }
        }
        warn!("Bitcoin Core RPC {label} failed after {} attempts", MAX_RETRIES + 1);
        Err(retries_exhausted())
    }

    /// Whether the node answers nobody, a call having failed with `error`. What is waited for is then said, once for
    /// all callers until it answers one.
    fn is_silent(&self, error: &CallError) -> bool {
        let mut answers = self.answers.lock();
        if answers.silent_since().is_none() {
            return false;
        }
        if !mem::replace(&mut answers.said, true) {
            drop(answers);
            warn!(target: NOW, "{}", self.unanswered(error));
        }
        true
    }

    /// What is waited for, a call having failed with `error`: a node that isn't at the address, or one that is and
    /// isn't ready.
    fn unanswered(&self, error: &CallError) -> Error {
        let address = self.http.address();
        let said = match error {
            CallError::Http(HttpError::Io(error)) => {
                // (A refused connection says no more than that nothing answers.)
                let why = match error.kind() {
                    ErrorKind::ConnectionRefused => String::new(),
                    _ => format!(" ({error})"),
                };
                format!(
                    "Waiting for Bitcoin Core: nothing answers at {address}{why}. Start it with \"Enable RPC server\" turned on in its app's options, or with server=1 in bitcoin.conf; if it runs elsewhere, set rpcconnect and rpcport"
                )
            }
            CallError::Http(error) => format!("Waiting for Bitcoin Core at {address}: {error}"),
            CallError::Node(RpcError { message, .. }) | CallError::Answer(message) => {
                format!("Waiting for Bitcoin Core at {address}: {message}")
            }
        };
        match error {
            CallError::Http(HttpError::Io(_) | HttpError::Malformed(_)) => Error::NotFound(said),
            _ => Error::NodeNotReady(said),
        }
    }

    fn answered(&self) {
        if mem::take(&mut *self.answers.lock()).said {
            info!(target: NOW, "Bitcoin Core answers again: Bitview goes on");
        }
    }

    pub fn silent_since(&self) -> Option<Timestamp> {
        self.answers.lock().silent_since()
    }
}

/// Moves one batch item's result out of its response: the raw JSON is neither parsed nor copied.
fn raw_result(response: Option<Response>) -> Result<Box<RawValue>> {
    let response = response.ok_or(Error::Internal("Missing response in JSON-RPC batch"))?;
    match response.error {
        Some(error) => Err(Error::Rpc(error)),
        None => Ok(response.result.unwrap_or_else(|| RawValue::NULL.to_owned())),
    }
}

/// A warming-up node answers every item with `RPC_IN_WARMUP`, which then fails the batch, to be
/// retried as a single call is. Items that fail on their own are the caller's to judge (notably
/// stale priority metadata), so one unavailable method keeps the others' answers.
fn unless_warming_up(
    mut responses: Vec<Option<Response>>,
) -> StdResult<Vec<Option<Response>>, CallError> {
    let warming = |response: &Option<Response>| {
        response
            .as_ref()
            .and_then(|response| response.error.as_ref())
            .is_some_and(|error| error.code == RPC_IN_WARMUP)
    };
    if responses.iter().all(warming)
        && let Some(error) = responses
            .first_mut()
            .and_then(|response| response.as_mut()?.error.take())
    {
        return Err(CallError::Node(error));
    }
    Ok(responses)
}

fn retries_exhausted() -> Error {
    Error::Rpc(RpcError {
        code: -1,
        message: "Max retries exceeded".to_string(),
        data: None,
    })
}

/// Lost connections, server errors and the node's warm-up answers. Client errors (401, 403 from
/// `rpcallowip` or `rpcwhitelist`, 404 for a wrong path) don't change on their own, except a
/// proxy's timeout and rate limit (408, 429).
fn is_retriable(error: &CallError) -> bool {
    match error {
        CallError::Node(error) => error.code == RPC_IN_WARMUP,
        CallError::Http(HttpError::Status(408 | 429)) => true,
        CallError::Http(HttpError::Status(code)) => !(400..500).contains(code),
        CallError::Http(HttpError::Malformed(_) | HttpError::Late | HttpError::Io(_)) => true,
        CallError::Http(HttpError::Cookie(_)) | CallError::Answer(_) => false,
    }
}
