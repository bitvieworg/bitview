use std::{collections::HashSet, sync::Arc};

use bitview_primitives::Txid;

use crate::{
    Snapshot, TxRemoval,
    minutes::Minutes,
    state::State,
    steps::{
        Confirmed,
        preparer::{PoolDiff, TxAddition},
    },
    stores::Moment,
};

/// Applies a prepared diff to private working state: bury removals, insert additions, tell the buried what the new blocks confirmed, then
/// evict old tombstones. A burial keeps its chunk rate from the previous cycle's graph, or
/// its own fee rate if that graph lacks it. Core lists what is then pooled and `held_back`.
/// `minutes` counts all of it.
pub fn apply(
    state: &mut State,
    prev_snapshot: &Snapshot,
    diff: PoolDiff,
    confirmed: &Confirmed,
    held_back: &HashSet<Txid>,
    minutes: &mut Minutes,
) {
    let revision = state.graveyard.revision();
    let PoolDiff { added, removed } = diff;
    minutes.follow(&state.ancestry, confirmed.path());
    for (txid, reason) in removed {
        bury_one(state, prev_snapshot, &txid, reason, minutes);
    }
    for TxAddition { tx, entry } in added {
        minutes.came(confirmed.disconnected(&entry.txid));
        state.insert(Arc::new(tx), entry);
    }
    let pooled = &state.txs;
    let listed = |txid: &Txid| pooled.contains(txid) || held_back.contains(txid);
    if !confirmed.is_empty() {
        state
            .graveyard
            .confirm(confirmed, listed, &mut state.upkeep);
    }
    state
        .graveyard
        .evict_old(Moment::now(), listed, &mut state.upkeep);
    debug_assert!(
        revision == state.graveyard.revision() || state.graveyard.consistent(&state.upkeep),
        "graveyard invariants"
    );
}

fn bury_one(state: &mut State, prev_snapshot: &Snapshot, txid: &Txid, reason: TxRemoval, minutes: &mut Minutes) {
    let record = state.remove(txid);
    let chunk_rate = prev_snapshot
        .chunk_rate_for(&record.entry.txid)
        .unwrap_or_else(|| record.own_rate());
    minutes.left(&record.entry, chunk_rate, reason);
    state
        .graveyard
        .bury(record, chunk_rate, reason, &mut state.upkeep);
}
