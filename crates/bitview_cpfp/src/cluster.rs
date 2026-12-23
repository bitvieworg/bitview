use std::ops::Range;

use bitview_primitives::{
    CpfpCluster, CpfpClusterChunk, CpfpClusterTx, CpfpClusterTxIndex, FeeRate, Sats, Txid, VSize, Weight,
};

use crate::linearize::{Scratch, linearize};
#[cfg(test)]
use crate::linearize::ancestor_sets;

/// A served CPFP feerate in sat/vB, unrounded: what the members pay over their weight / 4, as
/// mempool.space serves it (one division of exact integers, so the same double as theirs).
pub fn served_rate(fee: Sats, weight: Weight) -> f64 {
    u64::from(fee) as f64 * 4.0 / u64::from(weight) as f64
}

/// One member: the fee it pays (served), the fee it ranks by (Core's authoritative signed
/// modified fee), its weight, its place in the fallback order
/// that settles equal feerates (Core's: by txid) and its range in [`Cluster::parents`]' flat
/// buffer.
pub(crate) struct Node {
    pub fee: Sats,
    pub modified: i64,
    pub weight: Weight,
    pub fallback: u32,
    pub parents: Range<usize>,
}

/// A dependency component in topological order: each member's `(fee, weight)` and its
/// in-cluster parents as local indices of earlier members. Reuse one across components:
/// [`Cluster::clear`] keeps every buffer, the linearization scratch included.
#[derive(Default)]
pub struct Cluster {
    nodes: Vec<Node>,
    parents: Vec<CpfpClusterTxIndex>,
    scratch: Scratch,
}

impl Cluster {
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.parents.clear();
    }

    /// `weight` is what feerates are measured over (the mempool's sigop-adjusted, as Core's);
    /// `parents` must be local indices of earlier members. It ranks by what it pays.
    /// A member weight must be positive and fit u32 (the node's are checked where they're read);
    /// a component holds at most u32::MAX members.
    pub fn push(
        &mut self,
        fee: Sats,
        weight: Weight,
        parents: impl IntoIterator<Item = CpfpClusterTxIndex>,
    ) {
        let fallback = self.nodes.len() as u32;
        self.push_ranked(
            fee,
            i64::try_from(u64::from(fee)).unwrap(),
            weight,
            fallback,
            parents,
        );
    }

    /// [`Self::push`], ranked by `modified` instead (Core's modified fee), `fee` still served.
    /// `modified` is the node's full signed 64-bit amount. Sums use 128 bits. `fallback`: its
    /// place among the members in the order settling equal feerates, distinct (Core's: by txid;
    /// [`Self::push`] takes the push order).
    pub fn push_ranked(
        &mut self,
        fee: Sats,
        modified: i64,
        weight: Weight,
        fallback: u32,
        parents: impl IntoIterator<Item = CpfpClusterTxIndex>,
    ) {
        let start = self.parents.len();
        self.parents.extend(parents);
        // Every tier relies on it (the ancestor rows index by parent): in dev builds a caller's
        // mistake fails here, not as a wrong linearization.
        debug_assert!(
            self.parents[start..]
                .iter()
                .all(|&parent| (u32::from(parent) as usize) < self.nodes.len()),
            "CPFP parents must precede their children"
        );
        // At most u32 members, each at most u32 weight: sums fit u64, signed fee sums
        // fit i128. The exact tier's <=64-member flow capacities then stay below 2^114.
        debug_assert!(self.nodes.len() < u32::MAX as usize, "bounded component membership");
        debug_assert!(
            u64::from(weight) > 0 && u32::try_from(u64::from(weight)).is_ok(),
            "bounded positive member weight"
        );
        self.nodes.push(Node {
            fee,
            modified,
            weight,
            fallback,
            parents: start..self.parents.len(),
        });
    }

    pub fn fee(&self, local: usize) -> Sats {
        self.nodes[local].fee
    }

    /// Linearize into chunks of non-increasing feerate and pass each chunk's members (in order)
    /// and feerate to `emit`, in chunk order: optimal up to 64 members, in Core's order, the
    /// best remaining ancestor sets up to 4,096, the push order chunked beyond (`linearize/`).
    pub fn linearize(&mut self, emit: impl FnMut(&[CpfpClusterTxIndex], FeeRate)) {
        linearize(&self.nodes, &self.parents, &mut self.scratch, emit);
    }

    /// [`Self::linearize`] through the ancestor-set tier, whatever the size.
    #[cfg(test)]
    pub(crate) fn linearize_ancestor_sets(
        &mut self,
        emit: impl FnMut(&[CpfpClusterTxIndex], FeeRate),
    ) {
        ancestor_sets(&self.nodes, &self.parents, &mut self.scratch, emit);
    }

    /// What to add for the member `seed` to be mined at `target`, enough whether a replacement of
    /// it or a child spending it (on top of the child's own size) pays it: 0 when its chunk pays
    /// `target` already. `chunks`: this cluster's linearization. The larger of:
    /// - what it and its ancestors lack of `target`, those in a chunk paying it left out (they are
    ///   mined without help). Descendants don't count: a replacement evicts them. As Core's
    ///   `MiniMiner::CalculateBumpFees` and mempool.space's acceleration cost.
    /// - what nodes ask of a replacement ([`Self::replacement_fee`], as is `longer`).
    pub fn shortfall(
        &self,
        seed: CpfpClusterTxIndex,
        chunks: &[Vec<CpfpClusterTxIndex>],
        target: FeeRate,
        incremental: FeeRate,
        longer: Weight,
    ) -> Sats {
        let replacement = self.replacement_fee(seed, chunks, incremental, longer);
        let seed = u32::from(seed) as usize;
        let mut paid = vec![false; self.nodes.len()];
        for chunk in chunks.iter().filter(|chunk| FeeRate::from(self.paid(chunk)) >= target) {
            for &tx in chunk {
                paid[u32::from(tx) as usize] = true;
            }
        }
        if paid[seed] {
            return Sats::ZERO;
        }
        // Parents come before their children: one pass back finds the ancestors.
        let mut related = vec![false; self.nodes.len()];
        related[seed] = true;
        let (mut fee, mut weight) = (Sats::ZERO, longer);
        for (i, node) in self.nodes[..=seed].iter().enumerate().rev() {
            if related[i] {
                self.parents_of(node).for_each(|parent| related[parent] = true);
                if !paid[i] {
                    fee += node.fee;
                    weight += node.weight;
                }
            }
        }
        target.fee_for(weight).max(fee - self.nodes[seed].fee + replacement) - fee
    }

    /// The least a new version of the member `seed`, spending the same coins and at most `longer`
    /// than it, pays in all to take its place in a node: the fees of all it evicts, `seed` and its
    /// descendants, and the larger of what two of Core's checks ask on top.
    /// - `PaysForRBF`: `incremental` over its own size, at least a sat.
    /// - `ImprovesFeerateDiagram`, that the pool is worth no less at any size: the rate of `seed`'s
    ///   chunk over what is `longer`. The new version in place of the evicted moves every cut of
    ///   the old pool from that chunk on back by `longer` at most, and no later chunk pays more.
    ///
    /// `chunks`: this cluster's linearization.
    pub fn replacement_fee(
        &self,
        seed: CpfpClusterTxIndex,
        chunks: &[Vec<CpfpClusterTxIndex>],
        incremental: FeeRate,
        longer: Weight,
    ) -> Sats {
        let rate = chunks
            .iter()
            .find(|chunk| chunk.contains(&seed))
            .map_or(FeeRate::ZERO, |chunk| FeeRate::from(self.paid(chunk)));
        let seed = u32::from(seed) as usize;
        let mut evicted = vec![false; self.nodes.len()];
        evicted[seed] = true;
        let mut fee = self.nodes[seed].fee;
        // Parents come before their children: one pass on finds the descendants.
        for (i, node) in self.nodes.iter().enumerate().skip(seed + 1) {
            if self.parents_of(node).any(|parent| evicted[parent]) {
                evicted[i] = true;
                fee += node.fee;
            }
        }
        let size = VSize::from(self.nodes[seed].weight + longer);
        let relay = incremental.fee_for_vsize(size).max(Sats::from(1_u64));
        fee + relay.max(rate.fee_for(longer))
    }

    fn parents_of(&self, node: &Node) -> impl Iterator<Item = usize> {
        self.parents[node.parents.clone()]
            .iter()
            .map(|&parent| u32::from(parent) as usize)
    }

    /// What a chunk's members pay, and the weight their feerate is over.
    fn paid(&self, chunk: &[CpfpClusterTxIndex]) -> (Sats, Weight) {
        chunk.iter().fold((Sats::ZERO, Weight::default()), |(fee, weight), &tx| {
            let node = &self.nodes[u32::from(tx) as usize];
            (fee + node.fee, weight + node.weight)
        })
    }

    /// The cluster as served for the member `seed`, and the seed's effective feerate: that of
    /// the chunk holding it. A lone transaction has no cluster (mempool.space omits it) and its
    /// own feerate. `member(local)` is each member's txid and weight.
    pub fn project(
        &mut self,
        seed: CpfpClusterTxIndex,
        member: impl Fn(usize) -> (Txid, Weight),
    ) -> (Option<CpfpCluster>, f64) {
        let mut chunks = Vec::new();
        self.linearize(|txs, _| chunks.push(txs.to_vec()));
        self.project_from(seed, member, chunks)
    }

    /// [`Self::project`] from this cluster's linearization made already: its chunks in order,
    /// each its members' local indices in the linearization's order. A chunk is shown by what its
    /// members pay (a ranked fee only orders).
    pub fn project_from(
        &self,
        seed: CpfpClusterTxIndex,
        member: impl Fn(usize) -> (Txid, Weight),
        chunks: Vec<Vec<CpfpClusterTxIndex>>,
    ) -> (Option<CpfpCluster>, f64) {
        debug_assert_eq!(
            chunks.iter().map(Vec::len).sum::<usize>(),
            self.nodes.len(),
            "every member in one chunk"
        );
        let chunks: Vec<_> = chunks
            .into_iter()
            .map(|txs| {
                let (fee, weight) = self.paid(&txs);
                CpfpClusterChunk { txs, feerate: served_rate(fee, weight) }
            })
            .collect();
        let (chunk_index, rate) = chunks
            .iter()
            .enumerate()
            .find(|(_, chunk)| chunk.txs.contains(&seed))
            .map(|(i, chunk)| (i as u32, chunk.feerate))
            .expect("every member is in a chunk");
        if self.nodes.len() == 1 {
            return (None, rate);
        }
        let txs = self
            .nodes
            .iter()
            .enumerate()
            .map(|(local, node)| {
                let (txid, weight) = member(local);
                CpfpClusterTx {
                    txid,
                    weight,
                    fee: node.fee,
                    parents: self.parents[node.parents.clone()].to_vec(),
                }
            })
            .collect();
        (
            Some(CpfpCluster {
                txs,
                chunks,
                chunk_index,
            }),
            rate,
        )
    }
}
