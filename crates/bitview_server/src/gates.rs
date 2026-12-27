//! Where each kind of read waits before it runs and what bounds its bodies: the one place that
//! hands the server's semaphores to [`AppState::respond`].

use std::sync::Arc;

use tokio::sync::Semaphore;

use crate::AppState;

/// What a read passes before it runs, and before its body is kept in memory.
pub struct Gate<'a> {
    /// Bounds how many resolve and build at once: those of its kind, then, for a long read, those of every kind.
    pub admission: [Option<&'a Arc<Semaphore>>; 2],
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

/// The long reads, of many blocks or transactions. Each kind has a line of its own, so whoever loops on one waits behind
/// itself, not ahead of the others. Together they are four at most: more than one kind can take, so none holds up the
/// rest alone, and few enough for a new block to stay quick (all kinds busy, on an M6: 30% sooner than unbounded).
#[cfg(feature = "full-api")]
#[derive(Default)]
pub struct LongReads {
    pub address_summary: Line,
    pub audit_file: Line,
    pub day_txs: Line,
    pub mining: Line,
    pub old_coins: Line,
    pub utxo_flows: Line,
    every_kind: Line<4>,
}

/// So many reads at once.
#[cfg(feature = "full-api")]
pub struct Line<const PLACES: usize = 2>(Arc<Semaphore>);

#[cfg(feature = "full-api")]
impl<const PLACES: usize> Default for Line<PLACES> {
    fn default() -> Self {
        Self(Arc::new(Semaphore::new(PLACES)))
    }
}

impl<'a> Gate<'a> {
    fn waiting(admission: &'a Arc<Semaphore>, bodies: &Arc<Semaphore>) -> Self {
        Self {
            admission: [Some(admission), None],
            bodies: Bodies::WhenLarge(Arc::clone(bodies)),
        }
    }

    #[cfg(feature = "full-api")]
    fn reserving(admission: &'a Arc<Semaphore>, bodies: &'a Arc<Semaphore>) -> Self {
        Self {
            admission: [Some(admission), None],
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

    /// A long read, in its kind's line, then in the one of every kind.
    #[cfg(feature = "full-api")]
    pub fn long_read(&self, line: impl FnOnce(&LongReads) -> &Line) -> Gate<'_> {
        Gate {
            admission: [&line(&self.long_reads).0, &self.long_reads.every_kind.0].map(Some),
            bodies: Bodies::WhenLarge(Arc::clone(&self.chain_bodies)),
        }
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

    /// Its body is shared by all who ask, so only a large one is counted, once built.
    #[cfg(feature = "full-api")]
    pub fn mempool_queue(&self) -> Gate<'_> {
        Gate::waiting(&self.mempool_query, &self.mempool_queue_bodies)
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
