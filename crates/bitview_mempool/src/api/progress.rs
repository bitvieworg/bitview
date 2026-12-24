//! Where a transaction stands and, while it waits, when it should be in a block.

use bitview_api::{LandingMinutes, MempoolPosition, TxBump};
use bitview_error::{Error, Result};
use bitview_primitives::{FeeRate, ONE_HOUR_IN_SEC, Sats, Timestamp, Txid, VSize};

use crate::{PendingView, ReadOnlyState, TxRemoval, snapshot::TxIndex, state::Pool};

/// What the pool knows of a transaction the chain doesn't hold.
pub enum Standing {
    Waiting,
    /// By the last version: what replaced it can have been replaced too.
    Replaced { by: Txid },
    /// Seen leaving with neither a replacement nor a block.
    Dropped,
    Unknown,
}

/// What a waiting transaction can expect.
pub struct Outlook {
    pub position: MempoolPosition,
    pub minutes: Option<LandingMinutes>,
    pub fee: Sats,
    pub vsize: VSize,
    pub bump: Option<TxBump>,
}

impl ReadOnlyState {
    /// `StateUpdating` for one whose fate the pool learns when it follows the reader's blocks: one
    /// they settled or left in limbo, or one mined on a branch the reader doesn't hold.
    pub fn standing(&self, txid: &Txid, view: &PendingView) -> Result<Standing> {
        let pool = self.pool()?.at(view.tip())?;
        if view.in_limbo(txid) || !view.pending(txid) {
            return Err(Error::updating());
        }
        if pool.txs.contains(txid) {
            return Ok(Standing::Waiting);
        }
        let removal = |txid: &Txid| pool.graveyard.get(txid).map(|tombstone| tombstone.removal);
        match removal(txid) {
            Some(TxRemoval::Replaced { mut by, .. }) => {
                while let Some(TxRemoval::Replaced { by: next, .. }) = removal(&by) {
                    by = next;
                }
                Ok(Standing::Replaced { by })
            }
            Some(TxRemoval::Vanished) => Ok(Standing::Dropped),
            Some(TxRemoval::Mined) => Err(Error::updating()),
            None => Ok(Standing::Unknown),
        }
    }

    /// When the node first saw `txid`, replaced ones included: none once it is forgotten.
    pub fn first_seen(&self, txid: &Txid) -> Option<Timestamp> {
        let pool = self.pool().ok()?;
        pool.txs
            .record(txid)
            .or_else(|| pool.graveyard.get(txid).map(|tombstone| &tombstone.record))
            .map(|record| record.entry.first_seen)
    }

    /// None for one that isn't pending in `view`, and when `view` settles anything: a newer block
    /// took part of the line. `lows`: the last week's blocks, each one's time and the low end of
    /// what it took (0 when nobody paid).
    pub fn outlook(
        &self,
        txid: &Txid,
        view: &PendingView,
        lows: &[(Timestamp, FeeRate)],
    ) -> Result<Option<Outlook>> {
        let pool = self.pool()?.at(view.tip())?;
        let Some(seed) = pool.graph.idx_of_txid(txid).filter(|_| view.settles_nothing()) else {
            return Ok(None);
        };
        let (fee, vsize) = pool.graph.fee_and_vsize(seed);
        let position = pool.graph.position(seed);
        let timed = position.block < NEAR && self.followed();
        Ok(Some(Outlook {
            position,
            minutes: timed.then(|| landing(pool, seed, lows)).flatten(),
            fee,
            vsize,
            bump: pool.graph.bump(seed),
        }))
    }
}

/// A time is given for the next three blocks alone: from the fourth on, fewer than eight in ten
/// landed within it (4 to 17 December 2026).
const NEAR: u32 = 3;
/// Room a block has for the line as it is seen (vB): full blocks took 93% of theirs from it, the
/// rest being payments that came later or were never seen.
const ROOM: f64 = 0.93 * 998_000.0;
/// Minutes between two blocks that take from the line: the odd one takes nothing of it.
const INTERVAL: f64 = 10.5;
/// The most dearer payments coming per block, in blocks: a rush doesn't last.
const RUSH: f64 = 0.95;
/// The chances of being in a block by `early`, `likely` and `late`.
const CHANCES: [f64; 3] = [0.05, 0.5, 0.94];
/// The widest answer given, in minutes: past it, blocks as they come say more than we can.
const WIDEST: f64 = 360.0;
/// Minutes looked ahead.
const DAY: usize = 1_440;

/// When `txid` should be in a block. The queue ahead grows as dearer payments come in, at the pace
/// of the last hour, and drops by a block at random times (Gundlach, Stoepker, Kapodistria, Resing
/// 2024). A payment a later block passed over, taking cheaper ones, is ahead of nobody: miners
/// don't take it.
///
/// Of 21,000 payments first seen from 4 to 17 December 2026, 78% were given a time ([`NEAR`] and
/// [`WIDEST`] leave out the rest), and 88% of those were in a block within it. Those days held no
/// jam. In three that were (May and December 2023, April and May 2024), checked against the queue
/// by fee level, 90 to 93% of the next three blocks' were given one, 91 to 93% of them right.
///
/// None until the pool has been followed for an hour, up to now: without what came and was mined in
/// it the pace is too low, and so is the time.
fn landing(pool: &Pool, seed: TxIndex, lows: &[(Timestamp, FeeRate)]) -> Option<LandingMinutes> {
    let an_hour_ago = Timestamp::from(Timestamp::now().saturating_sub(ONE_HOUR_IN_SEC));
    if pool.followed_since > an_hour_ago {
        return None;
    }
    let (_, own_size) = pool.graph.fee_and_vsize(seed);
    let own_rate = pool.graph.chunk_rate(seed);
    // Half of what pays the same.
    let ahead_of_it = |rate: FeeRate, vsize: VSize| match rate.cmp(&own_rate) {
        std::cmp::Ordering::Greater => f64::from(vsize),
        std::cmp::Ordering::Equal => f64::from(vsize) / 2.0,
        std::cmp::Ordering::Less => 0.0,
    };

    // Each block's time, never before an earlier block's, and the least any from it on took.
    let mut latest = Timestamp::ZERO;
    let mut least = Vec::with_capacity(lows.len());
    for &(time, low) in lows {
        latest = latest.max(time);
        if low > FeeRate::ZERO {
            least.push((latest, low));
        }
    }
    for i in (1..least.len()).rev() {
        least[i - 1].1 = least[i - 1].1.min(least[i].1);
    }
    let passed_over = |rate: FeeRate, came: Timestamp| {
        let after = least.partition_point(|&(time, _)| time <= came);
        least.get(after).is_some_and(|&(_, low)| low <= rate)
    };

    let (mut ahead, mut arrived) = (f64::from(own_size) / 2.0, 0.0);
    for (rate, vsize, came) in pool.graph.waiting() {
        let size = ahead_of_it(rate, vsize);
        if size == 0.0 {
            continue;
        }
        if !passed_over(rate, came) {
            ahead += size;
        }
        if came >= an_hour_ago {
            arrived += size;
        }
    }
    for tombstone in pool.graveyard.mined() {
        let entry = &tombstone.record.entry;
        if entry.first_seen >= an_hour_ago {
            arrived += ahead_of_it(tombstone.chunk_rate, entry.vsize);
        }
    }
    minutes(ahead / ROOM, (arrived / ROOM / 60.0).min(RUSH / INTERVAL))
}

/// `ahead`: blocks' worth of room in front of it now. `growth`: what comes in front of it a minute.
/// Stepped minute by minute, exactly.
fn minutes(ahead: f64, growth: f64) -> Option<LandingMinutes> {
    let found = 1.0 / INTERVAL;
    // The chance that `k` blocks came and it still waits.
    let mut waiting = vec![1.0];
    let mut mined = 0.0;
    let mut times = [0.0; 3];
    let mut known = 0;
    for minute in 0..DAY {
        if known > 0 && minute as f64 > times[0] + WIDEST {
            return None;
        }
        let need = ahead + growth * (minute as f64 + 0.5);
        let before = mined;
        waiting.push(0.0);
        for k in (0..waiting.len() - 1).rev() {
            let one_more = waiting[k] * found;
            waiting[k] -= one_more;
            if (k + 1) as f64 >= need {
                mined += one_more;
            } else {
                waiting[k + 1] += one_more;
            }
        }
        while waiting.pop_if(|chance| *chance < 1e-9).is_some() {}
        while mined >= CHANCES[known] {
            times[known] = minute as f64 + (CHANCES[known] - before) / (mined - before);
            known += 1;
            if known == CHANCES.len() {
                let [early, likely, late] = times;
                return (late - early <= WIDEST).then(|| LandingMinutes {
                    early: early.floor() as u32,
                    late: late.ceil() as u32,
                    likely: likely.round() as u32,
                });
            }
        }
    }
    None
}
