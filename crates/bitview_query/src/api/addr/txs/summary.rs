use bitview_api::{AddressTxSummary, BlockTxIndex};
use bitview_primitives::{Address, TxIndex, Txid};
use vecdb::{ReadableVec, VecIndex};

use super::ResolvedAddrChainTxs;
use crate::{Error, OptionData, Query, ReadPin, Result, read_sorted};

impl Query {
    /// The address's newest `limit` confirmed transactions, or those before `last_seen`, to
    /// summarise. A pending `last_seen`, or one outside the address's history, leaves none; one
    /// neither confirmed nor pending is `UnknownAfterTxid`, as Esplora answers.
    pub fn resolve_addr_summary(
        &self,
        addr: &Address,
        last_seen: Option<Txid>,
        limit: usize,
    ) -> Result<ResolvedAddrChainTxs> {
        let resolved = self.resolve_addr_chain_txs(addr, last_seen, limit)?;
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
        self.addr_txs_summary_pinned(&resolved, &pin)
    }

    /// [`Self::addr_txs_summary`] under the pin the page was selected under.
    pub(super) fn addr_txs_summary_pinned(
        &self,
        resolved: &ResolvedAddrChainTxs,
        pin: &ReadPin,
    ) -> Result<Vec<AddressTxSummary>> {
        let Some((output_type, type_index, _)) = resolved.queried_addr else {
            return Ok(Vec::new());
        };
        let mut txindices = resolved.txindices.clone();
        if txindices.is_empty() {
            return Ok(Vec::new());
        }
        let safe = pin.lengths();
        // Oldest first, as the columns read.
        txindices.reverse();
        let txs: Vec<usize> = txindices.iter().map(|tx| tx.to_usize()).collect();
        let transactions = &self.indexer().vecs().transactions;
        let heights = self.confirmed_heights(&txindices)?;
        self.prefetch_confirmed_statuses(&heights);
        transactions.txid.prefetch_all_at(&txs);
        let changes = self.addr_changes((output_type, type_index), &txindices, safe)?;
        let statuses = self.confirmed_statuses_bounded(&heights, safe)?;
        let txids = read_sorted(&transactions.txid, &txs)?;

        let blocks: Vec<usize> = heights.iter().map(|height| height.to_usize()).collect();
        let first_txs: Vec<TxIndex> = read_sorted(&transactions.first_tx_index, &blocks)?;
        let mut summaries = (statuses.iter().enumerate())
            .map(|(i, status)| {
                Ok(AddressTxSummary {
                    txid: txids[i],
                    height: heights[i],
                    value: changes[i],
                    time: status.block_time.data()?,
                    tx_position: BlockTxIndex::from((txs[i] - first_txs[i].to_usize()) as u32),
                })
            })
            .collect::<Result<Vec<_>>>()?;
        summaries.reverse();
        Ok(summaries)
    }
}
