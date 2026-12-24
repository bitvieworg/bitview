use std::{cmp::Reverse, collections::BTreeMap, ops::Range};

use bitview_api::{DayTx, DayTxKind, DayTxKindTotal, DayTxSample, DayTxSpend, DayTxs};
use bitview_primitives::{Height, Sats, TxIndex};
use vecdb::{ReadableVec, VecIndex};

use super::{ResolvedPoint, block::Coin};
use crate::{OptionData, Query, Result, pin::block_span, read_range};

/// The most transactions a day's sample holds.
const SAMPLE: usize = 4_000;
const LARGEST: usize = 150;

/// One of the largest so far, with where its inputs and outputs are.
struct Large {
    tx: DayTx,
    inputs: Range<usize>,
    outputs: Range<usize>,
}

impl Query {
    /// Read a block at a time: of a day's transactions, a million on a busy one, only those the
    /// answer lists are kept.
    pub fn day_txs(&self, asked: &ResolvedPoint) -> Result<DayTxs> {
        let (vecs, lengths) = (self.indexer().vecs(), asked.pin.lengths());
        let (txs, op_returns) = (&vecs.transactions, &vecs.op_return);
        let block_txs = |height| {
            block_span(&txs.first_tx_index, height, lengths, lengths.tx_index.to_usize())
        };
        // (Each block's first transaction is its coinbase.)
        let count = block_txs(asked.last)?.end - block_txs(asked.first)?.start - asked.blocks().len();
        let every = count.div_ceil(SAMPLE).max(1);

        let mut kinds = DayTxKind::ALL.map(|kind| DayTxKindTotal { kind, count: 0, sent: Sats::ZERO });
        let mut sample = DayTxSample::default();
        let mut largest: Vec<Large> = Vec::new();
        let mut seen = 0_usize;
        // The addresses a transaction spends from, and those it sends to.
        let (mut own, mut paid) = (Vec::new(), Vec::new());
        for height in asked.blocks().map(Height::from) {
            self.check_deadline()?;
            let time = vecs.blocks.timestamp.collect_one(height).data()?;
            let payments = self.block_payments(height, lengths)?;
            let op_return_rows =
                block_span(&op_returns.first_index, height, lengths, lengths.op_return_output_index.to_usize())?;

            let inscriptions = read_range(&txs.features.inscription.flag, payments.txs.clone())?;
            let mut op_returns = read_range(&op_returns.to_tx_index, op_return_rows.clone())?
                .into_iter()
                .zip(read_range(&op_returns.kind, op_return_rows)?)
                .peekable();

            // Later ones that sent as little as the least of them don't get in.
            let least = largest.get(LARGEST - 1).map(|large| large.tx.sent);
            for (place, row) in payments.txs.clone().enumerate() {
                let (mut token, mut op_return) = (false, false);
                while let Some((_, kind)) = op_returns.next_if(|&(tx, _)| tx.to_usize() == row) {
                    op_return = true;
                    token |= kind.is_token();
                }
                if place == 0 {
                    continue;
                }
                let kind = if token {
                    DayTxKind::Token
                } else if inscriptions[place].is_true() {
                    DayTxKind::Inscription
                } else if op_return {
                    DayTxKind::OpReturn
                } else {
                    DayTxKind::Plain
                };

                let input_value = payments.inputs.of(place).iter().map(|coin| coin.value).sum();
                paid.clear();
                let mut sent = Sats::ZERO;
                for &Coin { address, value } in payments.to_others(place, &mut own) {
                    sent += value;
                    if address.0.is_addr() {
                        paid.push(address);
                    }
                }
                paid.sort_unstable();
                paid.dedup();

                let (tx_index, addresses) = (TxIndex::from(row), paid.len());
                let total = &mut kinds[kind as usize];
                total.count += 1;
                total.sent += sent;
                seen += 1;
                if seen.is_multiple_of(every) {
                    sample.tx_index.push(tx_index);
                    sample.kind.push(kind);
                    sample.time.push(time);
                    sample.sent.push(sent);
                    sample.addresses.push(addresses);
                }
                if least.is_none_or(|least| sent > least) {
                    largest.push(Large {
                        tx: DayTx { tx_index, kind, time, sent, addresses, input_value, spends: Vec::new() },
                        inputs: payments.inputs.rows(place),
                        outputs: payments.outputs.rows(place),
                    });
                }
            }
            largest.sort_unstable_by_key(|large| (Reverse(large.tx.sent), large.tx.tx_index));
            largest.truncate(LARGEST);
        }

        Ok(DayTxs {
            first: asked.first,
            last: asked.last(),
            count,
            sent: kinds.iter().map(|total| total.sent).sum(),
            kinds: kinds.into(),
            every,
            sample,
            largest: self.link_spends(largest)?,
        })
    }

    /// Says of each which others of them it spends outputs of.
    fn link_spends(&self, largest: Vec<Large>) -> Result<Vec<DayTx>> {
        let inputs = &self.indexer().vecs().inputs;
        let mut made: Vec<_> =
            largest.iter().map(|large| (large.outputs.clone(), large.tx.tx_index)).collect();
        made.sort_unstable_by_key(|(outputs, _)| outputs.start);
        (largest.into_iter())
            .map(|Large { mut tx, inputs: rows, .. }| {
                self.check_deadline()?;
                let outputs = read_range(&*inputs.txout_index, rows.clone())?;
                let mut spends = BTreeMap::new();
                for (output, spent) in outputs.into_iter().zip(read_range(&inputs.row, rows)?) {
                    let output = output.to_usize();
                    let after = made.partition_point(|(outputs, _)| outputs.start <= output);
                    if let Some((outputs, maker)) = made[..after].last()
                        && outputs.contains(&output)
                    {
                        *spends.entry(*maker).or_insert(Sats::ZERO) += spent.value;
                    }
                }
                tx.spends = (spends.into_iter())
                    .map(|(tx_index, value)| DayTxSpend { tx_index, value })
                    .collect();
                Ok(tx)
            })
            .collect()
    }
}
