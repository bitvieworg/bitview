//! Private state owned exclusively by the update loop.

mod ancestry;
mod pool;
mod read_only;
pub mod tx_entry;

use std::sync::Arc;

pub(crate) use ancestry::{Ancestry, Block};
use bitview_primitives::{FeeRate, Timestamp, Transaction, Txid};
use bitview_api::MempoolInfo;
pub(crate) use pool::{BehindSlot, Pool};
pub use read_only::ReadOnlyState;
pub use tx_entry::TxEntry;

use crate::{
    stores::{
        AddrTracker, OutpointSpends, TxGraveyard, TxStore, Upkeep, cow::CowQueue,
        tx_store::TxRecord,
    },
};

/// The minutes [`State::middles`] goes back: four weeks'.
const MINUTES: usize = 28 * 1_440;

#[derive(Default)]
pub struct State {
    pub info: MempoolInfo,
    pub txs: TxStore,
    pub addrs: AddrTracker,
    pub outpoint_spends: OutpointSpends,
    pub graveyard: TxGraveyard,
    /// The graveyard's writer-only bookkeeping: when each tombstone is due, what vanished while
    /// something can still have displaced it.
    pub upkeep: Upkeep,
    /// The graveyard's confirmed tip and its newest ancestors.
    pub ancestry: Ancestry,
    /// Since when the node's pool is followed without a gap: what came and was mined in one was
    /// never seen.
    pub followed_since: Timestamp,
    /// [`Snapshot::next_middle`], or the least the node took where that was higher, as each minute
    /// first saw it, oldest first: none for one the pool wasn't followed in. Saved with the
    /// graveyard.
    ///
    /// [`Snapshot::next_middle`]: crate::Snapshot::next_middle
    pub middles: CowQueue<(Timestamp, FeeRate)>,
}

impl State {
    /// The pool a clean shutdown saved, back in place behind `graveyard`: each record as an
    /// arrival (owning its outpoints, folded in), its tombstone (a tree's pending head, saved
    /// vanished) exhumed. The first cycle sets it against Core's listing.
    pub fn restored(graveyard: TxGraveyard, pool: Vec<TxRecord>) -> Self {
        let mut state = Self {
            upkeep: Upkeep::of(&graveyard),
            graveyard,
            ..Self::default()
        };
        for TxRecord { tx, entry, .. } in pool {
            state.insert(tx, entry);
        }
        state
    }

    /// A transaction entering the pool: back from its tombstone if it has one, then in every
    /// store derived from it. Pool membership changes only here and in [`Self::remove`]; the
    /// stores' own methods aren't for anything else.
    pub fn insert(&mut self, tx: Arc<Transaction>, entry: TxEntry) {
        self.graveyard.exhume(&entry.txid, &mut self.upkeep);
        let txid = entry.txid;
        self.info.add(entry.vsize, entry.fee);
        self.outpoint_spends.insert_spends(&tx, txid);
        self.txs.insert(tx, entry);
        let record = self.txs.record(&txid).expect("just inserted");
        self.addrs.add(record);
        debug_assert_eq!(self.info.count, self.txs.len());
    }

    /// Adds `middle` to [`Self::middles`], unless this minute has one.
    pub fn mark_middle(&mut self, now: Timestamp, middle: FeeRate) {
        let minute = |time: Timestamp| *time / 60;
        if self.middles.back().is_some_and(|&(last, _)| minute(last) == minute(now)) {
            return;
        }
        self.middles.push_back((now, middle));
        if self.middles.len() > MINUTES {
            self.middles.pop_front();
        }
    }

    /// [`Self::insert`]'s stores undone: the transaction out of every store derived from it, its
    /// record left to the caller (its tombstone).
    pub fn remove(&mut self, txid: &Txid) -> TxRecord {
        let record = self.txs.remove(txid).expect("removed tx is pooled");
        self.info.remove(record.entry.vsize, record.entry.fee);
        self.addrs.remove(&record);
        self.outpoint_spends.remove_spends(&record.tx, *txid);
        debug_assert_eq!(self.info.count, self.txs.len());
        record
    }
}

/// Whether `tx` signals replaceability by its own inputs (BIP125).
pub(crate) fn signals_rbf(tx: &Transaction) -> bool {
    tx.input
        .iter()
        .any(|input| bitcoin::Sequence(input.sequence).is_rbf())
}
