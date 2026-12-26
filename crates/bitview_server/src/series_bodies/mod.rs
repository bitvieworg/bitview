use std::{
    collections::BTreeMap,
    hash::{Hash, Hasher},
    path::Path,
    sync::Arc,
    thread::available_parallelism,
};

use bitview_error::IoAt;
use bitview_query::{Query, Result, Series};
use bitview_api::{PageSize, SeriesInfo, SeriesListQuery};
use bitview_primitives::TagHasher;
use serde_json::to_vec;
use tokio::sync::Semaphore;

use crate::{etag::Etag, prepared_json::PreparedJson, raw_body::RawBodyPermit};

pub struct SeriesBodies {
    pub catalog: PreparedJson,
    pub count: PreparedJson,
    /// The Catalog page's front, and each sheet by its name in lower case.
    pub front: PreparedJson,
    pub sheets: BTreeMap<String, PreparedJson>,
    pub indexes: PreparedJson,
    pub list: Etag,
    pub info: Etag,
    pub search_query: Arc<Semaphore>,
    pub data_query: Arc<Semaphore>,
    /// Formulas apart from series reads: distinct formulas miss the CDN's cache, so a flood of
    /// them slows only formulas. Two at once, each one core, like the share cards.
    pub compute_query: Arc<Semaphore>,
    /// Rankings: see [`AppState::series_ranking`](crate::AppState::series_ranking).
    #[cfg(feature = "full-api")]
    pub ranking_query: Arc<Semaphore>,
    /// Series, formula and search bodies: taken by the large ones only, once built. (The catalog is
    /// one copy all its readers share: it takes none.)
    pub bodies: Arc<Semaphore>,
}

impl SeriesBodies {
    /// `data_path` holds the catalog's bytes.
    pub fn new(query: &Query, data_path: &Path) -> Result<Self> {
        let query_capacity = available_parallelism().map_or(1, |count| count.get());
        let catalog = PreparedJson::new(query.series_catalog()).on_disk(data_path).at(data_path)?;
        Ok(Self {
            catalog,
            count: PreparedJson::new(query.series_count()),
            front: PreparedJson::new(query.registry().front()),
            sheets: (query.registry().sheets().iter())
                .map(|sheet| (sheet.name.to_lowercase(), PreparedJson::new(sheet)))
                .collect(),
            indexes: PreparedJson::new(query.indexes()),
            list: list_tag(query.registry().series_names()),
            info: info_tag(query.registry().series_names().iter().map(|&name| {
                (
                    name,
                    query
                        .series(&name.into())
                        .map(Series::info)
                        .expect("registered series info"),
                )
            })),
            search_query: Arc::new(Semaphore::new(query_capacity)),
            data_query: Arc::new(Semaphore::new(query_capacity)),
            compute_query: Arc::new(Semaphore::new(2)),
            #[cfg(feature = "full-api")]
            ranking_query: Arc::new(Semaphore::new(1)),
            bodies: Arc::new(Semaphore::new(RawBodyPermit::BODY_UNITS)),
        })
    }
}

/// URI-scoped metadata revision.
fn info_tag<'a>(entries: impl IntoIterator<Item = (&'a str, SeriesInfo)>) -> Etag {
    let mut hasher = TagHasher::default();
    for (name, info) in entries {
        name.hash(&mut hasher);
        to_vec(&info).expect("serializable series info").hash(&mut hasher);
    }
    format!("info-{:x}", hasher.finish()).into()
}

/// URI-scoped revision, not an assertion that different pages have equal bodies.
fn list_tag(names: &[&str]) -> Etag {
    let mut hasher = TagHasher::default();
    names.hash(&mut hasher);
    format!(
        "list-{}-{}-{:x}",
        *SeriesListQuery::DEFAULT_PER_PAGE,
        <PageSize>::MAX,
        hasher.finish(),
    )
    .into()
}
