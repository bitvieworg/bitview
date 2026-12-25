mod cohort;
pub mod cost_basis;
mod send_precomputed;
pub use cohort::{CohortState, SplitCohortState};
pub(crate) use cost_basis::UnrealizedState;
pub use cost_basis::{
    CoreRealizedState, CostBasisOps, MinimalRealizedState, RealizedOps, SpotSplit,
};
pub use send_precomputed::SendPrecomputed;

use bitview_primitives::{Sats, SupplyState};
use statedb::Amount;

#[inline]
pub fn supply(amount: Amount) -> SupplyState {
    SupplyState {
        value: Sats::new(amount.sats),
        utxo_count: amount.count,
    }
}
