use std::sync::Arc;

use axum::{Router, routing::get};

use crate::{
    cards,
    handlers::{self, file_handler},
    page_info::{self, Pages},
    website,
};

pub(crate) struct Site {
    pub(crate) pages: Pages,
    pub(crate) cdn_purged: bool,
}

/// The site's routes. `cdn_purged` says a CDN in front is purged on every release, so it may keep until then what
/// only a release changes. `cards`, the site's public URL, says a server makes each page's card on demand (at
/// `cards::ROUTE` there): its pages' `og:image` name it there, and `card` answers which addresses have one.
pub fn router(cdn_purged: bool, cards: Option<&str>) -> Router {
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
    Router::new()
        .route("/{*path}", get(file_handler))
        .route("/", get(file_handler))
        .with_state(Arc::new(site))
}
