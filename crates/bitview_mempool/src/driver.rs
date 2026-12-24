//! The sole update owner prepares data privately and publishes once per cycle.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use bitview_error::{Error, Result};
use bitview_rpc::MempoolObservation;
use bitview_primitives::{BlockHash, Timestamp, TxOut, Txid, Vout};
use tracing::{error, info, warn};

use crate::{
    Mempool, TipFacts, TxRemoval,
    steps::{
        Confirmed, applier,
        preparer::{self, Listing},
        prevouts,
    },
};

const PERIOD: Duration = Duration::from_millis(1000);
/// Bound the cycles waiting for a block Core cannot return.
const MAX_UNREAD_CYCLES: u8 = 10;
/// Seconds between two observations past which the pool isn't followed without a gap, a restart
/// between them or not. What a shorter one misses is at most a twelfth of an hour's arrivals.
pub(crate) const GAP: u32 = 300;

impl Mempool {
    /// Drive one update per second. Overrunning cycles resume immediately.
    /// The exclusive writer borrow prevents concurrent drivers or manual ticks.
    ///
    /// A pool is published only at the tip the chain has published (`published_tip`), so readers
    /// pair it with their chain view; when the chain publishes a tip and wakes the driver
    /// ([`Self::chain_waker`]), the last cycle's observation at that tip goes out at once, or a
    /// cycle starts at once for a pool behind it. `tip_facts`: what the chain says of a tip it
    /// published, for the next block's template.
    pub fn start_with<F>(
        &mut self,
        resolver: F,
        published_tip: impl Fn() -> BlockHash,
        tip_facts: impl Fn(&BlockHash) -> Option<TipFacts>,
    ) where
        F: Fn(&[(Txid, Vout)]) -> HashMap<(Txid, Vout), TxOut> + Send,
    {
        #[cfg(debug_assertions)]
        {
            self.checker = Some(crate::template::Checker::spawn(self.client.clone()));
        }
        let gate = || Some(published_tip());
        let loading = Instant::now();
        loop {
            let started = Instant::now();
            let loaded = self.read_only.load().tip().is_some();
            // The chain caught up with a withheld observation: out at once, no cycle needed.
            if let Some(tip) = self.withheld.take_if(|tip| gate() == Some(*tip)) {
                self.publish_observation(tip, &tip_facts);
            } else {
                match self.tick_with(&resolver, gate, &tip_facts) {
                    // A block arrived mid-fetch, or a newly missed transaction held the cycle
                    // back: the next cycle observes again.
                    Ok(()) | Err(Error::StateUpdating(_)) => {}
                    Err(e) => error!("mempool update failed: {e}"),
                }
            }
            // Never while an observation waits for the chain.
            if self.withheld.is_none() {
                let served = self.read_only.load();
                self.minutes.record(&self.state, self.rebuilder.snapshot(), served.snapshot(), &self.client);
            }
            if !loaded && let Some(pool) = &self.read_only.load().pool {
                info!(
                    "Loaded mempool ({} transactions) in {:?}",
                    pool.info.count,
                    loading.elapsed()
                );
            }
            while let Some(rest) = PERIOD.checked_sub(started.elapsed()) {
                if self.chain.wait(rest) && self.read_only.load().tip() != Some(published_tip()) {
                    break;
                }
            }
        }
    }

    /// One update published at the node's tip, for drivers without a chain to follow.
    /// `StateUpdating` when it published nothing: the tip moved mid-cycle (a block arrived, or
    /// couldn't be read back), a newly missed transaction held the cycle back, or the node is
    /// reloading its mempool.
    pub fn tick(&mut self) -> Result<()> {
        self.tick_with(
            prevouts::rpc_resolver(self.client.clone()),
            || None,
            |_| None,
        )
    }

    /// Resolve confirmed parents with `resolver`; mempool parents are filled
    /// internally. Failed observations leave the public state intact. A cycle whose tip moved at
    /// its end publishes nothing (`StateUpdating`), and the next one builds on it.
    fn tick_with<F>(
        &mut self,
        resolver: F,
        gate: impl Fn() -> Option<BlockHash>,
        tip_facts: impl Fn(&BlockHash) -> Option<TipFacts>,
    ) -> Result<()>
    where
        F: Fn(&[(Txid, Vout)]) -> HashMap<(Txid, Vout), TxOut>,
    {
        let MempoolObservation {
            state: rpc,
            modified_fees,
        } = self
            .client
            .fetch_mempool_state(&self.rebuilder.snapshot().modified_fees)?;
        if !rpc.loaded {
            self.read_only.observations.clear();
            self.observed_at = None;
            return Err(Error::updating());
        }
        let tip = rpc.tip_hash;
        self.minutes.look(Timestamp::now(), tip);
        let pooled = self.state.txs.len();
        let Listing { unpooled, departed } = Listing::of(&self.state.txs, rpc.live_txids);
        let listed = pooled - departed.len() + unpooled.len();
        if !self.fetched.is_empty() {
            let unpooled_set: HashSet<&Txid> = unpooled.iter().collect();
            self.fetched.retain(|txid, _| unpooled_set.contains(txid));
        }
        let confirmed = self.confirmed(tip)?;
        let requested: Vec<_> = unpooled
            .into_iter()
            .filter(|txid| !self.fetched.contains_key(txid))
            .collect();
        self.client.fetch_new_pool_data(&requested, |entry, body| {
            self.fetched.insert(entry.txid, (entry, body));
        })?;
        // Core reads the tip before its listing. Check it again before applying that listing.
        if self.client.get_best_block_hash()? != tip {
            return Err(Error::updating());
        }
        let missed: Vec<_> = requested
            .into_iter()
            .filter(|txid| !self.fetched.contains_key(txid))
            .collect();
        self.hold_back_for(&missed)?;

        let omitted = self.omit_missed(&missed);
        let new = self
            .fetched
            .extract_if(|txid, _| omitted.is_empty() || !omitted.contains(txid))
            .map(|(_, pair)| pair);
        let diff = preparer::prepare(&departed, new, &confirmed, &self.state);
        // This cycle supersedes what an earlier one withheld.
        self.withheld = None;
        if !diff.removed.is_empty() && self.rebuilder.snapshot().ensure_projection().is_err() {
            // A shutdown save restores transaction records; rebuild their chunks before burying them.
            self.rebuilder
                .tick(&self.state, rpc.min_fee, rpc.incremental_fee, &modified_fees);
        }
        // Half the pool gone for no reason: the node started over without it.
        let vanished = |(_, why): &&(_, _)| matches!(why, TxRemoval::Vanished);
        if 2 * diff.removed.iter().filter(vanished).count() > pooled {
            self.state.followed_since = Timestamp::now();
        }
        let state = &mut self.state;
        let snapshot = self.rebuilder.snapshot();
        applier::apply(state, snapshot, diff, &confirmed, &omitted, &mut self.minutes);
        debug_assert_eq!(
            state.txs.len() + omitted.len(),
            listed,
            "the pool is Core's listing less what is held back"
        );
        state.graveyard.set_confirmed_tip(tip, &mut state.upkeep);
        state.ancestry.follow(tip, confirmed.path());
        self.unread_cycles = 0;
        prevouts::fill(state, resolver);
        let coherent = self.client.get_best_block_hash().ok() == Some(tip);
        let observed_at = Instant::now();
        self.rebuilder
            .tick(&self.state, rpc.min_fee, rpc.incremental_fee, &modified_fees);
        if coherent {
            self.observed_at = Some(observed_at);
            let now = Timestamp::now();
            if now.saturating_sub(*self.observed_time) > GAP {
                self.state.followed_since = now;
            }
            self.observed_time = now;
            if gate().is_none_or(|published| published == tip) {
                self.publish_observation(tip, tip_facts);
            } else {
                self.withheld = Some(tip);
            }
        }
        self.minutes.looked(&self.state.txs, self.rebuilder.snapshot(), coherent);
        if coherent {
            Ok(())
        } else {
            Err(Error::updating())
        }
    }

    fn confirmed(&mut self, tip: BlockHash) -> Result<Confirmed> {
        let confirmed = Confirmed::since(&self.client, tip, self.state.graveyard.confirmed_tip());
        if let Some(error) = &confirmed.error {
            self.unread_cycles = self.unread_cycles.saturating_add(1);
            if self.unread_cycles == 1 {
                warn!(%error, "mempool: retrying unreadable blocks");
            }
            if self.unread_cycles < MAX_UNREAD_CYCLES {
                return Err(Error::updating());
            }
            if self.unread_cycles == MAX_UNREAD_CYCLES {
                warn!(%error, "mempool: continuing after ten cycles with unreadable blocks");
            }
        } else {
            self.unread_cycles = 0;
        }
        Ok(confirmed)
    }

    /// Records this cycle's `missed` (listed, without a matching entry and body) and holds its
    /// publication back (`StateUpdating`) for a newly missed one, so a replacement chain caught
    /// mid-fetch (A→B→C) settles on the next listing; never two cycles in a row, so neither a
    /// transaction that never pairs nor churn holds publication back longer. Item failures are
    /// logged at debug as they come (Core's -5, gone since the listing, is no failure).
    /// One missed in two deciding cycles in a row is logged once, however long it stays missed.
    fn hold_back_for(&mut self, missed: &[Txid]) -> Result<()> {
        let last = std::mem::take(&mut self.missed);
        let mut new = false;
        let mut again = Vec::new();
        for txid in missed {
            let logged = match last.get(txid) {
                None => {
                    new = true;
                    false
                }
                Some(&logged) => {
                    if !logged {
                        again.push(*txid);
                    }
                    true
                }
            };
            self.missed.insert(*txid, logged);
        }
        if let Some(first) = again.first() {
            warn!(
                txid = %first,
                count = again.len(),
                "mempool: listed transactions missed twice in a row are left out, with their descendants, until they pair"
            );
        }
        self.held_back = new && !self.held_back;
        if self.held_back {
            Err(Error::updating())
        } else {
            Ok(())
        }
    }

    /// This cycle's misses and their descendants, to leave out of it. Only held pairs are
    /// walked: a pooled transaction is already published and stays, whatever its parent; a held
    /// child of a miss waits with its pair, to enter once the parent pairs.
    fn omit_missed(&self, missed: &[Txid]) -> HashSet<Txid> {
        let mut omitted = HashSet::new();
        if missed.is_empty() {
            return omitted;
        }
        let mut children: HashMap<Txid, Vec<Txid>> = HashMap::new();
        for (txid, (_, tx)) in &self.fetched {
            for input in &tx.input {
                children
                    .entry(Txid::from(input.previous_output.txid))
                    .or_default()
                    .push(*txid);
            }
        }
        let mut stack = missed.to_vec();
        while let Some(txid) = stack.pop() {
            if omitted.insert(txid) {
                stack.extend(children.remove(&txid).into_iter().flatten());
            }
        }
        omitted
    }

    /// Publishes membership and projection together, with what block 0's template takes from
    /// `tip_facts`; the template is built when first asked for. Debug builds ask at once: Core
    /// checks each on a thread of its own, publication never waiting on it.
    fn publish_observation(
        &mut self,
        tip: BlockHash,
        tip_facts: impl FnOnce(&BlockHash) -> Option<TipFacts>,
    ) {
        let previous = self.read_only.load();
        let snapshot = self.rebuilder.snapshot().clone();
        if let Some(next) = previous.updated(&self.state, tip, snapshot, tip_facts) {
            // A run that dies later leaves no save, never the last run's to believe. A stop waits
            // for both steps, then saves this run's.
            let last_save = self.last_save.take();
            let _guard = last_save.as_ref().map(|(_, exit)| exit.lock());
            self.read_only.current.store(Arc::new(next));
            if let Some((file, _)) = &last_save {
                file.remove();
            }
        }
        if let Some(at) = self.observed_at {
            self.read_only.observations.publish(at);
        }
        #[cfg(debug_assertions)]
        if let Some(checker) = &self.checker
            && let Some(template) = self.read_only.load().template()
        {
            checker.check(template.clone());
        }
    }
}
