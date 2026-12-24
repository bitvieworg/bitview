use std::ops::Range;

use bitview_primitives::{Height, Lengths, OutputType, Sats, TypeIndex};
use vecdb::VecIndex;

use crate::{Query, Result, pin::block_span, read_range};

/// An address: its type and its number in it. An output without one has a number of its own, so it is never spent from and
/// paid to at once.
pub(crate) type Address = (OutputType, TypeIndex);

/// What an input spends, or an output pays.
#[derive(Clone, Copy)]
pub(crate) struct Coin {
    pub address: Address,
    pub value: Sats,
}

/// The inputs or the outputs of a block's transactions.
pub(crate) struct Coins {
    /// Where each transaction's begin among the chain's, and where the last one's end.
    bounds: Vec<usize>,
    coins: Vec<Coin>,
}

impl Coins {
    fn new<I: VecIndex>(firsts: Vec<I>, rows: Range<usize>, coins: impl Iterator<Item = Coin>) -> Self {
        let bounds = firsts.into_iter().map(|first| first.to_usize()).chain([rows.end]);
        Self { bounds: bounds.collect(), coins: coins.collect() }
    }

    /// Where those of the transaction at `place` in the block are among the chain's.
    pub fn rows(&self, place: usize) -> Range<usize> {
        self.bounds[place]..self.bounds[place + 1]
    }

    pub fn of(&self, place: usize) -> &[Coin] {
        let Range { start, end } = self.rows(place);
        &self.coins[start - self.bounds[0]..end - self.bounds[0]]
    }
}

/// What each of a block's transactions spends and pays, by its place in the block. The first is the coinbase, whose one
/// input spends nothing: a number that isn't an amount.
pub(crate) struct BlockPayments {
    /// Where its transactions are among the chain's.
    pub txs: Range<usize>,
    pub inputs: Coins,
    pub outputs: Coins,
}

impl BlockPayments {
    /// What the transaction at `place` pays others: its outputs but those to an address it spends from and `OP_RETURN` ones.
    /// `own` is room for the addresses it spends from.
    pub fn to_others<'a>(&'a self, place: usize, own: &'a mut Vec<Address>) -> impl Iterator<Item = &'a Coin> {
        own.clear();
        own.extend(self.inputs.of(place).iter().map(|coin| coin.address));
        own.sort_unstable();
        self.outputs.of(place).iter().filter(move |Coin { address, .. }| {
            address.0 != OutputType::OpReturn && own.binary_search(address).is_err()
        })
    }
}

impl Query {
    /// The payments of the block at `height`, which `lengths` hold.
    pub(crate) fn block_payments(&self, height: Height, lengths: Lengths) -> Result<BlockPayments> {
        let vecs = self.indexer().vecs();
        let (transactions, inputs, outputs) = (&vecs.transactions, &vecs.inputs, &vecs.outputs);
        let txs = block_span(&transactions.first_tx_index, height, lengths, lengths.tx_index.to_usize())?;
        let in_rows = block_span(&inputs.first_txin_index, height, lengths, lengths.txin_index.to_usize())?;
        let out_rows = block_span(&outputs.first_txout_index, height, lengths, lengths.txout_index.to_usize())?;

        let spent = read_range(&inputs.row, in_rows.clone())?;
        let spent_numbers = read_range(&*inputs.type_index, in_rows.clone())?;
        let values = read_range(&outputs.value, out_rows.clone())?;
        let types = read_range(&outputs.output_type, out_rows.clone())?;
        let numbers = read_range(&outputs.type_index, out_rows.clone())?;
        Ok(BlockPayments {
            inputs: Coins::new(
                read_range(&transactions.first_txin_index, txs.clone())?,
                in_rows,
                (spent.into_iter().zip(spent_numbers))
                    .map(|(spent, number)| Coin { address: (spent.output_type, number), value: spent.value }),
            ),
            outputs: Coins::new(
                read_range(&transactions.first_txout_index, txs.clone())?,
                out_rows,
                (types.into_iter().zip(numbers).zip(values)).map(|(address, value)| Coin { address, value }),
            ),
            txs,
        })
    }
}
