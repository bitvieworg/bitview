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
        let timed = position.block < NEAR && self.timed(pool);
        Ok(Some(Outlook {
            position,
            minutes: timed.then(|| landing(pool, seed, lows)).flatten(),
            fee,
            vsize,
            bump: pool.graph.bump(seed),
        }))
    }

    /// Whether the pool has been followed for an hour, up to now: without what came and was mined in
    /// it the pace is too low, and so is any time told.
    pub(super) fn timed(&self, pool: &Pool) -> bool {
        self.followed() && pool.followed_since <= an_hour_ago()
    }
}

/// A time is given for the next three blocks alone: from the fourth on, fewer than eight in ten
/// landed within it (4 to 17 December 2026).
pub(super) const NEAR: u32 = 3;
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
/// So many blocks have passed a payment over, and it is told no time: of those passed over that often
/// or more, under four in ten were in a block within the time they would get (20 November to 16
/// December 2026). From 4 to 20 the rule gains about the same on ordinary days. In a jam most of the
/// line is passed over for hours, then taken: over eight jams, 2023 to 2025, by fee level, 5 takes
/// 17% of the right times away and 29% in the worst, 10 takes 8% and 19%.
const LEFT_OUT: usize = 10;
/// Minutes looked ahead.
const DAY: usize = 1_440;

/// When `txid` should be in a block. The queue ahead grows as dearer payments come in, at the pace
/// of the last hour, and drops by a block at random times (Gundlach, Stoepker, Kapodistria, Resing
/// 2024). A payment a later block passed over, taking cheaper ones, is ahead of nobody: miners
/// don't take it.
///
/// One that [`LEFT_OUT`] blocks passed over is left out itself, for a reason the line doesn't show:
/// no time can be told. Its own age isn't asked, as a child can have lifted it since: the blocks
/// count from when the last of its chunk came.
///
/// Of 21,000 payments first seen from 4 to 17 December 2026, 78% were given a time ([`NEAR`] and
/// [`WIDEST`] leave out the rest), and 88% of those were in a block within it. Of all that waited in
/// the next three blocks, whatever their age, at any hour from 4 to 16 December, 61% were given one,
/// and 79% of those were in a block within it (65% and 76% before [`LEFT_OUT`]; of those that had
/// waited over a day, 71% were given one, and 18% of those were). Those days held no jam. In three
/// that were (May and December 2023, April and May 2024), checked against the queue by fee level, 90
/// to 93% of the next three blocks' were given one when they came, 91 to 93% of them right.
fn landing(pool: &Pool, seed: TxIndex, lows: &[(Timestamp, FeeRate)]) -> Option<LandingMinutes> {
    let (_, own_size) = pool.graph.fee_and_vsize(seed);
    let own_rate = pool.graph.chunk_rate(seed);
    if passed_over(own_rate, pool.graph.chunk_came(seed), lows) >= LEFT_OUT {
        return None;
    }
    let (mut ahead, mut arrived) = (f64::from(own_size) / 2.0, 0.0);
    for (rate, waits, came) in crowd(pool, own_rate, lows) {
        // Half of what pays the same.
        let part = if rate == own_rate { 0.5 } else { 1.0 };
        ahead += waits * part;
        arrived += came * part;
    }
    minutes(ahead, arrived)
}

/// How many blocks passed over what has paid `rate` since `came`: found later, they took payments as
/// cheap.
fn passed_over(rate: FeeRate, came: Timestamp, lows: &[(Timestamp, FeeRate)]) -> usize {
    let since = lows.iter().skip_while(|&&(time, _)| time <= came);
    since.filter(|&&(_, low)| low > FeeRate::ZERO && low <= rate).count()
}

/// What a time is told from, each payment at `least` or more: its rate, the room it takes in the
/// line (none if a block passed it over) and the room it took of what came in the last hour (vB).
pub(super) fn crowd(
    pool: &Pool,
    least: FeeRate,
    lows: &[(Timestamp, FeeRate)],
) -> impl Iterator<Item = (FeeRate, f64, f64)> {
    // Each block's time, never before an earlier block's, and the least any from it on took.
    let mut latest = Timestamp::ZERO;
    let mut took = Vec::with_capacity(lows.len());
    for &(time, low) in lows {
        latest = latest.max(time);
        if low > FeeRate::ZERO {
            took.push((latest, low));
        }
    }
    for i in (1..took.len()).rev() {
        took[i - 1].1 = took[i - 1].1.min(took[i].1);
    }
    let passed_over = move |rate: FeeRate, came: Timestamp| {
        let after = took.partition_point(|&(time, _)| time <= came);
        took.get(after).is_some_and(|&(_, low)| low <= rate)
    };

    let an_hour_ago = an_hour_ago();
    let lately = move |vsize: VSize, came: Timestamp| if came >= an_hour_ago { f64::from(vsize) } else { 0.0 };
    let waiting = pool.graph.waiting().filter(move |&(rate, ..)| rate >= least).map(move |(rate, vsize, came)| {
        let waits = if passed_over(rate, came) { 0.0 } else { f64::from(vsize) };
        (rate, waits, lately(vsize, came))
    });
    let mined = pool.mined_lately(an_hour_ago).iter().filter(move |&&(rate, ..)| rate >= least);
    let mined = mined.map(move |&(rate, vsize, came)| (rate, 0.0, lately(vsize, came)));
    waiting.chain(mined)
}

fn an_hour_ago() -> Timestamp {
    Timestamp::from(Timestamp::now().saturating_sub(ONE_HOUR_IN_SEC))
}

/// `ahead`: the room taken in front of it now, its own included. `arrived`: what came in front of
/// it in the last hour (vB). Stepped minute by minute, exactly.
pub(super) fn minutes(ahead: f64, arrived: f64) -> Option<LandingMinutes> {
    // In blocks, and in blocks a minute.
    let ahead = ahead / ROOM;
    let growth = (arrived / ROOM / 60.0).min(RUSH / INTERVAL);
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
