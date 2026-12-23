use bitview_primitives::leads;
use bitview_traversable::Traversable;
use vecdb::{Rw, StorageMode};

use crate::flagged::TxCount;

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Transactions whose version is exactly 1.
    #[traversable(lead = leads::VERSION_1_TRANSACTIONS)]
    pub v1: TxCount<M>,
    /// Transactions whose version is exactly 2.
    #[traversable(lead = leads::VERSION_2_TRANSACTIONS)]
    pub v2: TxCount<M>,
    /// Transactions whose version is exactly 3.
    #[traversable(lead = leads::VERSION_3_TRANSACTIONS)]
    pub v3: TxCount<M>,
    /// Transactions whose version is not 1, 2, or 3.
    #[traversable(lead = leads::OTHER_VERSION_TRANSACTIONS)]
    pub other: TxCount<M>,
}
