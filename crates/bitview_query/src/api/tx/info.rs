use std::sync::Arc;

use bitview_primitives::{Transaction, Txid, push_hex};

use super::body::ResolvedTxBody;
use crate::{Query, RepresentationId, Result};

/// A transaction resolved to the pool's or its verified `.blk` bytes, encoded as JSON, raw bytes
/// or hex once a response needs it.
pub struct ResolvedTransaction {
    source: ResolvedTxBody<Arc<Transaction>, Vec<u8>>,
}

impl ResolvedTransaction {
    pub fn identity(&self) -> RepresentationId {
        self.source.identity()
    }

    pub fn is_settled(&self) -> bool {
        self.source.is_settled()
    }
}

impl Query {
    /// Resolve a transaction once before an async response handoff, reading no more than a `304`
    /// needs: its `.blk` bytes, which verify it.
    pub fn resolve_transaction(&self, txid: &Txid) -> Result<ResolvedTransaction> {
        let source = self.resolve_tx_body(
            txid,
            |read| read.read_verified_tx(txid),
            |mempool, view| {
                Ok(mempool
                    .transaction(txid, view)?
                    .map(|transaction| (transaction.tx, transaction.digest)))
            },
        )?;
        Ok(ResolvedTransaction { source })
    }

    /// Build JSON bytes from the resolved bytes, reading the inputs and prevouts they need.
    pub fn transaction_json_resolved(&self, transaction: ResolvedTransaction) -> Result<Vec<u8>> {
        match transaction.source {
            ResolvedTxBody::Memory { value: tx, .. } => Ok(tx.to_json()),
            ResolvedTxBody::Chain { tx, read, pin } => self.confirmed_tx_json(tx, read, pin),
        }
    }

    /// The raw bytes the transaction resolved to.
    pub fn transaction_raw_resolved(&self, transaction: ResolvedTransaction) -> Result<Vec<u8>> {
        Ok(match transaction.source {
            ResolvedTxBody::Memory { value: tx, .. } => tx.encode_bytes(),
            ResolvedTxBody::Chain { read, .. } => read,
        })
    }

    /// Hex-encode raw bytes without repeating transaction resolution.
    pub fn transaction_hex_resolved(&self, transaction: ResolvedTransaction) -> Result<String> {
        let bytes = self.transaction_raw_resolved(transaction)?;
        let mut hex = Vec::with_capacity(bytes.len() * 2);
        push_hex(&bytes, &mut hex);
        Ok(String::from_utf8(hex).expect("hex is ASCII"))
    }
}
