use bitview_plugin_indexer::SafeLengths;
use bitview_mempool::{PendingView, ReadOnlyState};
use bitview_primitives::Txid;

use super::{ResolvedConfirmedTx, confirmed::IndexerRead};
use crate::{Query, RepresentationId, Result};

/// A mempool value with its content hash, or a confirmed transaction with what resolving it read,
/// pinned at its resolved publication. Transaction values are encoded on demand; CPFP values are
/// already JSON.
pub(crate) enum ResolvedTxBody<T, C = ()> {
    Memory { value: T, hash: u64 },
    Chain {
        tx: ResolvedConfirmedTx,
        read: C,
        pin: SafeLengths,
    },
}

impl<T, C> ResolvedTxBody<T, C> {
    pub fn identity(&self) -> RepresentationId {
        match self {
            Self::Memory { hash, .. } => RepresentationId::Content(*hash),
            Self::Chain { tx, .. } => tx.identity(),
        }
    }

    pub fn is_settled(&self) -> bool {
        match self {
            Self::Memory { .. } => false,
            Self::Chain { tx, .. } => tx.is_settled(),
        }
    }
}

impl Query {
    /// Resolve `txid` through `confirmed` to its confirmed transaction or, through `live`, to the
    /// mempool's value and its content hash: the chain answers first, the pool for what is still
    /// pending as the pin sees it, when the chain doesn't hold it or is rewriting past it
    /// ([`Self::pool_answers`]): `StateUpdating` before the pool's first publication, and for what
    /// a reorg the pool hasn't followed yet left in limbo ([`Self::unanswered`]).
    pub(crate) fn resolve_tx_body<T, C>(
        &self,
        txid: &Txid,
        confirmed: impl FnOnce(&IndexerRead<'_>) -> Result<(ResolvedConfirmedTx, C)>,
        live: impl FnOnce(&ReadOnlyState, &PendingView) -> bitview_error::Result<Option<(T, u64)>>,
    ) -> Result<ResolvedTxBody<T, C>> {
        let (mempool, pin) = self.mempool_then_pin()?;
        let read = self.read_indexer_at(pin);
        match confirmed(&read) {
            Ok((tx, value)) => Ok(ResolvedTxBody::Chain {
                tx,
                read: value,
                pin: read.into_pin().into_inner(),
            }),
            Err(error) if Self::pool_answers(&error, read.pin()) => {
                let Some((mempool, view)) =
                    self.pending_view(mempool.as_deref(), read.pin())?
                else {
                    return Err(error);
                };
                match live(mempool, &view)? {
                    Some((value, hash)) => Ok(ResolvedTxBody::Memory { value, hash }),
                    None => Err(Self::unanswered(error, &view, txid)),
                }
            }
            Err(error) => Err(error),
        }
    }
}
