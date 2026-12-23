use bitview_api::{AddressTxSummary, BlockTxIndex};
use bitview_primitives::{Address, OutputType, Sats, TxIndex, Txid, TypeIndex};
use vecdb::{ReadableVec, VecIndex};

use super::ResolvedAddrChainTxs;
use crate::{Error, OptionData, Query, Result, api::block::AdjacentRows, read_sorted};

/// The inputs or outputs read at once, about 1 MB of them: a page of huge transactions keeps to it
/// (one with more is read alone) and stops at its deadline.
const ROWS_PER_PASS: usize = 65_536;

impl Query {
    /// The address's newest `limit` confirmed transactions, or those before `last_seen`, to
    /// summarise. A pending `last_seen`, or one outside the address's history, leaves none; one
    /// neither confirmed nor pending is `UnknownAfterTxid`, as Esplora answers.
    pub fn resolve_addr_summary(
        &self,
        addr: &Address,
        last_seen: Option<Txid>,
        limit: usize,
        want_body: bool,
    ) -> Result<ResolvedAddrChainTxs> {
        let resolved = self.resolve_addr_chain_txs(addr, last_seen, limit, want_body)?;
        if let Some(txid) = last_seen
            && resolved.txindices.is_empty()
        {
            self.check_seen(&txid)?;
        }
        Ok(resolved)
    }

    /// `UnknownAfterTxid` for a transaction neither confirmed nor pending.
    fn check_seen(&self, txid: &Txid) -> Result<()> {
        let (mempool, pin) = self.mempool_then_pin()?;
        let error = match self.resolve_tx_index_bounded(txid, &pin) {
            Ok(_) => return Ok(()),
            Err(Error::UnknownTxid) => Error::UnknownAfterTxid,
            Err(error) if Self::pool_answers(&error, &pin) => error,
            Err(error) => return Err(error),
        };
        match self.pending_view(mempool.as_deref(), &pin)? {
            Some((mempool, view)) if mempool.is_pending(txid, &view)? => Ok(()),
            Some((_, view)) => Err(Self::unanswered(error, &view, txid)),
            None => Err(error),
        }
    }

    /// The page's transactions, newest first, each with what it did to the address's balance: from
    /// the outputs it made and those its inputs spent, never the transactions' bodies.
    pub fn addr_txs_summary(
        &self,
        mut resolved: ResolvedAddrChainTxs,
    ) -> Result<Vec<AddressTxSummary>> {
        let pin = self.page_pin(&mut resolved)?;
        let ResolvedAddrChainTxs {
            mut txindices,
            prefetched_statuses,
            queried_addr: Some((output_type, type_index, _)),
            ..
        } = resolved
        else {
            return Ok(Vec::new());
        };
        if txindices.is_empty() {
            return Ok(Vec::new());
        }
        let safe = pin.lengths();
        let statuses = match prefetched_statuses {
            Some(statuses) => statuses,
            None => self.prefetch_tx_rows_and_statuses(&txindices, safe)?.0,
        };
        // Oldest first, as the columns read.
        txindices.reverse();
        let txs: Vec<usize> = txindices.iter().map(|tx| tx.to_usize()).collect();
        let bounds = AdjacentRows::new(&txs, safe.tx_index.to_usize());
        let vecs = self.indexer().vecs();
        let (transactions, inputs, outputs) = (&vecs.transactions, &vecs.inputs, &vecs.outputs);
        transactions.txid.prefetch_all_at(&txs);
        transactions.first_txout_index.prefetch_all_at(bounds.as_slice());
        let first_inputs = read_sorted(&transactions.first_txin_index, bounds.as_slice())?;
        let first_outputs = read_sorted(&transactions.first_txout_index, bounds.as_slice())?;
        let txids = read_sorted(&transactions.txid, &txs)?;

        let mut received = vec![Sats::ZERO; txs.len()];
        self.sum_addr_values(
            bounds.spans(&txs, &first_outputs, safe.txout_index),
            (&outputs.output_type, &outputs.type_index, &outputs.value),
            (output_type, type_index),
            &mut received,
        )?;
        let mut spent = vec![Sats::ZERO; txs.len()];
        self.sum_addr_values(
            bounds.spans(&txs, &first_inputs, safe.txin_index),
            (&inputs.output_type, &*inputs.type_index, &inputs.value),
            (output_type, type_index),
            &mut spent,
        )?;

        // Each block once: a page often holds several transactions of one.
        let mut blocks: Vec<usize> = Vec::new();
        for status in &statuses {
            let height = status.block_height.data()?.to_usize();
            if blocks.last() != Some(&height) {
                blocks.push(height);
            }
        }
        let first_txs: Vec<TxIndex> = read_sorted(&transactions.first_tx_index, &blocks)?;
        let mut block = 0;
        let mut summaries = Vec::with_capacity(txs.len());
        for (i, status) in statuses.iter().enumerate() {
            let height = status.block_height.data()?;
            if blocks[block] != height.to_usize() {
                block += 1;
            }
            summaries.push(AddressTxSummary {
                txid: txids[i],
                height,
                value: u64::from(received[i]).cast_signed() - u64::from(spent[i]).cast_signed(),
                time: status.block_time.data()?,
                tx_position: BlockTxIndex::from((txs[i] - first_txs[block].to_usize()) as u32),
            });
        }
        summaries.reverse();
        Ok(summaries)
    }

    /// Adds to each transaction's entry of `sums` the values of the rows of its span that are the
    /// address's: a row's type is read first, its index where the type is the address's, its value
    /// where both are.
    fn sum_addr_values<I: VecIndex>(
        &self,
        spans: impl Iterator<Item = (I, I)>,
        (output_type, type_index, value): (
            &impl ReadableVec<I, OutputType>,
            &impl ReadableVec<I, TypeIndex>,
            &impl ReadableVec<I, Sats>,
        ),
        addr: (OutputType, TypeIndex),
        sums: &mut [Sats],
    ) -> Result<()> {
        let mut rows = Vec::new();
        let mut spans = spans.enumerate().peekable();
        while let Some((tx, (first, next))) = spans.next() {
            rows.extend((first.to_usize()..next.to_usize()).map(|row| (row, tx)));
            if rows.len() < ROWS_PER_PASS && spans.peek().is_some() {
                continue;
            }
            self.check_deadline()?;
            retain_equal(&mut rows, output_type, addr.0)?;
            retain_equal(&mut rows, type_index, addr.1)?;
            for (&(_, tx), value) in rows.iter().zip(read_sorted(value, &places(&rows))?) {
                sums[tx] += value;
            }
            rows.clear();
        }
        Ok(())
    }
}

/// Keeps the `rows` (a column's row, and its transaction's place) whose value is `wanted`.
fn retain_equal<I: VecIndex, T: vecdb::VecValue + PartialEq>(
    rows: &mut Vec<(usize, usize)>,
    column: &impl ReadableVec<I, T>,
    wanted: T,
) -> Result<()> {
    let mut values = read_sorted(column, &places(rows))?.into_iter();
    rows.retain(|_| values.next().as_ref() == Some(&wanted));
    Ok(())
}

fn places(rows: &[(usize, usize)]) -> Vec<usize> {
    rows.iter().map(|&(row, _)| row).collect()
}
