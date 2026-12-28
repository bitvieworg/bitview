use bitview_api::{BlockSent, SentTo};
use bitview_primitives::{Height, OutputType, Sats, TxIndex, VSize};
use rustc_hash::FxHashMap;
use vecdb::ReadableVec;

use super::info::row_price;
use crate::{OptionData, Query, ReadPin, Result, read_range};

impl Query {
    pub(super) fn block_sent_at(&self, height: Height, pin: &ReadPin) -> Result<BlockSent> {
        let transactions = &self.indexer().vecs().transactions;
        let row = self.plugins().blocks_v1.rows.collect_one(height).data()?;
        let block = usize::from(height);
        let payments = self.payments(block..block + 1, pin.lengths())?;
        // (Its first transaction is its coinbase.)
        let txs = payments.txs.start + 1..payments.txs.end;

        let count = txs.len();
        let (mut inputs, mut to, mut sent, mut sender) = (
            Vec::with_capacity(count),
            Vec::with_capacity(count),
            Vec::with_capacity(count),
            Vec::with_capacity(count),
        );
        let (mut own, mut senders) = (Vec::new(), FxHashMap::default());
        for payment in payments.iter().filter(|payment| !payment.is_coinbase) {
            let sats = payments.sent(&payment, &mut own);
            // What others didn't get, and isn't in an `OP_RETURN`, went back.
            let returned = payments.paid(&payment).any(|(address, value)| address.0 != OutputType::OpReturn && !value.is_zero());
            to.push(match (sats.is_zero(), returned) {
                (false, _) => SentTo::Others,
                (true, true) => SentTo::Itself,
                (true, false) => SentTo::Nobody,
            });
            sent.push(sats);
            inputs.push(payment.inputs.len());
            let next = senders.len();
            let (first, _) = payments.spent(&payment).next().data()?;
            sender.push(*senders.entry(first).or_insert(next));
        }

        Ok(BlockSent {
            height,
            time: self.indexer().vecs().blocks.timestamp.collect_one(height).data()?,
            price: row_price(&row),
            reward: Sats::from(row.reward),
            first_tx_index: TxIndex::from(payments.txs.start),
            fee: read_range(&self.plugins().transactions.fees.fee.tx, txs.clone())?,
            vsize: read_range(&*transactions.weight, txs.clone())?.into_iter().map(VSize::from).collect(),
            inputs,
            op_return: (read_range(&transactions.features.op_return.flag, txs)?.into_iter())
                .map(|flag| flag.is_true())
                .collect(),
            to,
            sent,
            sender,
        })
    }
}
