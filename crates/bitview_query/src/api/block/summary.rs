use std::ops::Range;

use bitview_api::BlockTxSummary;
use bitview_cpfp::served_rate;
use bitview_plugin_transactions::BlockComponents;
use bitview_primitives::{
    Boolean, Height, Sats, SigOps, TxInIndex, TxIndex, TxOutIndex, TxVersion, Txid, Weight,
};
use vecdb::{PcoVec, ReadableVec, Ro, StorageMode, VecIndex};

use crate::{Error, OptionData, Query, ReadPin, Result, pin::block_span, read_range};

/// Those of mempool.space's transaction flags (`TransactionFlags` in its mempool.interfaces.ts) told by more than a
/// column; [`Query::flag_columns`] has the others.
mod bit {
    pub const RBF: u64 = 1 << 0;
    pub const NO_RBF: u64 = 1 << 1;
    pub const V1: u64 = 1 << 2;
    pub const V2: u64 = 1 << 3;
    pub const V3: u64 = 1 << 4;
    pub const CPFP_PARENT: u64 = 1 << 16;
    pub const CPFP_CHILD: u64 = 1 << 17;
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

        // A transaction's rate is its chunk's, or its own in none. Chunks are the stored ones':
        // the fee pass's linearization of each same-block component.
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
            asked.clone(),
            |chunk, (fee, weight)| {
                let rate = served_rate(fee, weight);
                for &tx in chunk.iter().filter(|&tx| asked.contains(tx)) {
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
            (&features.p2pk.flag, 1 << 8),
            (&features.p2ms.flag, 1 << 9),
            (&features.p2pkh.flag, 1 << 10),
            (&features.p2sh.flag, 1 << 11),
            (&features.p2wpkh.flag, 1 << 12),
            (&features.p2wsh.flag, 1 << 13),
            (&features.p2tr.flag, 1 << 14),
            (&features.post_quantum_script.flag, 1 << 15),
            (&features.op_return.flag, 1 << 24),
            (&features.fake_pubkey.flag, 1 << 25),
            (&features.inscription.flag, 1 << 26),
            (&features.fake_scripthash.flag, 1 << 27),
            (&features.annex.flag, 1 << 28),
            (&features.sighash_all.flag, 1 << 40),
            (&features.sighash_none.flag, 1 << 41),
            (&features.sighash_single.flag, 1 << 42),
            (&features.sighash_default.flag, 1 << 43),
            (&features.sighash_anyone_can_pay.flag, 1 << 44),
            (&classified.nonstandard.flag, 1 << 5),
            (&classified.fees.cpfp_parent.flag, bit::CPFP_PARENT),
            (&classified.fees.cpfp_child.flag, bit::CPFP_CHILD),
            (&classified.patterns.coinjoin.flag, 1 << 32),
            (&classified.patterns.consolidation.flag, 1 << 33),
            (&classified.patterns.batch_payout.flag, 1 << 34),
        ]
    }
}
