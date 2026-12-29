//! Permanent observations of the block this server expected, never reconstructed on reads.

use std::{collections::HashMap, sync::Arc, time::Duration};

use bitview_primitives::{BlockHash, Height, Sats, Timestamp, Txid, Vout, Weight};

use crate::{ReadOnlyMempool, ReadOnlyState};

mod compare;
mod record;
mod store;

pub use record::{Audit, Difference, Expected, Mined, Summary};
pub use store::{AuditReader, AuditStore, ImportedAudit};

/// The oldest observation an audit compares with. The pool is read every second (the driver's
/// `PERIOD`), so an older one means the reads stalled and it no longer shows what miners saw.
const MAX_CAPTURE_AGE: Duration = Duration::from_secs(15);

/// Owned pre-block publication and receipt clocks, retained across the chain update.
pub struct Capture {
    pub(crate) state: Arc<ReadOnlyState>,
    pub age: Duration,
    pub(crate) receipt: Timestamp,
}

impl ReadOnlyMempool {
    /// Pin exactly once at receipt. Reading the observation's time first can only overstate the age
    /// of a publication that races this read. A withheld observation retains its original time.
    pub fn capture_audit(&self) -> Option<Capture> {
        let receipt = Timestamp::now();
        let observed = self.observed.load_full()?;
        let state = self.load();
        state.pool.as_ref()?;
        let age = observed.elapsed();
        (age <= MAX_CAPTURE_AGE).then_some(Capture { state, age, receipt })
    }
}

/// Contiguous indexed non-coinbase rows and the indexed coinbase weight. The production caller
/// constructs this under one chain pin, without calling Core.
pub struct MinedBlock {
    pub hash: BlockHash,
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
    /// The tip the captured pool was read at: it expected the block mined on that one.
    pub fn anchor(&self) -> BlockHash {
        self.state.tip().expect("a capture has a loaded pool")
    }

    /// Whether the captured pool holds `txid`: what left it for a replacement, it lacks.
    pub fn holds(&self, txid: &Txid) -> bool {
        self.state.pool.as_ref().expect("a capture has a pool").txs.contains(txid)
    }

    /// `block` is the one mined on the capture's [anchor](Self::anchor).
    pub fn compare(self, block: &MinedBlock) -> Audit {
        compare::compare(&self, block)
    }
}
