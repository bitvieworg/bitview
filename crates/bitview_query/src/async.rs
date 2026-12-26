use std::{sync::Arc, time::Instant};

use bitview_mempool::ReadOnlyMempool;
use tokio::{
    sync::Semaphore,
    task::spawn_blocking,
    time::{self, Instant as TimeInstant},
};
use vecdb::ReadOnlyClone;

use crate::{Error, FormerSeries, Query, QueryPluginSet, Result};

#[derive(Clone)]
pub struct AsyncQuery(Query);

impl AsyncQuery {
    pub fn read_deadline(&self) -> Instant {
        self.0
            .1
            .unwrap_or_else(|| Instant::now() + Query::READ_TIMEOUT)
    }
    /// Read on a blocking worker within the read deadline, once it holds a permit of each of `admission`, waited for in
    /// that order. Actions use `run`.
    pub async fn read<F, T>(
        &self,
        admission: [Option<&Arc<Semaphore>>; 2],
        f: F,
    ) -> Result<T>
    where
        F: FnOnce(&Query) -> Result<T> + Send + 'static,
        T: Send + 'static,
    {
        let deadline = self.read_deadline();
        let read = async {
            let mut permits = [None, None];
            for (permit, line) in permits.iter_mut().zip(admission) {
                if let Some(line) = line {
                    let taken = Arc::clone(line).acquire_owned().await;
                    *permit = Some(taken.map_err(|_| Error::Internal("query admission closed"))?);
                }
            }
            let query = self.0.with_deadline(deadline);
            spawn_blocking(move || {
                let _permits = permits;
                query.check_deadline()?;
                f(&query)
            })
            .await?
        };
        time::timeout_at(TimeInstant::from_std(deadline), read)
            .await
            .unwrap_or(Err(Error::ReadTimeout))
    }

    pub fn with_deadline(&self, deadline: Instant) -> Self {
        Self(self.0.with_deadline(deadline))
    }
    /// `former_series`: ids of earlier releases, beside the aliases plugins declare (the server's `former_series()`, or
    /// none).
    pub fn build<P>(plugins: &P, mempool: Option<ReadOnlyMempool>, former_series: Vec<FormerSeries>) -> Self
    where
        P: ReadOnlyClone,
        P::ReadOnly: QueryPluginSet + 'static,
    {
        Self(Query::build(plugins, mempool, former_series))
    }

    /// Run one blocking operation. Use this for actions and already-prepared
    /// immutable work; use `read` for deadline-bounded publication-aware queries.
    pub async fn run<F, T>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&Query) -> Result<T> + Send + 'static,
        T: Send + 'static,
    {
        let query = self.0.clone();
        spawn_blocking(move || {
            query.check_deadline()?;
            f(&query)
        })
        .await?
    }

    /// Run `f` on the caller's thread: only for cheap work without I/O.
    pub fn sync<F, T>(&self, f: F) -> T
    where
        F: FnOnce(&Query) -> T,
    {
        f(&self.0)
    }
}
