//! Where each kind of read waits before it runs and what bounds its bodies: the one place that
//! hands the server's semaphores to [`AppState::respond`].

use std::sync::Arc;

use tokio::sync::Semaphore;

use crate::AppState;

/// What a read passes before it runs, and before its body is kept in memory.
pub struct Gate<'a> {
    /// Bounds how many resolve and build at once.
    pub admission: &'a Arc<Semaphore>,
    pub bodies: Bodies,
}

/// What bounds the bodies of 256 KiB and more a route holds until they are sent.
pub enum Bodies {
    #[cfg(feature = "full-api")]
    Unbounded,
    /// A budget shared with small bodies, which need none: a body takes its permit once built
    /// and found large. One that finds too little free is built twice, which is rare: at least
    /// eight large bodies are being sent then.
    WhenLarge(Arc<Semaphore>),
    /// A budget the route has to itself, its bodies being large: the permit is taken before the
    /// answer's `build` runs. What its `resolve` reads or builds to name it comes before that.
    #[cfg_attr(
        not(feature = "full-api"),
        allow(dead_code, reason = "only routes of the full API reserve")
    )]
    Reserved(Arc<Semaphore>),
}

impl<'a> Gate<'a> {
    fn waiting(admission: &'a Arc<Semaphore>, bodies: &Arc<Semaphore>) -> Self {
        Self {
            admission,
            bodies: Bodies::WhenLarge(Arc::clone(bodies)),
        }
    }

    #[cfg(feature = "full-api")]
    fn reserving(admission: &'a Arc<Semaphore>, bodies: &'a Arc<Semaphore>) -> Self {
        Self {
            admission,
            bodies: Bodies::Reserved(Arc::clone(bodies)),
        }
    }

    /// The same wait for an answer that sends no body (`HEAD`).
    #[cfg(feature = "full-api")]
    pub fn without_bodies(self) -> Self {
        Self {
            bodies: Bodies::Unbounded,
            ..self
        }
    }
}

impl AppState {
    /// Chain reads (tip, blocks, transactions, addresses).
    pub fn chain(&self) -> Gate<'_> {
        Gate::waiting(&self.chain_query, &self.chain_bodies)
    }

    /// Reads across the whole history: the mining statistics, an address's summary.
    #[cfg(feature = "full-api")]
    pub fn history(&self) -> Gate<'_> {
        Gate::waiting(&self.history_query, &self.chain_bodies)
    }

    /// Oracle reads (histograms and payments at a height).
    #[cfg(feature = "full-api")]
    pub fn oracle(&self) -> Gate<'_> {
        Gate::waiting(&self.oracle_replays, &self.chain_bodies)
    }

    pub fn series_data(&self) -> Gate<'_> {
        Gate::waiting(&self.series_bodies.data_query, &self.series_bodies.bodies)
    }

    pub fn series_compute(&self) -> Gate<'_> {
        Gate::waiting(
            &self.series_bodies.compute_query,
            &self.series_bodies.bodies,
        )
    }

    /// Rankings, which can read every block's value, more than a formula may: one at a time, so that however many are
    /// asked they hold one core and no other answer's turn.
    #[cfg(feature = "full-api")]
    pub fn series_ranking(&self) -> Gate<'_> {
        Gate::waiting(&self.series_bodies.ranking_query, &self.series_bodies.bodies)
    }

    pub fn series_search(&self) -> Gate<'_> {
        Gate::waiting(&self.series_bodies.search_query, &self.series_bodies.bodies)
    }

    #[cfg(feature = "full-api")]
    pub fn raw_block(&self) -> Gate<'_> {
        Gate::reserving(&self.chain_query, &self.raw_block_bodies)
    }

    /// Mempool answers built on a worker (replacements, the block template, and
    /// `/api/v1/transaction-times`): admitted apart from chain reads, and one grown large shares
    /// the chain's body budget: it is a body the pool shares, never a request's own copy.
    #[cfg(feature = "full-api")]
    pub fn mempool(&self) -> Gate<'_> {
        Gate::waiting(&self.mempool_query, &self.chain_bodies)
    }

    /// The mempool's large answers, with a budget each.
    #[cfg(feature = "full-api")]
    pub fn mempool_txids(&self) -> Gate<'_> {
        Gate::reserving(&self.mempool_query, &self.mempool_txid_bodies)
    }

    #[cfg(feature = "full-api")]
    pub fn mempool_block(&self) -> Gate<'_> {
        Gate::reserving(&self.mempool_query, &self.mempool_block_bodies)
    }

    #[cfg(feature = "full-api")]
    pub fn mempool_block_diff(&self) -> Gate<'_> {
        Gate::reserving(&self.mempool_query, &self.mempool_block_diff_bodies)
    }

    #[cfg(feature = "full-api")]
    pub fn utxo_set(&self) -> Gate<'_> {
        Gate::reserving(&self.utxo_set_query, &self.utxo_set_bodies)
    }

    #[cfg(feature = "full-api")]
    pub fn urpd(&self) -> Gate<'_> {
        Gate::reserving(&self.urpd_query, &self.urpd_bodies)
    }
}
