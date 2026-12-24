use std::ops::Range;

use bitview_plugin_indexer::{FIRST_V29_POLICY_HEIGHT, Indexer, InputRow};
use bitview_primitives::{TxInIndex, TxOutIndex};
use bitview_cpfp::{ANCESTOR_MAX, Cluster, Role, compare_feerates, role};
use bitview_error::Result;
use bitview_primitives::{CpfpClusterTxIndex, FeeRate, OutputType, Sats, TxIndex, VSize, Weight};
use vecdb::VecIndex;

use super::kinds::{
    BITS, CPFP_CHILD, CPFP_PARENT, Columns, DUST, INSCRIPTION, NONSTANDARD, P2A, RBF_SIGNALING,
    READ, SEGWIT, Tally, UNCONDITIONAL,
};
use crate::{
    distribution::{Stats, counted, weighted},
    fees::ranges::BlockRanges,
};

#[derive(Default)]
pub struct Block {
    first_tx: usize,
    /// Its height, and its first transaction's place in the batch, for the batch's flags.
    pub height: usize,
    pub task_offset: usize,
    /// A bit for each kind each transaction is (see `kinds`): those derived from the reads at
    /// first, every other once computed.
    pub masks: Vec<u64>,
    /// The value of each kind's transactions (`masks`' bits), the coinbase's none.
    pub values: Vec<Sats>,
    pub inscription_fees: Sats,
    /// What BIP-69's order would match by chance among the block's transactions.
    pub bip69_expected: f64,
    /// Its counts of transactions by shape and payments, and its ephemeral dust.
    pub tally: Tally,
    /// Each transaction's payments, from the read until its flags say which kinds they are: its
    /// outputs but OP_RETURNs and, among several, its likely change. The coinbase counts like any
    /// transaction (as mainnet.observer's payments do): its outputs but OP_RETURNs, such as the
    /// witness commitment, less one if several.
    pub payments: Vec<u32>,
    pub ranges: BlockRanges,
    pub input_begin: usize,
    pub input_values: Vec<Sats>,
    pub output_values: Vec<Sats>,
    pub transfer_volume: Sats,
    pub total_fee: Sats,
    pub fees: Vec<Sats>,
    pub effective_fee_rates: Vec<FeeRate>,
    pub vsizes: Vec<VSize>,
    /// What CPFP chunks are measured over: each transaction's policy-adjusted weight (Core's
    /// sigop floor), as the mempool's and the confirmed CPFP answer's.
    pub weights: Vec<Weight>,
    pub output_end: usize,
    /// Distribution statistics of the non-coinbase fees, the non-coinbase effective rates
    /// weighted by vsize, and every transaction's vsize.
    pub fee_stats: Stats<Sats>,
    pub rate_stats: Stats<FeeRate>,
    pub vsize_stats: Stats<VSize>,
    sorted_fees: Vec<Sats>,
    weighted_rates: Vec<(FeeRate, VSize)>,
}

impl Block {
    pub fn reset(&mut self, first_tx: usize) {
        self.first_tx = first_tx;
        self.input_values.clear();
        self.output_values.clear();
        self.transfer_volume = Sats::ZERO;
        self.total_fee = Sats::ZERO;
        self.fees.clear();
        self.vsizes.clear();
        self.weights.clear();
        self.masks.clear();
        self.bip69_expected = 0.0;
        self.tally = Tally::default();
        self.payments.clear();
    }

    /// `components`: scratch reused across blocks, one per worker. `bits`: the batch's flags.
    // Passes the task's borrowed per-block slices alongside reusable scratch without wrapping them
    // in a single-call struct.
    #[allow(clippy::too_many_arguments)]
    pub fn compute(
        &mut self,
        components: &mut BlockComponents,
        bits: &[Vec<u64>; READ],
        txin_starts: &[TxInIndex],
        output_starts: &[TxOutIndex],
        spent_txouts: &[TxOutIndex],
        input_rows: &[InputRow],
        indexer: &Indexer,
    ) -> Result<()> {
        let n = self.input_values.len();
        debug_assert_eq!(n, self.output_values.len());
        debug_assert_eq!(n, self.vsizes.len());
        debug_assert_eq!(n, self.weights.len());
        debug_assert_eq!(n, txin_starts.len());
        debug_assert_eq!(n, output_starts.len());
        debug_assert_eq!(n, self.masks.len());
        // The coinbase spends nothing: its single input carries the `Sats::MAX` sentinel.
        debug_assert!(self.input_values[0].is_max());

        self.fees.reserve(n);
        self.fees.push(Sats::ZERO);
        for (&input, &output) in self.input_values[1..]
            .iter()
            .zip(&self.output_values[1..])
        {
            let fee = input - output;
            self.transfer_volume += input;
            self.total_fee += fee;
            self.fees.push(fee);
        }
        components.compute(
            txin_starts,
            spent_txouts,
            self.input_begin,
            output_starts,
            TxOutIndex::from(self.output_end),
            &self.fees,
            &self.weights,
            &mut self.effective_fee_rates,
            &mut self.masks,
        );
        self.tally.same_block_spending = components.spending_in_block();

        self.value_kinds(bits, txin_starts, input_rows);
        self.tally.ephemeral_dust =
            self.ephemeral_dust_spends(txin_starts, output_starts, spent_txouts, indexer)?;

        self.sorted_fees.clear();
        self.sorted_fees.extend_from_slice(&self.fees[1..]);
        self.fee_stats = counted(&mut self.sorted_fees);
        self.weighted_rates.clear();
        self.weighted_rates.extend(
            self.effective_fee_rates[1..]
                .iter()
                .copied()
                .zip(self.vsizes[1..].iter().copied()),
        );
        self.rate_stats = weighted(&mut self.weighted_rates);
        // Last use of the block-order vsizes: sorted in place.
        self.vsize_stats = counted(&mut self.vsizes);
        Ok(())
    }

    /// Completes each transaction's mask (its flags and nonstandard) and sums the
    /// value of each kind's transactions, inscriptions' fees, the payments' tallies and the fee
    /// ranges.
    fn value_kinds(
        &mut self,
        bits: &[Vec<u64>; READ],
        txin_starts: &[TxInIndex],
        input_rows: &[InputRow],
    ) {
        self.values.clear();
        self.values.resize(BITS, Sats::ZERO);
        self.inscription_fees = Sats::ZERO;
        self.ranges = BlockRanges::default();
        // Bitcoin Core 29 relays dust when it pays no fee (ephemeral dust).
        let free_dust_relayed = self.height >= FIRST_V29_POLICY_HEIGHT as usize;
        Columns::or_into(bits, self.task_offset, &mut self.masks);
        for tx in 0..self.masks.len() {
            let fee = self.fees[tx];
            let mut mask = self.masks[tx];
            let nonstandard = is(mask, UNCONDITIONAL)
                || (is(mask, DUST) && (!free_dust_relayed || fee != Sats::ZERO));
            mask |= u64::from(nonstandard) << NONSTANDARD;
            self.masks[tx] = mask;
            if is(mask, INSCRIPTION) {
                self.inscription_fees += fee;
            }
            let count = u64::from(self.payments[tx]);
            self.tally.payment += count;
            // By the indexer's rule for its spending split: every SegWit spend has a witness but
            // pay-to-anchor's, so only the few without one but with a P2A read their inputs. The
            // coinbase spends none.
            if tx > 0
                && (is(mask, SEGWIT)
                    || is(mask, P2A) && self.spends_p2a(tx, txin_starts, input_rows))
            {
                self.tally.segwit_payment += count;
            }
            if is(mask, RBF_SIGNALING) {
                self.tally.rbf_payment += count;
            }
            // The coinbase spends nothing.
            if tx > 0 {
                self.ranges
                    .add(fee, self.vsizes[tx], self.effective_fee_rates[tx]);
                let value = self.input_values[tx];
                let mut rest = mask;
                while rest != 0 {
                    self.values[rest.trailing_zeros() as usize] += value;
                    rest &= rest - 1;
                }
            }
        }
    }
}

impl Block {
    /// Transactions spending the dust output of a fee-less transaction earlier in this block,
    /// once Core relays ephemeral dust: one dust output in a fee-less transaction of any version,
    /// for its one child to spend. Almost every block has no such parent, and reads nothing.
    fn ephemeral_dust_spends(
        &self,
        txin_starts: &[TxInIndex],
        output_starts: &[TxOutIndex],
        spent_txouts: &[TxOutIndex],
        indexer: &Indexer,
    ) -> Result<u64> {
        if self.height < FIRST_V29_POLICY_HEIGHT as usize {
            return Ok(0);
        }
        // In block order, so sorted.
        let mut dust: Vec<TxOutIndex> = Vec::new();
        let mut spends = 0;
        for tx in 1..self.masks.len() {
            if !dust.is_empty() {
                spends += u64::from(
                    spent_txouts[self.inputs(tx, txin_starts, spent_txouts.len())]
                        .iter()
                        .any(|spent| dust.binary_search(spent).is_ok()),
                );
            }
            if self.fees[tx] == Sats::ZERO && is(self.masks[tx], DUST) {
                let tx_index = TxIndex::from(self.first_tx + tx);
                // Its dust outputs by the rule its flag was set by, scripts read where their
                // type alone doesn't decide.
                if let [vout] = indexer.dust_outputs(tx_index)?[..] {
                    dust.push(output_starts[tx] + TxOutIndex::from(usize::from(vout)));
                }
            }
        }
        Ok(spends)
    }
}

impl Block {
    /// Transaction `tx`'s inputs, counted from the block's first.
    fn inputs(&self, tx: usize, txin_starts: &[TxInIndex], input_count: usize) -> Range<usize> {
        let start = txin_starts[tx].to_usize() - self.input_begin;
        let end = txin_starts
            .get(tx + 1)
            .map_or(input_count, |index| index.to_usize() - self.input_begin);
        start..end
    }

    /// Whether transaction `tx` spends a pay-to-anchor output, from its already-loaded input rows.
    fn spends_p2a(&self, tx: usize, txin_starts: &[TxInIndex], input_rows: &[InputRow]) -> bool {
        input_rows[self.inputs(tx, txin_starts, input_rows.len())]
            .iter()
            .any(|row| row.output_type == OutputType::P2A)
    }
}

/// Whether `mask` has `bit`.
#[inline(always)]
pub fn is(mask: u64, bit: usize) -> bool {
    mask >> bit & 1 == 1
}

/// A block's same-block dependency components, linearized one at a time.
#[derive(Default)]
pub struct BlockComponents {
    /// Each transaction's parents, one transaction after the other, and where its own end.
    parents: Vec<usize>,
    ends: Vec<usize>,
    /// Transactions with a parent.
    spending: u64,
    /// The first transaction of each one's component, and its component's next one (itself: none).
    roots: Vec<usize>,
    next: Vec<usize>,
    /// By first transaction: whether one of the component pays more than a parent.
    lifts: Vec<bool>,
    members: Vec<usize>,
    local_index: Vec<u32>,
    chunk: Vec<usize>,
    cluster: Cluster,
}

impl BlockComponents {
    /// Computes chunk rates for each same-block dependency component, and sets its members' CPFP
    /// roles in `masks`.
    #[allow(clippy::too_many_arguments)]
    fn compute(
        &mut self,
        txin_starts: &[TxInIndex],
        spent_txouts: &[TxOutIndex],
        input_base: usize,
        output_starts: &[TxOutIndex],
        output_end: TxOutIndex,
        fees: &[Sats],
        weights: &[Weight],
        effective_fee_rates: &mut Vec<FeeRate>,
        masks: &mut [u64],
    ) {
        // Alone, a transaction's effective feerate is its own, over the same exact measure.
        effective_fee_rates.clear();
        effective_fee_rates.extend(
            fees.iter()
                .zip(weights)
                .map(|(&fee, &weight)| FeeRate::from((fee, weight))),
        );
        self.chunks(
            txin_starts,
            spent_txouts,
            input_base,
            output_starts,
            output_end,
            fees,
            weights,
            0..fees.len(),
            |txs, chunk| {
                let feerate = FeeRate::from(chunk);
                for &tx in txs {
                    effective_fee_rates[tx] = feerate;
                    match role((fees[tx], weights[tx]), chunk) {
                        Some(Role::Parent) => masks[tx] |= 1 << CPFP_PARENT,
                        Some(Role::Child) => masks[tx] |= 1 << CPFP_CHILD,
                        None => {}
                    }
                }
            },
        );
    }

    /// Links a block's transactions to the outputs of their own block they spend and linearizes
    /// each dependency component holding an `asked` one, passing each chunk's members (places in
    /// the block), and their fee and weight in all, to `emit`, component by component in chunk
    /// order. In no chunk: a transaction whose chunk pays its own feerate because none of its
    /// component pays more than a parent, as when it has neither parents nor children.
    /// `txin_starts` and `output_starts`: each transaction's first input and output;
    /// `spent_txouts`: the block's inputs' spent outputs, from input `input_base`; `output_end`:
    /// the block's end of outputs; `weights`: what feerates are measured over.
    #[allow(clippy::too_many_arguments)]
    pub fn chunks(
        &mut self,
        txin_starts: &[TxInIndex],
        spent_txouts: &[TxOutIndex],
        input_base: usize,
        output_starts: &[TxOutIndex],
        output_end: TxOutIndex,
        fees: &[Sats],
        weights: &[Weight],
        asked: Range<usize>,
        mut emit: impl FnMut(&[usize], (Sats, Weight)),
    ) {
        let n = fees.len();
        debug_assert_eq!(weights.len(), n);
        debug_assert_eq!(txin_starts.len(), n);
        debug_assert_eq!(output_starts.len(), n);

        self.parents.clear();
        self.ends.clear();
        self.spending = 0;
        self.roots.clear();
        self.roots.extend(0..n);
        self.next.clear();
        self.next.extend(0..n);
        self.lifts.clear();
        self.lifts.resize(n, false);
        self.local_index.resize(n, 0);

        let paid = |tx: usize| (i128::from(u64::from(fees[tx])), weights[tx]);
        let inputs_of = |txs: Range<usize>| {
            let first = |tx| {
                txin_starts
                    .get(tx)
                    .map_or(spent_txouts.len(), |index: &TxInIndex| {
                        index.to_usize() - input_base
                    })
            };
            &spent_txouts[first(txs.start)..first(txs.end)]
        };
        // (A coinbase's input is past every output.)
        let block = output_starts[0]..output_end;
        let own =
            output_starts[asked.start]..output_starts.get(asked.end).copied().unwrap_or(output_end);
        if !inputs_of(asked.clone())
            .iter()
            .any(|spent| block.contains(spent))
            && !spent_txouts.iter().any(|spent| own.contains(spent))
        {
            return;
        }

        let mut parents = Vec::new();
        for child in 0..n {
            parents.clear();
            parents.extend(
                inputs_of(child..child + 1)
                    .iter()
                    .filter(|spent| block.contains(spent))
                    .map(|&spent| output_starts.partition_point(|&s| s <= spent) - 1),
            );
            parents.sort_unstable();
            parents.dedup();
            for &parent in &parents {
                self.lifts[child] |= compare_feerates(paid(child), paid(parent)).is_gt();
                Self::union(&mut self.roots, child, parent);
            }
            self.spending += u64::from(!parents.is_empty());
            self.parents.extend_from_slice(&parents);
            self.ends.push(self.parents.len());
        }

        // A root is its component's first transaction, so those before are settled. `local_index`
        // holds each component's latest member meanwhile.
        for tx in 0..n {
            let root = self.roots[self.roots[tx]];
            self.roots[tx] = root;
            if root != tx {
                self.next[self.local_index[root] as usize] = tx;
                self.lifts[root] |= self.lifts[tx];
            }
            self.local_index[root] = tx as u32;
        }

        for root in 0..n {
            if self.roots[root] != root || self.next[root] == root {
                continue;
            }
            self.members.clear();
            let mut tx = root;
            loop {
                self.members.push(tx);
                if self.next[tx] == tx {
                    break;
                }
                tx = self.next[tx];
            }
            // Where nobody pays more than a parent, the best order is by feerate and each is a
            // chunk; components too large for the best order keep the one they are given.
            if (self.lifts[root] || self.members.len() > ANCESTOR_MAX)
                && self.members.iter().any(|tx| asked.contains(tx))
            {
                self.linearize_component(fees, weights, &mut emit);
            }
        }
    }

    /// The chunks of the component in `members`.
    fn linearize_component(
        &mut self,
        fees: &[Sats],
        weights: &[Weight],
        emit: &mut impl FnMut(&[usize], (Sats, Weight)),
    ) {
        let Self {
            parents,
            ends,
            members,
            local_index,
            chunk,
            cluster,
            ..
        } = self;
        for (local, &tx) in members.iter().enumerate() {
            local_index[tx] = local as u32;
        }

        cluster.clear();
        for &tx in &*members {
            let first = if tx == 0 { 0 } else { ends[tx - 1] };
            cluster.push(
                fees[tx],
                weights[tx],
                parents[first..ends[tx]]
                    .iter()
                    .map(|&parent| CpfpClusterTxIndex::from(local_index[parent])),
            );
        }

        cluster.linearize(|txs, _| {
            chunk.clear();
            chunk.extend(txs.iter().map(|&local| members[u32::from(local) as usize]));
            let fee = chunk.iter().map(|&tx| fees[tx]).sum();
            let weight = chunk.iter().map(|&tx| weights[tx]).sum();
            emit(chunk, (fee, weight));
        });
    }

    /// The transactions spending an output of their own block, once computed.
    fn spending_in_block(&self) -> u64 {
        self.spending
    }

    /// Joins two components under the first transaction of both.
    fn union(roots: &mut [usize], left: usize, right: usize) {
        let left = Self::root(roots, left);
        let right = Self::root(roots, right);
        roots[left.max(right)] = left.min(right);
    }

    fn root(roots: &mut [usize], node: usize) -> usize {
        let mut root = node;
        while roots[root] != root {
            root = roots[root];
        }

        let mut current = node;
        while roots[current] != current {
            let next = roots[current];
            roots[current] = root;
            current = next;
        }
        root
    }
}
