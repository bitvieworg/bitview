use bitview_cpfp::Cluster;
use bitview_primitives::{CpfpClusterTxIndex, Height, SigOps, TxIndex, TxOutIndex, Txid, Weight};
use bitview_api::{ConfirmedCpfp, Cpfp, CpfpEntry};
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;
use vecdb::{ReadableVec, VecIndex};

use bitview_plugin_indexer::SafeLengths;
use bitview_plugin_outputs::published_spend;

use crate::{Error, OptionData, Query, ResolvedConfirmedTx, Result, block_span, read_range};

struct WalkResult {
    graph: Cluster,
    /// Each `graph` member's txid and weight, by local index.
    members: Vec<(Txid, Weight)>,
    seed_local: CpfpClusterTxIndex,
    ancestors: Vec<CpfpEntry>,
    descendants: Vec<CpfpEntry>,
}

impl Query {
    pub(crate) fn confirmed_cpfp_resolved(&self, tx: ResolvedConfirmedTx) -> Result<Cpfp> {
        let pin = self.read_pin(tx.pin);
        // Count views end at their source's visible length, bounded by the read's pin.
        let walk = self.walk_same_block_cluster(tx.index, tx.height, &pin)?;
        drop(pin);

        // Without relatives in its block, mempool.space answers `{"ancestors":[]}`.
        let Some(mut walk) = walk else {
            return Ok(Cpfp::EMPTY);
        };
        let (cluster, effective_fee_per_vsize) = walk
            .graph
            .project(walk.seed_local, |local| walk.members[local]);
        Ok(Cpfp::Confirmed(ConfirmedCpfp {
            ancestors: walk.ancestors,
            descendants: walk.descendants,
            effective_fee_per_vsize,
            cluster: cluster.ok_or(Error::Internal("a related transaction has no cluster"))?,
        }))
    }

    /// The seed's same-block cluster; none when it has no relatives in its block.
    fn walk_same_block_cluster(
        &self,
        seed: TxIndex,
        height: Height,
        pin: &SafeLengths,
    ) -> Result<Option<WalkResult>> {
        let indexer = self.indexer();
        let plugins = self.plugins();
        let safe = pin.lengths();
        let block_inputs = block_span(
            &indexer.vecs().inputs.first_txin_index,
            height,
            safe,
            safe.txin_index.to_usize(),
        )?;
        let block_outputs = block_span(
            &indexer.vecs().outputs.first_txout_index,
            height,
            safe,
            safe.txout_index.to_usize(),
        )?;
        let first_txouts = &indexer.vecs().transactions.first_txout_index;
        // The block's first transaction and each one's first output, read at the first parent in it.
        let mut block_first_txouts: Option<(usize, Vec<TxOutIndex>)> = None;

        let mut tx_row = indexer.vecs().transactions.row.cursor();
        let mut input_count = plugins.mappings.tx_index.input_count.cursor();
        let mut spent_txout = indexer.vecs().inputs.txout_index.cursor();
        let mut first_txout = first_txouts.cursor();
        let mut output_count = plugins.mappings.tx_index.output_count.cursor();
        let mut spent = plugins.outputs.spent.spending_txin_index.reader();
        let mut spending_tx = indexer.vecs().inputs.tx_index.cursor();

        let mut parents_of = |tx: TxIndex| -> Result<SmallVec<[TxIndex; 2]>> {
            let position = tx.to_usize();
            let first = usize::from(tx_row.get(position).data()?.first_txin_index);
            let count = u64::from(input_count.get(position).data()?) as usize;
            let mut parents = SmallVec::<[TxIndex; 2]>::new();
            for input in first..first + count {
                let spent = spent_txout.get(input).data()?;
                if !spent.is_coinbase() && block_outputs.contains(&usize::from(spent)) {
                    let (first_tx, first_txouts) = match &block_first_txouts {
                        Some(read) => read,
                        None => {
                            let txs = block_span(
                                &indexer.vecs().transactions.first_tx_index,
                                height,
                                safe,
                                safe.tx_index.to_usize(),
                            )?;
                            block_first_txouts.insert((txs.start, read_range(first_txouts, txs)?))
                        }
                    };
                    let after = first_txouts.partition_point(|&first| first <= spent);
                    let parent = TxIndex::from(first_tx + after.checked_sub(1).data()?);
                    // In input order, as the pool lists them.
                    if !parents.contains(&parent) {
                        parents.push(parent);
                    }
                }
            }
            Ok(parents)
        };

        let mut children_of = |tx: TxIndex| -> Result<SmallVec<[TxIndex; 2]>> {
            let position = tx.to_usize();
            let first = usize::from(first_txout.get(position).data()?);
            let count = u64::from(output_count.get(position).data()?) as usize;
            let mut children = SmallVec::new();
            for output in first..first + count {
                let Some(input) = published_spend(spent.try_get_at(output).data()?, safe) else {
                    continue;
                };
                // The input already identifies its block, so only resolve a same-block spender.
                if block_inputs.contains(&usize::from(input)) {
                    children.push(spending_tx.get(usize::from(input)).data()?);
                }
            }
            children.sort_unstable();
            children.dedup();
            Ok(children)
        };

        let component = walk_component(seed, &mut parents_of, &mut children_of)?;
        if component.len() == 1 {
            return Ok(None);
        }
        let ancestors = walk_direction(seed, |tx| &component[&tx].parents);
        let descendants = walk_direction(seed, |tx| &component[&tx].children);

        // Same-block parents precede their children, so the sorted component is topological
        // and a member's local index is its sorted position.
        let mut sorted: Vec<TxIndex> = component.keys().copied().collect();
        sorted.sort_unstable();
        let seed_local = CpfpClusterTxIndex::from(sorted.partition_point(|&tx| tx < seed) as u32);
        let mut weight = indexer.vecs().transactions.weight.cursor();
        let mut fee = plugins.transactions.fees.fee.tx.cursor();
        let txid = indexer.vecs().transactions.txid.reader();
        let mut graph = Cluster::default();
        let mut members = Vec::with_capacity(sorted.len());
        for &tx in &sorted {
            let position = tx.to_usize();
            let tx_weight = Weight::from(weight.get(position).data()?);
            let tx_sigops = SigOps::from(tx_row.get(position).data()?.total_sigop_cost);
            // Rates over the policy-adjusted size, as the mempool's.
            graph.push(
                fee.get(position).data()?,
                tx_sigops.adjust_weight(tx_weight),
                component[&tx].parents.iter().map(|parent| {
                    let local = sorted
                        .binary_search(parent)
                        .expect("a member's parent is in its component");
                    CpfpClusterTxIndex::from(local as u32)
                }),
            );
            members.push((txid.get(tx), tx_weight));
        }
        // Ancestors and descendants are members: their entries come from what was just read.
        let entries = |txs: Vec<TxIndex>| -> Vec<CpfpEntry> {
            txs.into_iter()
                .map(|tx| {
                    let local = sorted
                        .binary_search(&tx)
                        .expect("a relative is a component member");
                    let (txid, weight) = members[local];
                    CpfpEntry {
                        txid,
                        fee: graph.fee(local),
                        weight,
                    }
                })
                .collect()
        };

        Ok(Some(WalkResult {
            ancestors: entries(ancestors),
            descendants: entries(descendants),
            graph,
            members,
            seed_local,
        }))
    }
}

/// A member's same-block neighbors.
struct Edges {
    parents: SmallVec<[TxIndex; 2]>,
    children: SmallVec<[TxIndex; 2]>,
}

/// The seed's same-block dependency component, each member's edges read once.
fn walk_component(
    seed: TxIndex,
    parents: &mut impl FnMut(TxIndex) -> Result<SmallVec<[TxIndex; 2]>>,
    children: &mut impl FnMut(TxIndex) -> Result<SmallVec<[TxIndex; 2]>>,
) -> Result<FxHashMap<TxIndex, Edges>> {
    let mut component = FxHashMap::default();
    let mut stack = vec![seed];
    while let Some(tx) = stack.pop() {
        if component.contains_key(&tx) {
            continue;
        }
        let edges = Edges {
            parents: parents(tx)?,
            children: children(tx)?,
        };
        stack.extend(edges.parents.iter().chain(&edges.children).copied());
        component.insert(tx, edges);
    }
    Ok(component)
}

/// Every transaction reachable from `seed` through `next` (its component bounds them).
fn walk_direction<'a>(
    seed: TxIndex,
    next: impl Fn(TxIndex) -> &'a SmallVec<[TxIndex; 2]>,
) -> Vec<TxIndex> {
    let mut visited = FxHashSet::default();
    visited.insert(seed);
    let mut members = Vec::new();
    let mut stack = next(seed).to_vec();

    while let Some(tx) = stack.pop() {
        if !visited.insert(tx) {
            continue;
        }
        members.push(tx);
        stack.extend_from_slice(next(tx));
    }
    members
}
