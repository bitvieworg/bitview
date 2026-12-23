use bitview_traversable::Traversable;
use vecdb::{AnyStoredVec, Rw, StorageMode};

use crate::flagged::Classified;

/// Transactions by detected structural pattern: heuristic classifications, not protocol labels.
#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Transactions heuristically classified as CoinJoin candidates. They have at least five
    /// inputs and five outputs, and neither count is five times the other or more. There are at
    /// most half as many different amounts as inputs and outputs together, each zero counting as
    /// its own. No address appears twice, bare public keys and P2A included. No `OP_RETURN` or
    /// inscription was detected.
    #[traversable(
        client = "TransactionsFlagged",
        lead = "CoinJoins: transactions that look like many people mixing their coins together."
    )]
    pub coinjoin: Classified<M>,
    /// Transactions with at least five times as many inputs as outputs.
    #[traversable(
        client = "TransactionsFlagged",
        lead = "Consolidations: transactions gathering many inputs into few outputs."
    )]
    pub consolidation: Classified<M>,
    /// Non-coinbase transactions with at least five times as many outputs as inputs.
    #[traversable(
        client = "TransactionsFlagged",
        lead = "Batch payouts: transactions paying many outputs from few inputs."
    )]
    pub batch_payout: Classified<M>,
}

impl Vecs {
    /// Every pattern's stored flags, then counts and values.
    pub(crate) fn stored_mut(
        &mut self,
    ) -> ([&mut dyn AnyStoredVec; 3], [&mut dyn AnyStoredVec; 6]) {
        let (coinjoin, [coinjoin_count, coinjoin_value]) = self.coinjoin.stored_mut();
        let (consolidation, [consolidation_count, consolidation_value]) =
            self.consolidation.stored_mut();
        let (batch_payout, [batch_payout_count, batch_payout_value]) =
            self.batch_payout.stored_mut();
        (
            [coinjoin, consolidation, batch_payout],
            [
                coinjoin_count,
                coinjoin_value,
                consolidation_count,
                consolidation_value,
                batch_payout_count,
                batch_payout_value,
            ],
        )
    }
}
