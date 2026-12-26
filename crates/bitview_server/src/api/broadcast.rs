//! Transaction submission, admitted once the request body has arrived.

use std::time::{Duration, Instant};

use crate::request_state::RequestState;
use axum::response::{IntoResponse, Response};
use bitcoin::policy::MAX_STANDARD_TX_WEIGHT;
use bitview_error::Error as BrkError;
use bitview_primitives::Txid;
use bitview_query::Query;
use tokio::task::spawn_blocking;

use crate::{AppState, Error, error::Result, params::Empty};

// The node takes no transaction over the standard weight, a serialized byte weighs at least one
// unit, and hex doubles them: a larger body could only be refused after buffering it. The bound
// includes surrounding whitespace, which is trimmed before validation.
pub const MAX_BODY_BYTES: usize = MAX_STANDARD_TX_WEIGHT as usize * 2;

// Submissions with the node at once, each on its own node connection.
pub const CAPACITY: usize = 4;

// What the node's wait leaves of the request's time, for its answer to go out before the request's
// own timeout (`request_deadline`) answers in its place.
const ANSWER_MARGIN: Duration = Duration::from_millis(100);

fn validate_hex(body: &str) -> Result<&str> {
    let hex = body.trim();
    if hex.is_empty()
        || !hex.len().is_multiple_of(2)
        || !hex.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(Error::bad_request(
            "transaction body must contain nonempty, even-length hexadecimal",
        ));
    }
    Ok(hex)
}

/// Submits a raw transaction, as hex, to the node: its txid once the node accepts it. Admission
/// is taken here, with the body already read: a client sending it slowly holds no place.
pub async fn submit(state: &AppState, body: &str) -> Result<Txid> {
    let hex = validate_hex(body)?.to_owned();
    // A node still catching up refuses a good payment as the sender's fault: it doesn't have the coins it spends yet.
    state.query.sync(Query::check_present)?;
    let deadline = state.query.read_deadline() - ANSWER_MARGIN;
    if Instant::now() >= deadline {
        return Err(Error::timeout());
    }
    let permit = state.broadcast_requests.clone().try_acquire_owned().map_err(|_| {
        Error::overloaded("transaction not submitted: too many pending submissions")
    })?;
    let node = state.node.clone();
    // The call's socket gives up at the deadline, and its permit with it, before the answer goes
    // out: a submission right after finds the place free.
    let sent = spawn_blocking(move || {
        let _permit = permit;
        node.send_raw_transaction(&hex, deadline)
    })
    .await
    .map_err(BrkError::from)?;
    sent.map_err(|error| match error {
        BrkError::TxRejected(_) => error.into(),
        // Only while the node may hold the submission is its outcome unknown.
        _ if Instant::now() >= deadline => Error::submission_timeout(),
        _ => error.into(),
    })
}

pub async fn serve(
    _: Empty,
    RequestState(state): RequestState,
    body: String,
) -> Result<Response> {
    Ok(submit(&state, &body).await?.to_string().into_response())
}
