//! Where a point's coins went: from each type of output to each other.

use std::ops::Range;

use bitview_api::{PaidByType, TypeFlows, UtxoSetFlows};
use bitview_cohort::{OutputTypeId, SpendableType, SpendableTypeId};
use bitview_primitives::{Bitcoin, Lengths, OutputType, Sats};

use super::{UtxoSetPoint, block::Address};
use crate::{Error, Query, Result};

const FROM: usize = SpendableTypeId::ALL.len();
const TO: usize = OutputTypeId::COUNT;

/// Sats by the type they were paid to, then those paid as fees.
type Paid = [u64; TO + 1];

/// What was spent of one type: what went back to its address, and the rest.
#[derive(Clone, Copy, Default)]
struct Spent {
    returned: u64,
    paid: Paid,
}

/// Where what some blocks spent went, and what their coinbases paid.
#[derive(Default)]
struct Flows {
    spent: [Spent; FROM],
    coinbase: [u64; TO],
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

impl Query {
    /// What an address gets back in a payment, up to what it gave, is returned; only the rest is shared.
    fn run_flows(&self, run: Range<usize>, lengths: Lengths) -> Result<Flows> {
        let payments = self.payments(run, lengths)?;
        let mut flows = Flows::default();
        // What each address gives in a payment, sorted.
        let mut own: Vec<(Address, u64)> = Vec::new();
        for payment in payments.iter() {
            if payment.is_coinbase {
                for ((kind, _), value) in payments.paid(&payment) {
                    flows.coinbase[OutputTypeId::from_output_type(kind).index()] += u64::from(value);
                }
                continue;
            }
            let mut gives = [0; FROM];
            own.clear();
            for (address, value) in payments.spent(&payment) {
                let value = u64::from(value);
                gives[spendable(address.0)?.index()] += value;
                own.push((address, value));
            }
            own.sort_unstable_by_key(|(address, _)| *address);
            own.dedup_by(|(address, value), (kept, sum)| {
                let same = address == kept;
                *sum += if same { *value } else { 0 };
                same
            });

            let mut paid = [0; TO + 1];
            for (address, value) in payments.paid(&payment) {
                let (kind, mut value) = (address.0, u64::from(value));
                if let Ok(at) = own.binary_search_by_key(&address, |(address, _)| *address) {
                    let returned = value.min(own[at].1);
                    own[at].1 -= returned;
                    value -= returned;
                    let from = spendable(kind)?.index();
                    gives[from] -= returned;
                    flows.spent[from].returned += returned;
                }
                paid[OutputTypeId::from_output_type(kind).index()] += value;
            }
            paid[TO] = (gives.iter().sum::<u64>())
                .checked_sub(paid.iter().sum())
                .ok_or(Error::Internal("a payment that pays more than it spends"))?;
            share(&gives, paid, &mut flows.spent);
        }
        Ok(flows)
    }
}

impl UtxoSetPoint {
    /// Where what blocks `first` through `last` spent went.
    pub fn flows(&self, q: &Query) -> Result<UtxoSetFlows> {
        let lengths = self.pin.lengths();
        let Flows { mut spent, mut coinbase } = Flows::default();
        for run in q.by_runs(self.blocks(), |run| q.run_flows(run, lengths))? {
            for (sum, run) in spent.iter_mut().zip(run.spent) {
                sum.returned += run.returned;
                sum.paid.iter_mut().zip(run.paid).for_each(|(sum, paid)| *sum += paid);
            }
            coinbase.iter_mut().zip(run.coinbase).for_each(|(sum, paid)| *sum += paid);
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
