//! A waiting transaction's place in the line the projected blocks take, what a new version of it
//! would have to pay, and the place each fee rate gets: all walked per request, a publication
//! keeping only the order and, side by side, what the walks read.

use std::cmp::Reverse;

use bitview_api::{MempoolPosition, RateNow, TxBump};
use bitview_primitives::{FeeRate, Sats, Timestamp, VSize, Weight, Weight32};
use rustc_hash::FxHashMap;

use super::{Snapshot, TxIndex, partition::MAX_WEIGHT};

/// How far from the front a price for the next block aims: 0.3 of a block. Dearer payments keep
/// coming until the block is found: of those first seen this far, about 7 in 10 were in the next
/// one, at 0.9 of a block 1 in 4 (4 to 17 December 2026).
const FORWARD: Weight = Weight::new(1_197_600);
/// The least the line grows from one of [`Snapshot::rates`] to the next: a twentieth of a block.
const STEP: Weight = Weight::new(199_600);

impl Snapshot {
    pub(crate) fn chunk_rate(&self, seed: TxIndex) -> FeeRate {
        self.txs[seed.as_usize()].chunk_rate
    }

    /// When the last of the seed's chunk came: what the chunk pays was offered from then on.
    pub(crate) fn chunk_came(&self, seed: TxIndex) -> Timestamp {
        let members = self.chunks.members(self.chunk_of[seed.as_usize()] as usize);
        members.iter().map(|m| self.txs[m.as_usize()].first_seen).max().expect("a chunk has members")
    }

    /// The transactions of projected block `block` with their chunks' rates; none past the projection.
    pub(crate) fn block(&self, block: usize) -> impl Iterator<Item = (TxIndex, FeeRate)> {
        self.line.get(block).into_iter().flatten().map(|&index| (index, self.chunk_rate(index)))
    }

    /// Each waiting transaction's chunk rate, its size and when it came.
    pub(crate) fn waiting(&self) -> impl Iterator<Item = (FeeRate, VSize, Timestamp)> {
        self.waiting.iter().map(|tx| (tx.rate, tx.vsize, tx.came))
    }

    /// Each waiting transaction's chunk rate and its weight.
    pub(crate) fn waiting_weights(&self) -> impl Iterator<Item = (FeeRate, Weight32)> {
        self.waiting.iter().map(|tx| (tx.rate, tx.weight))
    }

    /// What a transaction pays and its size.
    pub(crate) fn fee_and_vsize(&self, seed: TxIndex) -> (Sats, VSize) {
        let tx = &self.txs[seed.as_usize()];
        (tx.fee, tx.vsize)
    }

    /// What the line holds ahead of the seed's chunk. In a last block holding more than one, the
    /// room ahead counts as blocks; in any other it is less than one.
    pub(crate) fn position(&self, seed: TxIndex) -> MempoolPosition {
        let (block, at) = self
            .line
            .iter()
            .enumerate()
            .find_map(|(block, line)| Some((block, line.iter().position(|&m| m == seed)?)))
            .expect("every transaction is in a projected block");
        let chunk = |m: TxIndex| self.chunk_of[m.as_usize()];
        let line = &self.line[block];
        let ahead = line[..at]
            .iter()
            .rposition(|&m| chunk(m) != chunk(seed))
            .map_or(0, |last| last + 1);
        let weight: Weight = line[..ahead]
            .iter()
            .map(|m| self.txs[m.as_usize()].weight)
            .sum();
        let before = &self.block_stats[..block];
        let weight = before.iter().map(|b| b.total_weight).sum::<Weight>() + weight;
        MempoolPosition {
            block: self.block_behind(weight),
            vsize_ahead: VSize::from(weight),
            count_ahead: before.iter().map(|b| b.tx_count).sum::<u32>() + ahead as u32,
        }
    }

    /// The projected block that what comes behind `ahead` of the line stands in.
    fn block_behind(&self, mut ahead: Weight) -> u32 {
        let (_, whole) = self.block_stats.split_last().expect("block 0 is always projected");
        let mut block = 0;
        for stats in whole {
            if ahead < stats.total_weight {
                return block;
            }
            ahead -= stats.total_weight;
            block += 1;
        }
        block + (u64::from(ahead) / u64::from(MAX_WEIGHT)) as u32
    }

    /// The place each fee rate gets, behind all who pay it or more, the dearest first and no
    /// `minutes` yet. The next rate told is where the line has grown by [`STEP`], or by a quarter
    /// where that is more; one that alone takes as much has the rate just above it told too. So
    /// what a rate between two gets is never worse than the cheaper one's, and better by less than
    /// that step. The last is the least the node takes.
    pub(crate) fn rates(&self) -> Vec<RateNow> {
        // (Some hundreds of rates, of tens of thousands of payments: summed, then sorted.)
        let mut paid = FxHashMap::<u64, (Weight, u32)>::default();
        for tx in self.waiting.iter().filter(|tx| tx.rate >= self.min_fee) {
            let (weight, count) = paid.entry(tx.rate.milli()).or_default();
            *weight += Weight::from(tx.weight);
            *count += 1;
        }
        let mut paid: Vec<_> = paid.into_iter().collect();
        paid.sort_unstable_by_key(|&(rate, _)| Reverse(rate));

        let row = |rate, ahead, count_ahead| RateNow {
            rate,
            block: self.block_behind(ahead),
            vsize_ahead: VSize::from(ahead),
            count_ahead,
            minutes: None,
        };
        let mut rows: Vec<RateNow> = Vec::new();
        let (mut told, mut line) = (Weight::ZERO, (Weight::ZERO, 0));
        for (rate, (weight, count)) in paid {
            let above = line;
            line = (above.0 + weight, above.1 + count);
            for (rate, (ahead, before)) in [(rate + 1, above), (rate, line)] {
                let rate = FeeRate::from_milli(rate);
                let grown = line.0 - told > STEP.max(Weight::from(u64::from(told) / 4));
                if grown && rows.last().is_none_or(|last| last.rate > rate) {
                    rows.push(row(rate, ahead, before));
                    told = ahead;
                }
            }
        }
        if rows.last().is_none_or(|last| last.rate > self.min_fee) {
            rows.push(row(self.min_fee, line.0, line.1));
        }
        rows
    }

    /// What a new version of `seed` would have to pay. None when the operator ranks any of its
    /// cluster by other than its fee: their node then asks what no other does, and an operator's
    /// deltas are never published.
    pub(crate) fn bump(&self, seed: TxIndex) -> Option<TxBump> {
        let (graph, members, local, chunks) = self.component(seed);
        let ranked_by_fee = |&m: &TxIndex| {
            let tx = &self.txs[m.as_usize()];
            i128::from(tx.modified) == i128::from(u64::from(tx.fee))
        };
        if !members.iter().all(ranked_by_fee) {
            return None;
        }
        let tx = &self.txs[seed.as_usize()];
        // Signed anew, it can come out a few bytes longer: signatures vary by two, 1.4% of what an
        // input takes at the most.
        let weight = tx.sigops.adjust_weight(tx.weight);
        let longer = Weight::from(u64::from(weight).div_ceil(50));
        let least = graph
            .replacement_fee(local, &chunks, self.incremental_fee, longer)
            .max(self.min_fee.fee_for_vsize(VSize::from(weight + longer)));
        let next_block = self.next_block_rate(seed).map(|target| {
            let shortfall = graph.shortfall(local, &chunks, target, self.incremental_fee, longer);
            (tx.fee + shortfall).max(least)
        });
        Some(TxBump { least, next_block })
    }

    /// The rate that puts a new version of `seed`, with the parents it waits with, [`FORWARD`] in
    /// the line: just over the last chunk that starts there. None when `seed`'s own does, or one
    /// before it.
    fn next_block_rate(&self, seed: TxIndex) -> Option<FeeRate> {
        let mut ahead = Weight::default();
        let mut last = None;
        for &member in &self.line[0] {
            let chunk = self.chunk_of[member.as_usize()];
            if last.is_none_or(|(last, _)| last != chunk) && ahead > FORWARD {
                break;
            }
            if member == seed {
                return None;
            }
            let tx = &self.txs[member.as_usize()];
            last = Some((chunk, tx.chunk_rate));
            ahead += tx.weight;
        }
        // Rates are rounded up to a milli-sat/vB: one more is over the true one.
        last.map(|(_, rate)| rate + FeeRate::from_milli(1))
    }
}
