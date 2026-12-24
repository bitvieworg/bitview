use bitview_plugin_indexer::SafeLengths;
use bitview_primitives::{BlockHash, Height, TxIndex, Txid};

use crate::{Query, RepresentationId, Result};

mod indexer_read;

pub(crate) use indexer_read::IndexerRead;

/// An exact confirmed transaction identified by its published chain position, and the pin it was
/// resolved under: what is built from it reads the chain that holds it, whatever reorg comes.
///
/// Private fields prevent callers from constructing mismatched transaction,
/// height, and block-hash combinations.
pub struct ResolvedConfirmedTx {
    pub(crate) pin: SafeLengths,
    pub(crate) txid: Txid,
    pub(crate) index: TxIndex,
    pub(crate) height: Height,
    block_hash: BlockHash,
    settled: bool,
}

impl ResolvedConfirmedTx {
    #[inline]
    pub const fn identity(&self) -> RepresentationId {
        RepresentationId::Block(self.block_hash)
    }

    /// Whether its block lies below the reorg window: what it alone decides no longer changes.
    #[inline]
    pub const fn is_settled(&self) -> bool {
        self.settled
    }
}

impl Query {
    /// Resolve an exact transaction confirmed in the published best chain.
    pub fn resolve_confirmed_tx(&self, txid: &Txid) -> Result<ResolvedConfirmedTx> {
        self.read_indexer_at(self.pin_safe_lengths()?)
            .resolve_confirmed_tx(txid)
            .map_err(|error| self.absent(error))
    }
}
