use std::sync::Arc;

use aide::{
    axum::{ApiRouter, routing::get_with},
    transform::TransformOperation,
};
use axum::{
    Extension,
    http::{HeaderMap, StatusCode, Uri},
    response::Redirect,
    routing::{any, get},
};
use bitview_api::ErrorCode;
use schemars::{SchemaGenerator, generate::SchemaSettings, transform::ReplacePrefixItems};
use serde_json::Value;

use super::AppState;
use crate::{
    Error, error::changes_hint, extended::TransformResponseExtended, former_names, former_routes, params::Empty,
    request_state::RequestState,
};

#[cfg(feature = "full-api")]
mod addrs;
#[cfg(feature = "full-api")]
mod audits;
#[cfg(feature = "full-api")]
mod blindbit;
#[cfg(feature = "full-api")]
mod blocks;
#[cfg(feature = "full-api")]
pub mod broadcast;
#[cfg(feature = "full-api")]
mod day_txs;
#[cfg(feature = "full-api")]
mod fees;
mod files;
#[cfg(feature = "full-api")]
mod general;
#[cfg(feature = "full-api")]
mod historical_price;
#[cfg(feature = "full-api")]
mod mempool;
#[cfg(feature = "full-api")]
mod mempool_block;
#[cfg(feature = "full-api")]
mod mempool_queue;
#[cfg(feature = "full-api")]
mod mempool_txids;
#[cfg(feature = "full-api")]
pub(crate) mod mining;
#[cfg(feature = "full-api")]
mod old_coins;
mod openapi;
#[cfg(feature = "full-api")]
mod oracle;
#[cfg(feature = "full-api")]
mod patoshi;
mod series;
pub(crate) mod server;
#[cfg(feature = "full-api")]
mod transactions;
#[cfg(feature = "full-api")]
mod urpd;
#[cfg(feature = "full-api")]
mod utxo_set;

pub use openapi::*;

pub trait ApiRoutes {
    fn add_api_routes(self) -> Self;
}

impl ApiRoutes for ApiRouter<AppState> {
    fn add_api_routes(self) -> Self {
        // The document is OpenAPI 3.1, whose schemas are JSON Schema 2020-12: aide's draft-07
        // settings, kept, except that a tuple stays `prefixItems` (draft-07 writes `items: [..]`).
        aide::generate::in_context(|context| {
            context.schema = SchemaGenerator::new(SchemaSettings::draft07().with(|settings| {
                settings.inline_subschemas = false;
                settings.definitions_path = "#/components/schemas/".into();
                settings
                    .transforms
                    .retain(|transform| !transform.is::<ReplacePrefixItems>());
            }));
        });
        let router = server::add_routes(self);
        let router = series::add_routes(router);
        #[cfg(feature = "full-api")]
        let router = urpd::add_routes(router);
        #[cfg(feature = "full-api")]
        let router = [
            series::last_time::add_routes,
            series::ranking::add_routes,
            general::add_routes,
            addrs::add_routes,
            blocks::add_routes,
            patoshi::add_routes,
            audits::add_routes,
            mining::add_routes,
            fees::add_routes,
            mempool::add_routes,
            transactions::add_routes,
            old_coins::add_routes,
            day_txs::add_routes,
            utxo_set::add_routes,
            blindbit::add_routes,
        ]
        .into_iter()
        .fold(router, |router, add| add(router));
        #[cfg(feature = "full-api")]
        let router = oracle::add_routes(router);
        // Where programs look for the document when nobody told them.
        let router = ["/.well-known/openapi.json", "/api/openapi.json", "/api/v1/openapi.json"]
            .into_iter()
            .fold(router, |router, guess| router.route(guess, get(|| async { Redirect::permanent("/openapi.json") })));
        // Any method, as below. (The audit's own route further down says more than the record.)
        let router = (former_names::gone_addresses().into_iter())
            .filter(|(was, _)| was != GONE_AUDIT)
            .fold(router, |router, (was, said)| {
                router.route(&was, any(move || { let said = said.clone(); async { Error::not_found(said) } }))
            });

        router
            .api_route(
                "/openapi.json",
                get_with(
                    async |headers: HeaderMap,
                           _: Empty,
                           RequestState(state): RequestState,
                           Extension(api): Extension<Arc<OpenApiBodies>>| {
                        state.respond_now(&headers, api.full.answer())
                    },
                    |op| {
                        op.id("get_openapi")
                            .tag(tags::SERVER)
                            .summary("OpenAPI specification")
                            .description("Full OpenAPI 3.1 specification for this API. Build tools from this document.")
                            .json_response::<Value>()
                            .not_modified()
                    },
                ),
            )
            .api_route(
                "/api.json",
                get_with(
                    async |headers: HeaderMap,
                           _: Empty,
                           RequestState(state): RequestState,
                           Extension(api): Extension<Arc<OpenApiBodies>>| {
                        state.respond_now(&headers, api.compact.answer())
                    },
                    |op| {
                        op.id("get_api")
                            .tag(tags::SERVER)
                            .summary("Compact API summary")
                            .description(
                                "Compact custom summary of the OpenAPI specification for LLM reading: \
                                 types instead of schemas, `returns` instead of responses, no examples; \
                                 parameters keep their enum, default and bounds. Not valid OpenAPI: \
                                 build tools from `GET /openapi.json`.",
                            )
                            .json_response::<Value>()
                            .not_modified()
                    },
                ),
            )
            // Any method, as below. Its caller, v2026.12's `bitviewd-sync`, reads a 404 as an audit it can skip.
            .route(
                GONE_AUDIT,
                any(|| async {
                    Error::new(
                        StatusCode::GONE,
                        ErrorCode::NotFound,
                        "Block audits are text files now: GET /api/server/audits/{start}, 100 blocks each. Stop \
                         running bitviewd-sync: bitviewd's README says what replaces it",
                    )
                }),
            )
            .route(files::ROUTE, any(files::get))
            // Any method: a removed endpoint's caller learns what replaced it whatever it sends (a real
            // endpoint's wrong method is its own route's 405).
            .route(
                "/api/{*path}",
                any(unknown),
            )
            // Documented once for every operation instead of per route.
            .with_path_items(|mut item| {
                let path = item.inner_mut();
                for operation in [&mut path.get, &mut path.post].into_iter().flatten() {
                    let _ = TransformOperation::new(operation).universal_errors();
                }
                item
            })
    }
}

const GONE_AUDIT: &str = "/api/server/audit/{hash}";

async fn unknown(uri: Uri, RequestState(state): RequestState) -> Error {
    let Some(address) = former_routes::instead(&uri) else {
        return Error::not_found(unknown_endpoint());
    };
    // (A list of series whose own names are gone too would only be refused at the address offered.)
    Error::not_found(match series::refused_bulk(&state, &address) {
        None => format!("This URL is gone. Ask `{address}` instead; its answer may be shaped differently."),
        Some(series) => {
            format!("This URL is gone: `/api/series/bulk` answers several series, in another form. Of those asked for:\n{series}")
        }
    })
}

/// What the 404 of a URL no route answers says.
fn unknown_endpoint() -> String {
    format!("Unknown API endpoint, see /api. {}", changes_hint(None))
}
