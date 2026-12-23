use std::ops::Range;

use bitview_api::BlockTxSummary;
use bitview_cpfp::served_rate;
use bitview_plugin_transactions::BlockComponents;
use bitview_primitives::{
    Boolean, Height, Sats, SigOps, TxInIndex, TxIndex, TxOutIndex, TxVersion, Txid, Weight,
};
use vecdb::{PcoVec, ReadableVec, Ro, StorageMode, VecIndex};

use crate::{Error, OptionData, Query, ReadPin, Result, pin::block_span, read_range};

/// mempool.space's transaction flag bits (`TransactionFlags` in its mempool.interfaces.ts).
mod bit {
    pub const RBF: u64 = 1 << 0;
    pub const NO_RBF: u64 = 1 << 1;
    pub const V1: u64 = 1 << 2;
    pub const V2: u64 = 1 << 3;
    pub const V3: u64 = 1 << 4;
    pub const NONSTANDARD: u64 = 1 << 5;
    pub const P2PK: u64 = 1 << 8;
    pub const P2MS: u64 = 1 << 9;
    pub const P2PKH: u64 = 1 << 10;
    pub const P2SH: u64 = 1 << 11;
    pub const P2WPKH: u64 = 1 << 12;
    pub const P2WSH: u64 = 1 << 13;
    pub const P2TR: u64 = 1 << 14;
    pub const POST_QUANTUM: u64 = 1 << 15;
    pub const CPFP_PARENT: u64 = 1 << 16;
    pub const CPFP_CHILD: u64 = 1 << 17;
    pub const OP_RETURN: u64 = 1 << 24;
    pub const FAKE_PUBKEY: u64 = 1 << 25;
    pub const INSCRIPTION: u64 = 1 << 26;
    pub const FAKE_SCRIPTHASH: u64 = 1 << 27;
    pub const ANNEX: u64 = 1 << 28;
    pub const COINJOIN: u64 = 1 << 32;
    pub const CONSOLIDATION: u64 = 1 << 33;
    pub const BATCH_PAYOUT: u64 = 1 << 34;
    pub const SIGHASH_ALL: u64 = 1 << 40;
    pub const SIGHASH_NONE: u64 = 1 << 41;
    pub const SIGHASH_SINGLE: u64 = 1 << 42;
    pub const SIGHASH_DEFAULT: u64 = 1 << 43;
    pub const SIGHASH_ACP: u64 = 1 << 44;
}

type Flag = <Ro as StorageMode>::Stored<PcoVec<TxIndex, Boolean>>;

impl Query {
    /// The block at `height`'s transactions in mempool.space's summary shape, from stored columns
    /// alone: no raw block read.
    pub(super) fn block_summary_at(
        &self,
        height: Height,
        pin: &ReadPin,
    ) -> Result<Vec<BlockTxSummary>> {
        let (first, count) = self.block_tx_range(height, pin)?;
        self.block_summaries(height, first..first + count, 0..count, pin)
    }

    /// One transaction of the block at `height` in the summary shape, `NotFound` when it holds
    /// none with `txid`, as mempool.space answers.
    pub(super) fn block_tx_summary_at(
        &self,
        height: Height,
        txid: &Txid,
        pin: &ReadPin,
    ) -> Result<BlockTxSummary> {
        let (first, count) = self.block_tx_range(height, pin)?;
        let block = first..first + count;
        // Among the block's own: the txid index keeps the first of two alike, and the coinbases of
        // blocks 91,842 and 91,880 repeat earlier ones.
        let place = read_range(&self.indexer().vecs().transactions.txid, block.clone())?
            .iter()
            .position(|own| own == txid)
            .ok_or_else(|| Error::NotFound("Transaction not found in summary".into()))?;
        self.block_summaries(height, block, place..place + 1, pin)?.pop().data()
    }

    /// The summaries of the transactions at `asked` among a block's, `block` being its rows.
    fn block_summaries(
        &self,
        height: Height,
        block: Range<usize>,
        asked: Range<usize>,
        pin: &ReadPin,
    ) -> Result<Vec<BlockTxSummary>> {
        let vecs = self.indexer().vecs();
        let transactions = &vecs.transactions;
        let paid = &self.plugins().transactions.fees.fee.tx;
        let lengths = pin.lengths();
        let txs = block.start + asked.start..block.start + asked.end;

        // The pages of some thirty columns are asked for together, then read.
        let rows: Vec<usize> = block.clone().collect();
        let flags = self.flag_columns();
        paid.prefetch_all_at(&rows);
        transactions.weight.prefetch_all_at(&rows);
        transactions.row.prefetch_all_at(&rows);
        transactions.first_txout_index.prefetch_all_at(&rows);
        transactions.txid.prefetch_all_at(&rows[asked.clone()]);
        transactions.tx_version.prefetch_all_at(&rows[asked.clone()]);
        for (flag, _) in flags {
            flag.prefetch_all_at(&rows[asked.clone()]);
        }

        let fees: Vec<Sats> = read_range(paid, block.clone())?;
        let weights: Vec<Weight> = read_range(&*transactions.weight, block.clone())?
            .into_iter()
            .map(Weight::from)
            .collect();
        // What feerates are measured over (Core's policy weight, as /cpfp and mempool.space).
        let (first_inputs, adjusted): (Vec<TxInIndex>, Vec<Weight>) =
            read_range(&transactions.row, block.clone())?
                .iter()
                .zip(&weights)
                .map(|(row, &weight)| {
                    let sigops = SigOps::from(row.total_sigop_cost);
                    (row.first_txin_index, sigops.adjust_weight(weight))
                })
                .unzip();
        let first_outputs: Vec<TxOutIndex> = read_range(&transactions.first_txout_index, block)?;
        let outputs_end = block_span(
            &vecs.outputs.first_txout_index,
            height,
            lengths,
            lengths.txout_index.to_usize(),
        )?
        .end;
        let outputs = |tx: usize| {
            let end = first_outputs.get(tx + 1).map_or(outputs_end, |next| next.to_usize());
            first_outputs[tx].to_usize()..end
        };
        let first_value = outputs(asked.start).start;
        let values: Vec<Sats> =
            read_range(&vecs.outputs.value, first_value..outputs(asked.end - 1).end)?;

        let txids = read_range(&transactions.txid, txs.clone())?;
        let versions = read_range(&transactions.tx_version, txs.clone())?;
        let mut summaries: Vec<BlockTxSummary> = asked
            .clone()
            .zip(txids)
            .zip(versions)
            .map(|((tx, txid), version)| {
                let outputs = outputs(tx);
                BlockTxSummary {
                    txid,
                    fee: fees[tx],
                    vsize: u64::from(weights[tx]) as f64 / 4.0,
                    value: values[outputs.start - first_value..outputs.end - first_value]
                        .iter()
                        .copied()
                        .sum(),
                    rate: served_rate(fees[tx], adjusted[tx]),
                    flags: match version {
                        TxVersion::ONE => bit::V1,
                        TxVersion::TWO => bit::V2,
                        TxVersion::THREE => bit::V3,
                        _ => 0,
                    },
                }
            })
            .collect();
        for (flag, mask) in flags {
            for (summary, set) in summaries.iter_mut().zip(read_range(flag, txs.clone())?) {
                summary.flags |= u64::from(set.is_true()) * mask;
            }
        }
        for summary in &mut summaries {
            summary.flags |= u64::from(summary.flags & bit::RBF == 0) * bit::NO_RBF;
        }

        // A transaction's rate is its own, or its chunk's where the chunk changed it: where its
        // stored CPFP bit is set, so the rate and the bits always agree. Chunks are the stored
        // ones': the fee pass's linearization of each same-block component.
        let changed = |summary: &BlockTxSummary| {
            summary.flags & (bit::CPFP_PARENT | bit::CPFP_CHILD) != 0
        };
        let changed: Vec<bool> = summaries.iter().map(changed).collect();
        if !changed.contains(&true) {
            return Ok(summaries);
        }
        let changed = |tx: usize| asked.contains(&tx) && changed[tx - asked.start];
        let inputs = block_span(
            &vecs.inputs.first_txin_index,
            height,
            lengths,
            lengths.txin_index.to_usize(),
        )?;
        let spent = read_range(&*vecs.inputs.txout_index, inputs.clone())?;
        BlockComponents::default().chunks(
            &first_inputs,
            &spent,
            inputs.start,
            &first_outputs,
            TxOutIndex::from(outputs_end),
            &fees,
            &adjusted,
            changed,
            |chunk, _| {
                let fee = chunk.iter().map(|&tx| fees[tx]).sum();
                let weight = chunk.iter().map(|&tx| adjusted[tx]).sum();
                let rate = served_rate(fee, weight);
                for &tx in chunk.iter().filter(|&&tx| changed(tx)) {
                    summaries[tx - asked.start].rate = rate;
                }
            },
        );
        Ok(summaries)
    }

    /// The stored flags that are mempool.space's, each with its bit there.
    fn flag_columns(&self) -> [(&Flag, u64); 25] {
        let features = &self.indexer().vecs().transactions.features;
        let classified = &self.plugins().transactions;
        [
            (&features.rbf_signaling.flag, bit::RBF),
            (&features.p2pk.flag, bit::P2PK),
            (&features.p2ms.flag, bit::P2MS),
            (&features.p2pkh.flag, bit::P2PKH),
            (&features.p2sh.flag, bit::P2SH),
            (&features.p2wpkh.flag, bit::P2WPKH),
            (&features.p2wsh.flag, bit::P2WSH),
            (&features.p2tr.flag, bit::P2TR),
            (&features.post_quantum_script.flag, bit::POST_QUANTUM),
            (&features.op_return.flag, bit::OP_RETURN),
            (&features.fake_pubkey.flag, bit::FAKE_PUBKEY),
            (&features.inscription.flag, bit::INSCRIPTION),
            (&features.fake_scripthash.flag, bit::FAKE_SCRIPTHASH),
            (&features.annex.flag, bit::ANNEX),
            (&features.sighash_all.flag, bit::SIGHASH_ALL),
            (&features.sighash_none.flag, bit::SIGHASH_NONE),
            (&features.sighash_single.flag, bit::SIGHASH_SINGLE),
            (&features.sighash_default.flag, bit::SIGHASH_DEFAULT),
            (&features.sighash_anyone_can_pay.flag, bit::SIGHASH_ACP),
            (&classified.nonstandard.flag, bit::NONSTANDARD),
            (&classified.fees.cpfp_parent.flag, bit::CPFP_PARENT),
            (&classified.fees.cpfp_child.flag, bit::CPFP_CHILD),
            (&classified.patterns.coinjoin.flag, bit::COINJOIN),
            (&classified.patterns.consolidation.flag, bit::CONSOLIDATION),
            (&classified.patterns.batch_payout.flag, bit::BATCH_PAYOUT),
        ]
    }
}
