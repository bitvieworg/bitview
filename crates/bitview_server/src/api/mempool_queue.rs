use axum::{
    body::Bytes,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use bitview_api::NumberOrTxid;
use bitview_http::CachePolicy;

use crate::{
    AppState,
    answer::{Answer, Content, JSON},
};

/// The queue's steps since the client's version, or all of it in one when `since` names none held.
pub async fn serve(state: AppState, headers: &HeaderMap, since: String) -> Response {
    state
        .respond(headers, state.mempool_queue(), move |q| {
            let since = q.mempool_queue_since(&since)?;
            let height = since.height();
            Ok(Answer::new(since.tag(), move |_| Ok(Content::new(JSON, Bytes::from_owner(since.json())))).at_height(Some(height)))
        })
        .await
}

/// A payment of the queue's `version`. This process alone hands out that name, so what it answers is true for good; that
/// it has no answer is not.
pub async fn serve_payment(state: AppState, headers: &HeaderMap, version: String, payment: NumberOrTxid) -> Response {
    let mut response = state
        .respond(headers, state.mempool(), move |q| {
            let payment = q.mempool_queue_payment(&version, payment)?;
            let tag = format!("mempool-queue-{version}-{}", payment.number);
            Ok(Answer::json(tag, move |_| Ok(payment)).committed(true))
        })
        .await;
    if response.status() == StatusCode::NOT_FOUND {
        CachePolicy::NoStore.mark(&mut response);
    }
    response
}
