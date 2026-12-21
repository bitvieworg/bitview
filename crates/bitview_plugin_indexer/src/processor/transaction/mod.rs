use bitview_primitives::{TxInIndex, TxVersion};
use bitview_error::{Error, Result};
use bitview_store::Store;
use bitview_primitives::{BlkPosition, Height, TxIndex, Txid, TxidPrefix};
use rayon::join;
use tracing::error;
use vecdb::{WritableVec, likely};

use self::analysis::TransactionAnalysis;
use super::{
    BlockProcessor,
    txin::{self, InputSource},
    txout::{self, BlockAddresses, ProcessedOutput},
};
use crate::{
    TransactionCounts, TxMetadataVecs, TxRow, constants::overwritten_tx_index,
    stores::TransactionStoresMut,
};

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

    /// Finalizes outputs/inputs while, beside it, the transactions are analyzed and their metadata
    /// stored. The analysis reads the outputs as resolved, before finalization rewrites them:
    /// from a copy in `analyzed_outputs`.
    pub fn analyze_and_finalize_transactions(
        &mut self,
        txs: Vec<ComputedTx>,
        txouts: &mut [ProcessedOutput],
        analyzed_outputs: &mut Vec<ProcessedOutput>,
        txins: &[InputSource],
        addresses: &mut BlockAddresses,
        analyses: &mut Vec<TransactionAnalysis>,
    ) -> Result<()> {
        analyzed_outputs.clear();
        analyzed_outputs.extend_from_slice(txouts);
        let analyzed_outputs = &*analyzed_outputs;
        let block_first_tx_index = self.lengths.tx_index;
        let lengths = &mut *self.lengths;
        let base_txin_index = lengths.txin_index;

        // Split transactions vecs: finalize needs first_txout_index, metadata needs the rest
        let (first_txout_index, mut tx_metadata) = self.vecs.transactions.split_for_finalize();
        let block = self.block;

        let outputs = &mut self.vecs.outputs;
        let inputs = &mut self.vecs.inputs;
        let addrs = &mut self.vecs.addrs;
        let scripts = &mut self.vecs.scripts;
        let op_return = &mut self.vecs.op_return;
        let height = self.height;

        let TransactionStoresMut {
            addr_hashes,
            h2i_spool,
            mut addr_tx_indexes,
            mut addr_unspent_outpoints,
            txid_prefixes,
            utxos,
        } = self.stores.transaction_stores_mut();
        let h2i_deferred = h2i_spool.is_some();
        let txs = &txs;

        let (finalize_res, counters) = join(
            || -> Result<()> {
                txout::finalize_outputs(
                    txs,
                    lengths,
                    first_txout_index,
                    outputs,
                    addrs,
                    scripts,
                    op_return,
                    addr_hashes,
                    h2i_spool,
                    addr_tx_indexes.as_deref_mut(),
                    addr_unspent_outpoints.as_deref_mut(),
                    utxos,
                    txouts,
                    addresses,
                )?;
                txin::finalize_inputs(
                    txs,
                    base_txin_index,
                    inputs,
                    h2i_deferred,
                    addr_tx_indexes,
                    addr_unspent_outpoints,
                    utxos,
                    txins,
                    txouts,
                );
                Ok(())
            },
            || {
                let counters = Self::analyze_transactions(
                    height,
                    block_first_tx_index,
                    txs,
                    txins,
                    analyzed_outputs,
                    analyses,
                );
                store_tx_metadata(
                    height,
                    base_txin_index,
                    block.tx_positions(),
                    txs,
                    analyses,
                    txid_prefixes,
                    &mut tx_metadata,
                );
                counters
            },
        );
        finalize_res?;
        self.vecs.transactions.counters.push(height, &counters);
        Ok(())
    }
}

pub fn store_tx_metadata(
    height: Height,
    base_txin_index: TxInIndex,
    tx_positions: impl Iterator<Item = BlkPosition>,
    txs: &[ComputedTx],
    analyses: &[TransactionAnalysis],
    mut store: Option<&mut Store<TxidPrefix, TxIndex>>,
    md: &mut TxMetadataVecs<'_>,
) {
    debug_assert_eq!(txs.len(), analyses.len());
    let mut counts = TransactionCounts::default();
    for ((ct, analysis), position) in txs.iter().zip(analyses).zip(tx_positions) {
        // A BIP30 duplicate keeps the shared txid on its original, in every build.
        if let Some(store) = store.as_deref_mut()
            && likely(overwritten_tx_index(ct.tx_index).is_none())
        {
            store.insert(ct.txid_prefix(), ct.tx_index);
        }
        let tx_version = TxVersion::from(ct.tx.version);
        md.tx_version.debug_checked_push(ct.tx_index, tx_version);
        md.txid.debug_checked_push(ct.tx_index, ct.txid);
        md.raw_locktime
            .debug_checked_push(ct.tx_index, ct.tx.lock_time.into());
        md.weight
            .debug_checked_push(ct.tx_index, ct.weight().into());
        md.row.debug_checked_push(
            ct.tx_index,
            TxRow::new(
                position,
                base_txin_index + TxInIndex::from(ct.input_offset),
                ct.total_size.into(),
                analysis.total_sigop_cost,
            ),
        );
        counts.add_base(ct.tx.input.len(), ct.tx.output.len(), tx_version);
        md.features
            .push_and_count(ct.tx_index, analysis.features, &mut counts);
    }
    md.features.push_counts(height, &counts);
    md.versions.push(height, &counts);
}
