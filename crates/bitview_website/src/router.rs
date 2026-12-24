use std::sync::Arc;

use axum::{
    Router,
    extract::State,
    http::{HeaderMap, Uri},
    routing::get,
};

use crate::{
    cards,
    handlers::{self, file_handler},
    page_info::{self, Pages, explorer::Place},
    said::Said,
    website,
};

pub(crate) struct Site {
    pub(crate) pages: Pages,
    pub(crate) cdn_purged: bool,
}

/// The site's routes. `cdn_purged` says a CDN in front is purged on every release, so it may keep until then what
/// only a release changes. `cards`, the site's public URL, says a server makes each page's card on demand (at
/// `cards::ROUTE` there): its pages' `og:image` name it there, and `card` answers which addresses have one. `say` tells
/// what one of Explorer's places holds, by its kind and its name there (`block`, `tx` or `address`; a height, a hash...).
pub fn router<S, F>(cdn_purged: bool, cards: Option<&str>, say: S) -> Router
where
    S: Fn(&'static str, String) -> F + Clone + Send + Sync + 'static,
    F: Future<Output = Said> + Send,
{
    if let Some(site) = cards {
        cards::name_at(site);
    }
    let cards = cards.is_some();
    let (decoded, made) = page_info::decode().unwrap_or_else(|error| panic!("Website page info: {error}"));
    website::serve(cards, made);
    let pages =
        Pages::load(decoded, cards).unwrap_or_else(|error| panic!("Website page info: {error}"));
    if cards {
        cards::admit(&pages);
    }
    let site = Site { pages, cdn_purged };
    handlers::check_moved(&site);
    let answer = get(async move |State(site): State<Arc<Site>>, headers: HeaderMap, uri: Uri| {
        let said = match Place::at(uri.path()) {
            // (A block to come is the page's to draw: it changes every second.)
            Some(Place { kind: "mempool-block", .. }) | None => Said::PLAIN,
            Some(Place { kind, id, .. }) => say(kind, id).await,
        };
        file_handler(&site, &headers, &uri, &said)
    });
    Router::new()
        .route("/{*path}", answer.clone())
        .route("/", answer)
        .with_state(Arc::new(site))
}
