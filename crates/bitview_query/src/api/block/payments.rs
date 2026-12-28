use std::ops::Range;

use bitview_plugin_indexer::InputRow;
use bitview_primitives::{Height, Lengths, OutputType, Sats, TxIndex, TxOutIndex, TypeIndex};
use vecdb::VecIndex;

use crate::{Query, Result, pin::blocks_span, read_range};

/// Blocks read at a time. Opening a column costs as much as reading some thousand rows of it, so a block at a time is slow.
const RUN: usize = 4;

/// An address: its type and its number in it. An output without one has a number of its own, so it is never spent from and
/// paid to at once.
pub(crate) type Address = (OutputType, TypeIndex);

/// The most pairs of an input and an output that are compared as they lie: beyond, the inputs are put in order first, so that
/// no payment costs its inputs times its outputs.
const FEW_PAIRS: usize = 1_024;

/// A transaction of [`Payments`].
pub(crate) struct Payment {
    /// Which of the run's blocks it is in.
    pub block: usize,
    /// Whether it is that block's first, the miner's own. Its one input spends nothing: the value there isn't an amount.
    pub is_coinbase: bool,
    /// Its number in the chain.
    pub row: usize,
    /// Where its inputs and outputs are in the columns.
    pub inputs: Range<usize>,
    pub outputs: Range<usize>,
}

/// What the transactions of a run of blocks spend and pay: the columns that say it, as they lie.
pub(crate) struct Payments {
    /// Where its transactions, inputs and outputs are among the chain's.
    pub txs: Range<usize>,
    pub in_rows: Range<usize>,
    pub out_rows: Range<usize>,
    coinbases: Vec<TxIndex>,
    /// The transaction each input is of.
    input_txs: Vec<TxIndex>,
    first_outputs: Vec<TxOutIndex>,
    spent: Vec<InputRow>,
    spent_numbers: Vec<TypeIndex>,
    values: Vec<Sats>,
    types: Vec<OutputType>,
    numbers: Vec<TypeIndex>,
}

impl Payments {
    /// Each in the chain's order, the coinbases too.
    pub fn iter(&self) -> impl Iterator<Item = Payment> {
        let output = |place: usize| {
            self.first_outputs.get(place).map_or(self.out_rows.end, |first| first.to_usize()) - self.out_rows.start
        };
        let (mut begun, mut input) = (0, 0);
        self.txs.clone().enumerate().map(move |(place, row)| {
            let is_coinbase = self.coinbases.get(begun).is_some_and(|first| first.to_usize() == row);
            begun += usize::from(is_coinbase);
            let first = input;
            input += self.input_txs[first..].iter().take_while(|tx| tx.to_usize() == row).count();
            Payment { block: begun - 1, is_coinbase, row, inputs: first..input, outputs: output(place)..output(place + 1) }
        })
    }

    /// What it spends, each with the address it comes from.
    pub fn spent(&self, payment: &Payment) -> impl Iterator<Item = (Address, Sats)> {
        (self.spent[payment.inputs.clone()].iter().zip(&self.spent_numbers[payment.inputs.clone()]))
            .map(|(spent, &number)| ((spent.output_type, number), spent.value))
    }

    /// Its outputs, each with the address it goes to.
    pub fn paid(&self, payment: &Payment) -> impl Iterator<Item = (Address, Sats)> {
        (self.output_types(payment).iter().zip(&self.numbers[payment.outputs.clone()]))
            .zip(&self.values[payment.outputs.clone()])
            .map(|((&kind, &number), &value)| ((kind, number), value))
    }

    pub fn output_types(&self, payment: &Payment) -> &[OutputType] {
        &self.types[payment.outputs.clone()]
    }

    /// All it pays but what goes to an address it spends from and in `OP_RETURN`s. `own` is room for the addresses it spends
    /// from.
    pub fn sent(&self, payment: &Payment, own: &mut Vec<Address>) -> Sats {
        if payment.inputs.len() * payment.outputs.len() <= FEW_PAIRS {
            let spent = &self.spent[payment.inputs.clone()];
            let numbers = &self.spent_numbers[payment.inputs.clone()];
            return self.paid_but(payment, |(kind, number)| {
                numbers.iter().zip(spent).any(|(&own, spent)| own == number && spent.output_type == kind)
            });
        }
        own.clear();
        own.extend(self.spent(payment).map(|(address, _)| address));
        own.sort_unstable();
        self.paid_but(payment, |address| own.binary_search(&address).is_ok())
    }

    fn paid_but(&self, payment: &Payment, is_own: impl Fn(Address) -> bool) -> Sats {
        self.paid(payment)
            .filter(|&(address, _)| address.0 != OutputType::OpReturn && !is_own(address))
            .map(|(_, value)| value)
            .sum()
    }
}

impl Query {
    /// What `read` makes of `blocks`, a run of a few at a time, in the chain's order.
    pub(crate) fn by_runs<T>(&self, blocks: Range<usize>, mut read: impl FnMut(Range<usize>) -> Result<T>) -> Result<Vec<T>> {
        blocks
            .clone()
            .step_by(RUN)
            .map(|start| {
                self.check_deadline()?;
                read(start..blocks.end.min(start + RUN))
            })
            .collect()
    }

    /// The payments of `blocks`, which `lengths` hold.
    pub(crate) fn payments(&self, blocks: Range<usize>, lengths: Lengths) -> Result<Payments> {
        let vecs = self.indexer().vecs();
        let (transactions, inputs, outputs) = (&vecs.transactions, &vecs.inputs, &vecs.outputs);
        let coinbases = read_range(&transactions.first_tx_index, blocks.clone())?;
        let blocks = Height::from(blocks.start)..Height::from(blocks.end);
        let txs = blocks_span(&transactions.first_tx_index, blocks.clone(), lengths, lengths.tx_index.to_usize())?;
        let in_rows = blocks_span(&inputs.first_txin_index, blocks.clone(), lengths, lengths.txin_index.to_usize())?;
        let out_rows = blocks_span(&outputs.first_txout_index, blocks, lengths, lengths.txout_index.to_usize())?;
        Ok(Payments {
            coinbases,
            input_txs: read_range(&inputs.tx_index, in_rows.clone())?,
            first_outputs: read_range(&transactions.first_txout_index, txs.clone())?,
            spent: read_range(&inputs.row, in_rows.clone())?,
            spent_numbers: read_range(&*inputs.type_index, in_rows.clone())?,
            values: read_range(&outputs.value, out_rows.clone())?,
            types: read_range(&outputs.output_type, out_rows.clone())?,
            numbers: read_range(&outputs.type_index, out_rows.clone())?,
            txs,
            in_rows,
            out_rows,
        })
    }
}
