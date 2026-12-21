use axum::{body::Bytes, http::HeaderMap, response::Response};
use bitview_query::RepresentationId;
use bitview_primitives::Timestamp;
use serde_json::to_vec;

use crate::{
    AppState,
    answer::{Answer, Content, JSON},
    etag::Etag,
};

pub async fn serve(state: AppState, headers: &HeaderMap, timestamp: Option<Timestamp>) -> Response {
    state
        .respond(headers, state.historical_price(), move |query| {
            let source = query.resolve_historical_price()?;
            let (price, settled) = source.get(timestamp)?;
            let bytes = Bytes::from(to_vec(&price)?);
            let identity = RepresentationId::content(&bytes);
            let tag = Etag::representation(identity);
            Ok(Answer::ready(tag, Content::new(JSON, bytes)).settled(settled))
        })
        .await
}
