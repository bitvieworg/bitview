use std::slice;

use bitview_error::{Error, Result};
use bitview_store::Store;
use bitview_primitives::{TxIndex, Txid, TxidPrefix};
use rayon::join;
use tracing::error;
use vecdb::likely;

use self::analysis::TransactionAnalysis;
use super::{
    BlockProcessor,
    rows::{Rows, columns},
    txin::{self, InputSource},
    txout::{self, BlockAddresses, ProcessedOutput},
};
use crate::{Vecs, constants::overwritten_tx_index, stores::TransactionStoresMut};

pub mod analysis;
pub mod computed;

pub use computed::ComputedTx;

impl<'a> BlockProcessor<'a> {
    pub fn compute_txids(&self) -> Result<Vec<ComputedTx<'a>>> {
        let base_tx_index = self.lengths.tx_index;

        // The reader hashed the txids: a plain pass, no parallel region on the indexing path.
        let mut txs = self
            .block
            .txdata
            .iter()
            .enumerate()
            .map(|(index, tx)| {
                let (btc_txid, base_size, total_size) = self.block.compute_txid_and_sizes(index);
                let txid = Txid::from(btc_txid);
                let tx_index = base_tx_index + TxIndex::from(index);

                // Only debug builds check: in release it measured +115% indexing.
                if cfg!(debug_assertions)
                    && let Some(prev_tx_index) = self.stores.tx_index(&TxidPrefix::from(&txid))?
                {
                    self.validate_txid_collision(tx_index, prev_tx_index)?;
                }

                Ok(ComputedTx::new(tx_index, tx, txid, base_size, total_size))
            })
            .collect::<Result<Vec<_>>>()?;

        ComputedTx::set_block_offsets(&mut txs);
        Ok(txs)
    }

    /// A txid prefix already stored is the same transaction or the original of a BIP30 duplicate.
    fn validate_txid_collision(&self, tx_index: TxIndex, prev_tx_index: TxIndex) -> Result<()> {
        if tx_index == prev_tx_index || overwritten_tx_index(tx_index) == Some(prev_tx_index) {
            return Ok(());
        }
        error!(
            height = ?self.height,
            ?tx_index,
            ?prev_tx_index,
            "Txid prefix collision"
        );
        Err(Error::Internal("Txid prefix collision"))
    }

    /// Finalizes outputs/inputs while, beside it, the transactions are analyzed and the block's
    /// rows made, then appends the rows. The analysis reads the outputs as resolved, before
    /// finalization rewrites them: from a copy in `analyzed_outputs`.
    pub fn analyze_and_finalize_transactions(
        &mut self,
        txs: &[ComputedTx<'_>],
        txouts: &mut [ProcessedOutput],
        analyzed_outputs: &mut Vec<ProcessedOutput>,
        txins: &[InputSource],
        addresses: &mut BlockAddresses,
        analyses: &mut Vec<TransactionAnalysis>,
    ) {
        analyzed_outputs.clear();
        analyzed_outputs.extend_from_slice(txouts);
        let analyzed_outputs = &*analyzed_outputs;
        let first = *self.lengths;
        let lengths = &mut *self.lengths;
        let (block, height) = (self.block, self.height);
        let Vecs { inputs, outputs, addrs, .. } = &mut *self.vecs;

        let TransactionStoresMut {
            addr_hashes,
            mut addr_tx_indexes,
            mut addr_unspent_outpoints,
            txid_prefixes,
            utxos,
        } = self.stores.transaction_stores_mut();

        let ((), rows) = join(
            || {
                txout::finalize_outputs(
                    txs,
                    lengths,
                    &mut outputs.type_index,
                    addrs,
                    addr_hashes,
                    addr_tx_indexes.as_deref_mut(),
                    addr_unspent_outpoints.as_deref_mut(),
                    utxos,
                    txouts,
                    addresses,
                );
                txin::finalize_inputs(
                    txs,
                    first.txin_index,
                    &mut inputs.type_index,
                    addr_tx_indexes,
                    addr_unspent_outpoints,
                    utxos,
                    txins,
                    txouts,
                );
            },
            || {
                let counters = Self::analyze_transactions(
                    height,
                    first.tx_index,
                    txs,
                    txins,
                    analyzed_outputs,
                    analyses,
                );
                if let Some(store) = txid_prefixes {
                    index_txids(txs, store);
                }
                Rows::new(block, first, txs, txins, analyzed_outputs, analyses, counters)
            },
        );
        rows.push_block(self.vecs);
        for push in columns(self.vecs, slice::from_ref(&rows)) {
            push();
        }
    }
}

fn index_txids(txs: &[ComputedTx], store: &mut Store<TxidPrefix, TxIndex>) {
    for tx in txs {
        // A BIP30 duplicate keeps the shared txid on its original, in every build.
        if likely(overwritten_tx_index(tx.tx_index).is_none()) {
            store.insert(tx.txid_prefix(), tx.tx_index);
        }
    }
}
