//! Per-cycle NDJSON emitter. Compares each published pool with the one
//! the previous cycle saw, turning observations into change events.

// Outsiders choose txids: sets of them take std's keyed SipHash.
use std::{
    collections::HashSet,
    io::{self, Write},
    time::Duration,
};

use bitview_error::Result;
use bitview_mempool::{RbfNode, ReadOnlyState};
use bitview_rpc::Client;
use bitview_primitives::{BlockHash, FeeRate, Sats, Txid, VSize};
use bitview_api::{MempoolBlockHash, PreciseRecommendedFees};
use serde::Deserialize;
use serde_json::{from_slice, to_writer};

use crate::event::{Event, LeaveReason, now_secs};

/// The most blocks read back from a new tip for what they mined, as many as the mempool itself
/// reads: more arrive between two emits only after a stall of hours, and what the rest mined then
/// reads vanished.
const MAX_BLOCKS: usize = 24;

/// The previous cycle's observations. Empty on the first cycle, so it emits every available
/// state event (`Tip`, `Block`, `Fees`) and every live tx enters: consumers get a baseline
/// without a special-case "current state" call.
#[derive(Default)]
pub struct Emitter {
    prev_tip: Option<BlockHash>,
    prev_mempool_block_hash: Option<MempoolBlockHash>,
    prev_fees: Option<PreciseRecommendedFees>,
    prev_txids: HashSet<Txid>,
    /// `prev_txids`' hash: an unchanged pool skips rebuilding and diffing the set.
    prev_txids_hash: Option<u64>,
}

/// The pool totals a heartbeat reports, read from the published statistics.
#[derive(Deserialize)]
struct Totals {
    count: usize,
    vsize: VSize,
    total_fee: Sats,
}

impl Emitter {
    /// Writes every event for one published pool and flushes once at the end.
    /// Per-line flushes would cost one syscall per event on busy cycles;
    /// the cycle period (~500ms) is the real "live" granularity. Every read
    /// resolves before the first line is written, and the observations only
    /// advance once all lines are out: a cycle whose reads fail is retried whole
    /// (a failed write ends the stream). A pool not published yet emits nothing.
    pub fn emit<W: Write>(
        &mut self,
        out: &mut W,
        client: &Client,
        state: &ReadOnlyState,
        tick: Duration,
    ) -> Result<()> {
        let Some(tip) = state.tip() else {
            return Ok(());
        };
        let t = now_secs();
        let mut events = Vec::new();
        // An unchanged pool (its txids' hash) has no one entering or leaving: the set isn't rebuilt.
        let txids_hash = state.txids_hash()?;
        let txids: Option<HashSet<Txid>> = if self.prev_txids_hash == Some(txids_hash) {
            None
        } else {
            Some(from_slice::<Vec<Txid>>(&state.txids_json()?)?.into_iter().collect())
        };
        // A new tip first: the leaves it mined follow it. Its blocks back to the last tip are read
        // only when something left, and never past genesis (a reorg on a young regtest chain).
        let mut mined = HashSet::new();
        if self.prev_tip != Some(tip) {
            let height = client.get_block_header_info(&tip)?.height as u32;
            events.push(Event::Tip {
                t,
                hash: tip,
                height: height.into(),
            });
            if let Some(prev_tip) = self.prev_tip
                && let Some(now) = &txids
                && self.prev_txids.difference(now).next().is_some()
            {
                let mut at = tip;
                for _ in 0..MAX_BLOCKS.min(height as usize + 1) {
                    if at == prev_tip {
                        break;
                    }
                    let block = client.get_block_spends(&at)?;
                    mined.extend(block.txids);
                    at = block.prev;
                }
            }
        }
        let (mut added, mut removed) = (0, 0);
        if let Some(now) = &txids {
            let view = state.view_at(&tip)?;
            for txid in now.difference(&self.prev_txids) {
                let Some(published) = state.transaction(txid, &view)? else {
                    continue;
                };
                let fee = published.tx.fee;
                added += 1;
                events.push(Event::Enter {
                    t,
                    txid: *txid,
                    vsize: published.vsize,
                    fee,
                    rate: FeeRate::from((fee, published.vsize)),
                    first_seen: published.first_seen,
                });
            }
            for txid in self.prev_txids.difference(now) {
                let reason = if mined.contains(txid) {
                    LeaveReason::Mined
                } else if let Some(by) = state
                    .rbf_for_tx(txid, &tip)?
                    .root
                    .and_then(|root| replacer(&root, txid))
                {
                    LeaveReason::Replaced { by }
                } else {
                    LeaveReason::Vanished
                };
                removed += 1;
                events.push(Event::Leave {
                    t,
                    txid: *txid,
                    reason,
                });
            }
        }

        let mempool_block_hash = state
            .mempool_block_source(0)
            .ok()
            .flatten()
            .map(|block| block.hash());
        if let Some(hash) = mempool_block_hash
            && self.prev_mempool_block_hash != Some(hash)
            && let Some(block) = state.block_stats()?.first()
        {
            events.push(Event::Block {
                t,
                hash,
                count: block.tx_count,
                vsize: VSize::from(block.total_weight),
                fee: block.total_fee,
            });
        }
        let fees = state.precise_fees().ok();
        if let Some(fees) = &fees
            && self.prev_fees.as_ref() != Some(fees)
        {
            events.push(Event::fees(t, fees));
        }
        let totals: Totals = from_slice(&state.info_json()?.0)?;
        events.push(Event::Cycle {
            t,
            added,
            removed,
            count: totals.count,
            vsize: totals.vsize,
            fee: totals.total_fee,
            tick_ms: tick.as_millis() as u64,
        });

        for event in &events {
            write_line(out, event)?;
        }
        out.flush()?;

        self.prev_tip = Some(tip);
        if mempool_block_hash.is_some() {
            self.prev_mempool_block_hash = mempool_block_hash;
        }
        if fees.is_some() {
            self.prev_fees = fees;
        }
        if let Some(txids) = txids {
            self.prev_txids = txids;
            self.prev_txids_hash = Some(txids_hash);
        }
        Ok(())
    }
}

/// The transaction in `node`'s tree that directly replaced `txid`.
fn replacer(node: &RbfNode, txid: &Txid) -> Option<Txid> {
    if node.replaces.iter().any(|replaced| replaced.txid == *txid) {
        return Some(node.txid);
    }
    node.replaces.iter().find_map(|replaced| replacer(replaced, txid))
}

pub fn write_line<W: Write>(out: &mut W, ev: &Event) -> io::Result<()> {
    to_writer(&mut *out, ev).map_err(io::Error::from)?;
    out.write_all(b"\n")
}
