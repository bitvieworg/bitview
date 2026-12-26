use std::{cmp::Reverse, collections::BTreeMap, ops::Range};

use bitview_api::{DayTx, DayTxKind, DayTxKindTotal, DayTxSample, DayTxSpend, DayTxs};
use bitview_primitives::{Height, OutputType, Sats, TxIndex};
use vecdb::{ReadableVec, VecIndex};

use super::ResolvedPoint;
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
        let (txs, inputs, outputs, op_returns) =
            (&vecs.transactions, &vecs.inputs, &vecs.outputs, &vecs.op_return);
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
        // What a transaction spends from, sorted, and the addresses it sends to: each a type and the
        // number in it. An output without an address has a number of its own, so it is never spent from
        // and sent to at once.
        let (mut own, mut paid) = (Vec::new(), Vec::new());
        for height in asked.blocks().map(Height::from) {
            self.check_deadline()?;
            let time = vecs.blocks.timestamp.collect_one(height).data()?;
            // (Not `block_payments`: the lists it makes of a block's coins take 7 of 44 ms on a full day.)
            let tx_rows = block_txs(height)?;
            let in_rows = block_span(&inputs.first_txin_index, height, lengths, lengths.txin_index.to_usize())?;
            let out_rows = block_span(&outputs.first_txout_index, height, lengths, lengths.txout_index.to_usize())?;
            let op_return_rows =
                block_span(&op_returns.first_index, height, lengths, lengths.op_return_output_index.to_usize())?;

            let first_inputs = read_range(&txs.first_txin_index, tx_rows.clone())?;
            let first_outputs = read_range(&txs.first_txout_index, tx_rows.clone())?;
            let inscriptions = read_range(&txs.features.inscription.flag, tx_rows.clone())?;
            let spent = read_range(&inputs.row, in_rows.clone())?;
            let spent_numbers = read_range(&*inputs.type_index, in_rows.clone())?;
            let values = read_range(&outputs.value, out_rows.clone())?;
            let types = read_range(&outputs.output_type, out_rows.clone())?;
            let numbers = read_range(&outputs.type_index, out_rows.clone())?;
            let mut op_returns = read_range(&op_returns.to_tx_index, op_return_rows.clone())?
                .into_iter()
                .zip(read_range(&op_returns.kind, op_return_rows)?)
                .peekable();

            // Later ones that sent as little as the least of them don't get in.
            let least = largest.get(LARGEST - 1).map(|large| large.tx.sent);
            for (place, row) in tx_rows.enumerate() {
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

                let tx_inputs = first_inputs[place].to_usize()
                    ..first_inputs.get(place + 1).map_or(in_rows.end, |next| next.to_usize());
                let tx_outputs = first_outputs[place].to_usize()
                    ..first_outputs.get(place + 1).map_or(out_rows.end, |next| next.to_usize());
                own.clear();
                let mut input_value = Sats::ZERO;
                for input in tx_inputs.start - in_rows.start..tx_inputs.end - in_rows.start {
                    input_value += spent[input].value;
                    own.push((spent[input].output_type, spent_numbers[input]));
                }
                own.sort_unstable();
                paid.clear();
                let mut sent = Sats::ZERO;
                for output in tx_outputs.start - out_rows.start..tx_outputs.end - out_rows.start {
                    let to = (types[output], numbers[output]);
                    if to.0 != OutputType::OpReturn && own.binary_search(&to).is_err() {
                        sent += values[output];
                        if to.0.is_addr() {
                            paid.push(to);
                        }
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
                        inputs: tx_inputs,
                        outputs: tx_outputs,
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
