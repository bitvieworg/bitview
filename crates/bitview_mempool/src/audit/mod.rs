//! Permanent observations of the block this server expected, never reconstructed on reads.

use std::{
    collections::HashMap,
    sync::{Arc, atomic::{AtomicU64, Ordering}},
    time::{Duration, Instant},
};

use bitview_primitives::{BlockHash, Height, Sats, Timestamp, Txid, Vout, Weight};

use crate::{ReadOnlyMempool, ReadOnlyState};

mod compare;
mod record;
mod store;

pub use record::{Audit, Difference, Expected, Mined, Summary};
pub use store::{AuditReader, AuditStore, ImportedAudit};

/// A monotonic observation clock, separate from publication time: unchanged successful cycles
/// refresh it, failed cycles do not, and an explicit Core reload revokes it.
pub(crate) struct Observations {
    epoch: Instant,
    stamp: AtomicU64,
}

impl Default for Observations {
    fn default() -> Self {
        Self { epoch: Instant::now(), stamp: AtomicU64::new(0) }
    }
}

impl Observations {
    pub(crate) fn clear(&self) {
        self.stamp.store(0, Ordering::Release);
    }

    pub(crate) fn publish(&self, at: Instant) {
        self.stamp.store(at.duration_since(self.epoch).as_nanos() as u64 + 1, Ordering::Release);
    }

    /// How long before `at` the last one was: none when there is none.
    pub(crate) fn age(&self, at: Instant) -> Option<Duration> {
        let stamp = self.stamp.load(Ordering::Acquire).checked_sub(1)?;
        Some(at.saturating_duration_since(self.epoch + Duration::from_nanos(stamp)))
    }
}

/// The oldest observation an audit compares with. The pool is read every second (the driver's
/// `PERIOD`), so an older one means the reads stalled and it no longer shows what miners saw.
const MAX_CAPTURE_AGE: Duration = Duration::from_secs(15);

/// Owned pre-block publication and receipt clocks, retained across the chain update.
pub struct Capture {
    state: Arc<ReadOnlyState>,
    pub age: Duration,
    receipt: Timestamp,
}

impl ReadOnlyMempool {
    /// Pin exactly once at receipt. Reading the stamp first can only overstate the age of a
    /// publication that races this read. A withheld observation retains its original stamp.
    pub fn capture_audit(&self) -> Option<Capture> {
        self.capture_audit_at(Timestamp::now(), Instant::now())
    }

    fn capture_audit_at(&self, receipt: Timestamp, at: Instant) -> Option<Capture> {
        let age = self.observations.age(at)?;
        let state = self.load();
        state.pool.as_ref()?;
        (age <= MAX_CAPTURE_AGE).then_some(Capture { state, age, receipt })
    }
}

/// Contiguous indexed non-coinbase rows and the indexed coinbase weight. The production caller
/// constructs this under one chain pin, without calling Core.
pub struct MinedBlock {
    pub hash: BlockHash,
    pub parent: BlockHash,
    pub height: Height,
    pub timestamp: Timestamp,
    pub weight: Weight,
    /// Includes coinbase at position zero; its fee is zero.
    pub transactions: Vec<MinedTransaction>,
    /// What the transactions the captured pool lacks (coinbase excluded) spend -> zero-based
    /// position of the spender. Only they can conflict an expected one
    /// ([`crate::Mined::unpooled_spends`] says why).
    pub unpooled_spends: HashMap<(Txid, Vout), u16>,
}

pub struct MinedTransaction {
    pub txid: Txid,
    pub weight: Weight,
    pub fee: Sats,
}

impl Capture {
    fn anchor(&self) -> BlockHash {
        self.state.tip().expect("a capture has a loaded pool")
    }

    /// Whether the captured pool holds `txid`: what left it for a replacement, it lacks.
    pub fn holds(&self, txid: &Txid) -> bool {
        self.state.pool.as_ref().expect("a capture has a pool").txs.contains(txid)
    }

    /// A later chain publication cannot supply a missing or differently anchored capture.
    pub fn compare(self, block: &MinedBlock) -> Option<Audit> {
        (self.anchor() == block.parent).then(|| compare::compare(&self, block))
    }
}
