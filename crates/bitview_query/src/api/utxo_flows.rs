//! Where a point's coins went: from each type of output to each other.

use bitview_api::{PaidByType, TypeFlows, UtxoSetFlows};
use bitview_cohort::{OutputTypeId, SpendableType, SpendableTypeId};
use bitview_primitives::{Bitcoin, Height, OutputType, Sats, TypeIndex};
use vecdb::VecIndex;

use super::UtxoSetPoint;
use crate::{Error, Query, Result, pin::block_span, read_range};

const FROM: usize = SpendableTypeId::ALL.len();
const TO: usize = OutputTypeId::COUNT;

/// Sats by the type they were paid to, then those paid as fees.
type Paid = [u64; TO + 1];

/// An address: its type and its number in it. An output without one has a number of its own, so it is never spent from and
/// paid to at once.
type Address = (OutputType, TypeIndex);

/// What was spent of one type: what went back to its address, and the rest.
#[derive(Clone, Copy, Default)]
struct Spent {
    returned: u64,
    paid: Paid,
}

/// Shares what a payment's types give among what it pays, as much in all, in proportion and in whole sats: each type gives
/// all of its own, and each receiver gets no more nor less than it was paid.
fn share(gives: &[u64; FROM], mut paid: Paid, spent: &mut [Spent; FROM]) {
    let mut total: u64 = gives.iter().sum();
    for (&gives, spent) in gives.iter().zip(spent).filter(|(gives, _)| **gives > 0) {
        // The only type, or the last: all that is left.
        if gives == total {
            spent.paid.iter_mut().zip(paid).for_each(|(sum, paid)| *sum += paid);
            return;
        }
        let (mut reached, mut given) = (0, 0);
        for (sum, paid) in spent.paid.iter_mut().zip(&mut paid) {
            reached += u128::from(*paid);
            let part = (u128::from(gives) * reached / u128::from(total)) as u64 - given;
            given += part;
            *paid -= part;
            *sum += part;
        }
        total -= gives;
    }
}

fn btc(sats: u64) -> Bitcoin {
    Bitcoin::from(Sats::new(sats))
}

fn paid_by_type(paid: &[u64]) -> PaidByType {
    let to = |id: OutputTypeId| btc(paid[id.index()]);
    PaidByType {
        spendable: SpendableType::from_fn(|kind| to(OutputTypeId::Spendable(kind))),
        op_return: to(OutputTypeId::OpReturn),
    }
}

impl UtxoSetPoint {
    /// Where what blocks `first` through `last` spent went. What an address gets back in a payment, up to what it gave, is
    /// returned; only the rest is shared. Read a block at a time.
    pub fn flows(&self, q: &Query) -> Result<UtxoSetFlows> {
        let (vecs, lengths) = (q.indexer().vecs(), self.pin.lengths());
        let (txs, inputs, outputs) = (&vecs.transactions, &vecs.inputs, &vecs.outputs);
        let mut spent = [Spent::default(); FROM];
        let mut coinbase = [0; TO];
        // What each address gives in a payment, sorted.
        let mut own: Vec<(Address, u64)> = Vec::new();
        for height in (usize::from(self.first)..=usize::from(self.last)).map(Height::from) {
            q.check_deadline()?;
            let tx_rows = block_span(&txs.first_tx_index, height, lengths, lengths.tx_index.to_usize())?;
            let in_rows = block_span(&inputs.first_txin_index, height, lengths, lengths.txin_index.to_usize())?;
            let out_rows = block_span(&outputs.first_txout_index, height, lengths, lengths.txout_index.to_usize())?;
            let first_inputs = read_range(&txs.first_txin_index, tx_rows.clone())?;
            let first_outputs = read_range(&txs.first_txout_index, tx_rows)?;
            let given = read_range(&inputs.row, in_rows.clone())?;
            let given_numbers = read_range(&*inputs.type_index, in_rows.clone())?;
            let values = read_range(&outputs.value, out_rows.clone())?;
            let types = read_range(&outputs.output_type, out_rows.clone())?;
            let numbers = read_range(&outputs.type_index, out_rows.clone())?;

            for place in 0..first_inputs.len() {
                let tx_outputs = first_outputs[place].to_usize() - out_rows.start
                    ..first_outputs.get(place + 1).map_or(out_rows.end, |next| next.to_usize()) - out_rows.start;
                // (A block's first transaction is its coinbase.)
                if place == 0 {
                    for output in tx_outputs {
                        coinbase[OutputTypeId::from_output_type(types[output]).index()] += u64::from(values[output]);
                    }
                    continue;
                }
                let tx_inputs = first_inputs[place].to_usize() - in_rows.start
                    ..first_inputs.get(place + 1).map_or(in_rows.end, |next| next.to_usize()) - in_rows.start;

                let mut gives = [0; FROM];
                own.clear();
                for input in tx_inputs {
                    let (kind, value) = (given[input].output_type, u64::from(given[input].value));
                    gives[spendable(kind)?.index()] += value;
                    own.push(((kind, given_numbers[input]), value));
                }
                own.sort_unstable_by_key(|(address, _)| *address);
                own.dedup_by(|(address, value), (kept, sum)| {
                    let same = address == kept;
                    *sum += if same { *value } else { 0 };
                    same
                });

                let mut paid = [0; TO + 1];
                for output in tx_outputs {
                    let (kind, mut value) = (types[output], u64::from(values[output]));
                    if let Ok(at) = own.binary_search_by_key(&(kind, numbers[output]), |(address, _)| *address) {
                        let returned = value.min(own[at].1);
                        own[at].1 -= returned;
                        value -= returned;
                        let from = spendable(kind)?.index();
                        gives[from] -= returned;
                        spent[from].returned += returned;
                    }
                    paid[OutputTypeId::from_output_type(kind).index()] += value;
                }
                paid[TO] = (gives.iter().sum::<u64>())
                    .checked_sub(paid.iter().sum())
                    .ok_or(Error::Internal("a payment that pays more than it spends"))?;
                share(&gives, paid, &mut spent);
            }
        }

        Ok(UtxoSetFlows {
            first: self.first,
            last: self.last,
            hash: *self.hash(),
            date: self.date,
            from: SpendableType::from_fn(|kind| {
                let Spent { returned, paid } = &spent[kind.index()];
                TypeFlows {
                    spent: btc(returned + paid.iter().sum::<u64>()),
                    returned: btc(*returned),
                    fees: btc(paid[TO]),
                    to: paid_by_type(paid),
                }
            }),
            coinbase: paid_by_type(&coinbase),
        })
    }
}

/// The type of an output that was spent.
fn spendable(kind: OutputType) -> Result<SpendableTypeId> {
    SpendableTypeId::from_output_type(kind).ok_or(Error::Internal("a spent OP_RETURN"))
}
