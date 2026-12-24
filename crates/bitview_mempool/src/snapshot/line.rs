//! A waiting transaction's place in the line the projected blocks take, and what a new version of
//! it would have to pay: both walked per request, a publication keeping only the order.

use bitview_api::{MempoolPosition, TxBump};
use bitview_primitives::{FeeRate, Sats, Timestamp, VSize, Weight};

use super::{Snapshot, TxIndex, partition::MAX_WEIGHT};

/// How far from the front a price for the next block aims: 0.3 of a block. Dearer payments keep
/// coming until the block is found: of those first seen this far, about 7 in 10 were in the next
/// one, at 0.9 of a block 1 in 4 (4 to 17 December 2026).
const FORWARD: Weight = Weight::new(1_197_600);

impl Snapshot {
    pub(crate) fn chunk_rate(&self, seed: TxIndex) -> FeeRate {
        self.txs[seed.as_usize()].chunk_rate
    }

    /// Each waiting transaction's chunk rate, its size and when it came.
    pub(crate) fn waiting(&self) -> impl Iterator<Item = (FeeRate, VSize, Timestamp)> {
        self.txs.iter().map(|tx| (tx.chunk_rate, tx.vsize, tx.first_seen))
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
        MempoolPosition {
            block: block as u32 + (u64::from(weight) / u64::from(MAX_WEIGHT)) as u32,
            vsize_ahead: VSize::from(before.iter().map(|b| b.total_weight).sum::<Weight>() + weight),
            count_ahead: before.iter().map(|b| b.tx_count).sum::<u32>() + ahead as u32,
        }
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
