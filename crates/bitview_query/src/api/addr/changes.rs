//! What transactions did to an address's balance.

use std::ops::Range;

use bitview_plugin_indexer::overwritten_tx_index;
use bitview_primitives::{AddressBytes, Lengths, OutputType, Sats, Transaction, TxIndex, TxOut, TypeIndex};
use vecdb::{ReadableVec, VecIndex};

use crate::{Query, Result, api::block::AdjacentRows, read_sorted};

/// The inputs and outputs read at once, about 1 MB of them: huge transactions keep to it (one with more is read alone)
/// and stop at the request's deadline.
const ROWS_PER_PASS: usize = 65_536;

impl Query {
    /// What each of `txs`, sorted, paid the address less what it spent from it, by the address's number: no script and no
    /// address is compared.
    pub(super) fn addr_changes(
        &self,
        (kind, number): (OutputType, TypeIndex),
        txs: &[TxIndex],
        safe: Lengths,
    ) -> Result<Vec<i64>> {
        let vecs = self.indexer().vecs();
        let (columns, inputs, outputs) = (&vecs.transactions, &vecs.inputs, &vecs.outputs);
        let rows = txs.iter().map(|tx| tx.to_usize()).collect::<Vec<_>>();
        // Three waves, each asked for whole before it is read: where a transaction's inputs and outputs lie, whose they
        // are, and what the address's own are worth.
        let bounds = AdjacentRows::new(&rows, safe.tx_index.to_usize());
        columns.row.prefetch_all_at(bounds.as_slice());
        columns.first_txout_index.prefetch_all_at(bounds.as_slice());
        let first_inputs = read_sorted(&columns.row, bounds.as_slice())?
            .iter()
            .map(|row| row.first_txin_index.to_usize())
            .collect::<Vec<_>>();
        let first_outputs = read_sorted(&columns.first_txout_index, bounds.as_slice())?
            .iter()
            .map(|first| first.to_usize())
            .collect::<Vec<_>>();
        let spans = |firsts: &[usize], end: usize| {
            bounds.spans(&rows, firsts, end).map(|(first, end)| first..end).collect::<Vec<_>>()
        };
        let input_spans = spans(&first_inputs, safe.txin_index.to_usize());
        let output_spans = spans(&first_outputs, safe.txout_index.to_usize());

        let mut changes = vec![0; txs.len()];
        let mut start = 0;
        while start < txs.len() {
            self.check_deadline()?;
            let mut held = 0;
            let count = (input_spans[start..].iter().zip(&output_spans[start..]))
                .take_while(|(inputs, outputs)| {
                    let has_room = held < ROWS_PER_PASS;
                    held += inputs.len() + outputs.len();
                    has_room
                })
                .count();
            let pass = start..start + count;
            start = pass.end;
            let (input_spans, output_spans) = (&input_spans[pass.clone()], &output_spans[pass.clone()]);
            let changes = &mut changes[pass];
            let (input_rows, output_rows) = (flat(input_spans), flat(output_spans));

            inputs.row.prefetch_all_at(&input_rows);
            inputs.type_index.prefetch_all_at(&input_rows);
            outputs.output_type.prefetch_all_at(&output_rows);
            outputs.type_index.prefetch_all_at(&output_rows);
            let (spent_rows, spent) = (input_rows.iter().copied())
                .zip(read_sorted(&inputs.row, &input_rows)?)
                // (A coinbase's input spends nothing: its value is the greatest there is.)
                .filter(|(_, input)| input.output_type == kind && !input.value.is_max())
                .map(|(row, input)| (row, input.value))
                .unzip::<_, _, Vec<_>, Vec<_>>();
            let of_kind = (output_rows.iter().copied())
                .zip(read_sorted(&outputs.output_type, &output_rows)?)
                .filter(|&(_, output_type)| output_type == kind)
                .map(|(row, _)| row)
                .collect::<Vec<_>>();
            let paid_rows = (of_kind.iter().copied())
                .zip(read_sorted(&outputs.type_index, &of_kind)?)
                .filter(|&(_, owner)| owner == number)
                .map(|(row, _)| row)
                .collect::<Vec<_>>();
            outputs.value.prefetch_all_at(&paid_rows);

            let owners = read_sorted(&*inputs.type_index, &spent_rows)?;
            for ((&row, value), owner) in spent_rows.iter().zip(spent).zip(owners) {
                if owner == number {
                    changes[tx_of(input_spans, row)] -= sats(value);
                }
            }
            for (&row, value) in paid_rows.iter().zip(read_sorted(&outputs.value, &paid_rows)?) {
                changes[tx_of(output_spans, row)] += sats(value);
            }
        }
        for (change, &tx) in changes.iter_mut().zip(txs) {
            *change -= replaced(tx);
        }
        Ok(changes)
    }
}

/// What of a transaction's payment only replaces lost coins: two of 2010's coinbases overwrote an identical earlier one.
pub(super) fn replaced(tx: TxIndex) -> i64 {
    if overwritten_tx_index(tx).is_some() { sats(Sats::FIFTY_BTC) } else { 0 }
}

/// What a waiting transaction pays `addr` less what it spends from it, once all it spends is known.
pub(super) fn waiting_change(tx: &Transaction, addr: &AddressBytes) -> Option<i64> {
    let of_addr = |output: &TxOut| if output.addr_bytes().as_ref() == Some(addr) { sats(output.value) } else { 0 };
    let paid = tx.output.iter().map(of_addr).sum::<i64>();
    let spent = tx.input.iter().map(|input| input.prevout.as_ref().map(of_addr)).sum::<Option<i64>>()?;
    Some(paid - spent)
}

fn flat(spans: &[Range<usize>]) -> Vec<usize> {
    spans.iter().cloned().flatten().collect()
}

/// Which of `spans`, one after the other, holds `row`.
fn tx_of(spans: &[Range<usize>], row: usize) -> usize {
    spans.partition_point(|span| span.end <= row)
}

/// (Every bitcoin there will ever be is 2.1e15 satoshis.)
pub(super) fn sats(value: Sats) -> i64 {
    u64::from(value) as i64
}
