use bitview_primitives::leads;
use bitview_traversable::Traversable;
use vecdb::{Rw, StorageMode};

use crate::flagged::TxCount;

#[derive(Traversable)]
#[traversable(choice = "Version", opens = v2)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Transactions whose version is exactly 1.
    #[traversable(lead = leads::VERSION_1_TRANSACTIONS)]
    #[traversable(choice = "1")]
    pub v1: TxCount<M>,
    /// Transactions whose version is exactly 2.
    #[traversable(lead = leads::VERSION_2_TRANSACTIONS)]
    #[traversable(choice = "2")]
    pub v2: TxCount<M>,
    /// Transactions whose version is exactly 3.
    #[traversable(lead = leads::VERSION_3_TRANSACTIONS)]
    #[traversable(choice = "3")]
    pub v3: TxCount<M>,
    /// Transactions whose version is not 1, 2, or 3.
    #[traversable(lead = leads::OTHER_VERSION_TRANSACTIONS)]
    #[traversable(choice = "another")]
    pub other: TxCount<M>,
}
