//! Build per-tx adjacency from the live `TxStore`, then linearize every component once: once in
//! its lifetime, as a component unchanged since the last rebuild keeps its linearization.

use std::{
    hash::{BuildHasher, Hash, Hasher},
    mem,
};

use bitview_cpfp::Cluster;
use bitview_primitives::{Txid, Weight};
use hashbrown::{HashTable, hash_table::Entry};
use rapidhash::fast::RandomState;
use rustc_hash::{FxBuildHasher, FxHashMap};
use smallvec::SmallVec;

use super::{SnapTx, Snapshot, TxIndex, cluster, partition::Chunks};
use crate::stores::{TxStore, cow::CowMap, tx_store::TxRecord};

/// Each pooled txid's position in the store's order, which is the snapshot's: the store's own map,
/// shared, as a clone copies none of it until the store writes.
pub type TxidIndex = CowMap<Txid, u32, RandomState>;

/// A component member's identity for the cache: its txid, policy weight and modified fee.
type MemberId = (Txid, Weight, i64);

/// Each multi-transaction component's linearization from the last rebuild, by its members (txids,
/// policy weights and modified fees, sorted): those fix its graph (a txid fixes inputs and fee; a
/// witness variant or a prevout fill can change the weight, an operator's delta the modified
/// fee), so an unchanged one is reused as is. Only the components of the latest rebuild are kept.
#[derive(Default)]
pub struct ChunkCache {
    entries: HashTable<CacheEntry>,
    hasher: FxBuildHasher,
}

struct CacheEntry {
    /// The members' hash, kept so that growing hashes nothing again.
    hash: u64,
    /// Whether the current rebuild met it.
    used: bool,
    members: Box<[MemberId]>,
    linearized: Linearized,
}

impl ChunkCache {
    /// `component`'s linearization, as positions in `members`: last rebuild's when its members are
    /// unchanged, solved otherwise.
    pub(super) fn linearized(
        &mut self,
        txs: &[SnapTx],
        component: &[TxIndex],
        members: &mut Vec<(MemberId, TxIndex)>,
        graph: &mut Cluster,
    ) -> &Linearized {
        members.clear();
        members.extend(component.iter().map(|&m| {
            let t = &txs[m.as_usize()];
            (
                (t.txid, t.sigops.adjust_weight(t.weight), t.modified),
                m,
            )
        }));
        members.sort_unstable_by_key(|&(id, _)| id);
        let mut hasher = self.hasher.build_hasher();
        members.iter().for_each(|(id, _)| id.hash(&mut hasher));
        let hash = hasher.finish();
        let same = |entry: &CacheEntry| entry.members.iter().eq(members.iter().map(|(id, _)| id));
        let entry = match self.entries.entry(hash, same, |entry| entry.hash) {
            Entry::Occupied(occupied) => {
                let entry = occupied.into_mut();
                entry.used = true;
                entry
            }
            Entry::Vacant(vacant) => vacant
                .insert(CacheEntry {
                    hash,
                    used: true,
                    members: members.iter().map(|&(id, _)| id).collect(),
                    linearized: Snapshot::linearize_component(txs, component, members, graph),
                })
                .into_mut(),
        };
        &entry.linearized
    }

    /// Ends a rebuild: what it didn't use goes. A table left over four times what stays shrinks to
    /// twice it, so a spike's peak is neither kept nor scanned by every later sweep.
    pub(super) fn sweep(&mut self) {
        self.entries.retain(|entry| mem::take(&mut entry.used));
        let live = self.entries.len();
        if self.entries.capacity() > 4 * live {
            self.entries.shrink_to(2 * live, |entry| entry.hash);
        }
    }
}

pub(super) struct Linearized {
    /// Chunk after chunk, each member's position among the key's members, in topological order.
    order: Box<[u32]>,
    /// Each chunk's end in `order` (its rate is what its members pay, read when used).
    chunks: Box<[u32]>,
}

impl Linearized {
    /// Each chunk's members, as positions among the key's members.
    pub(super) fn chunks(&self) -> impl Iterator<Item = &[u32]> {
        let mut start = 0;
        self.chunks.iter().map(move |&end| {
            let positions = &self.order[start..end as usize];
            start = end as usize;
            positions
        })
    }
}

impl Snapshot {
    /// The pool's transactions, indexed in its order. `modified_fees`: authoritative signed
    /// amounts, in txid byte order.
    pub(super) fn build_txs(
        txs: &TxStore,
        modified_fees: &[(Txid, i64)],
        cache: &mut ChunkCache,
    ) -> (Vec<SnapTx>, TxidIndex, Chunks) {
        let n = txs.len();
        let modified_of = |txid: &Txid| {
            modified_fees
                .binary_search_by(|(other, _)| other.cmp(txid))
                .ok()
                .map(|i| modified_fees[i].1)
        };
        let mut snap_txs = Vec::with_capacity(n);
        snap_txs.extend(
            txs.records()
                .map(|(_, record)| Self::live_tx(record, modified_of(&record.entry.txid))),
        );
        // Parents from the bodies' inputs, as the pool stands now (a parent can leave or
        // return after its child arrived), each checked by its full txid.
        for (i, (_, record)) in txs.records().enumerate() {
            let mut parents: SmallVec<[TxIndex; 2]> = SmallVec::new();
            for input in &record.tx.input {
                if let Some(parent) = txs.position(&input.txid).map(TxIndex::from)
                    && !parents.contains(&parent)
                {
                    parents.push(parent);
                }
            }
            snap_txs[i].parents = parents;
        }

        Self::mirror_children(&mut snap_txs);
        let chunks = Self::linearize(&mut snap_txs, cache);
        (snap_txs, txs.positions().clone(), chunks)
    }

    fn live_tx(record: &TxRecord, modified: Option<i64>) -> SnapTx {
        let e = &record.entry;
        let modified =
            modified.unwrap_or_else(|| i64::try_from(u64::from(e.fee)).expect("bounded base fee"));
        SnapTx {
            txid: e.txid,
            fee: e.fee,
            modified,
            vsize: e.vsize,
            weight: e.weight,
            size: e.size,
            sigops: record.policy_sigops(),
            chunk_rate: record.own_rate(),
            parents: SmallVec::new(),
            children: SmallVec::new(),
        }
    }

    fn mirror_children(txs: &mut [SnapTx]) {
        for i in 0..txs.len() {
            let child = TxIndex::from(i);
            let parents = mem::take(&mut txs[i].parents);
            for &p in &parents {
                txs[p.as_usize()].children.push(child);
            }
            txs[i].parents = parents;
        }
    }

    /// Linearize every component: each member's `chunk_rate` becomes its chunk's feerate (a
    /// lone transaction keeps its own), and the chunks are returned for the projected blocks.
    fn linearize(snap_txs: &mut [SnapTx], cache: &mut ChunkCache) -> Chunks {
        let n = snap_txs.len();
        let mut chunks = Chunks::default();
        let mut visited = vec![false; n];
        let mut graph = Cluster::default();
        let mut members: Vec<(MemberId, TxIndex)> = Vec::new();
        for seed in 0..n {
            if visited[seed] {
                continue;
            }
            let t = &snap_txs[seed];
            if t.parents.is_empty() && t.children.is_empty() {
                visited[seed] = true;
                chunks.push_chunk([TxIndex::from(seed)], t.chunk_rate);
                chunks.end_component();
                continue;
            }
            let component = cluster::walk(snap_txs, TxIndex::from(seed));
            for &m in &component {
                visited[m.as_usize()] = true;
            }
            let linearized = cache.linearized(snap_txs, &component, &mut members, &mut graph);
            for positions in linearized.chunks() {
                let txs = positions.iter().map(|&p| members[p as usize].1);
                // Ordered by modified fees, shown by what the chunk pays.
                let rate = cluster::paid_rate(snap_txs, txs.clone());
                for m in txs.clone() {
                    snap_txs[m.as_usize()].chunk_rate = rate;
                }
                chunks.push_chunk(txs, rate);
            }
            chunks.end_component();
        }
        cache.sweep();
        chunks
    }

    /// `members`: the component's ids, sorted, each with its transaction.
    fn linearize_component(
        snap_txs: &[SnapTx],
        component: &[TxIndex],
        members: &[(MemberId, TxIndex)],
        graph: &mut Cluster,
    ) -> Linearized {
        let position: FxHashMap<TxIndex, u32> = members
            .iter()
            .enumerate()
            .map(|(p, &(_, m))| (m, p as u32))
            .collect();
        let locals = cluster::load(snap_txs, component, graph);
        let mut order = Vec::with_capacity(component.len());
        let mut chunks = Vec::new();
        graph.linearize(|txs, _| {
            order.extend(
                txs.iter()
                    .map(|&local| position[&locals[u32::from(local) as usize]]),
            );
            chunks.push(order.len() as u32);
        });
        Linearized {
            order: order.into(),
            chunks: chunks.into(),
        }
    }
}
