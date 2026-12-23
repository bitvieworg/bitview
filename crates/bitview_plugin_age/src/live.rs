use bitview_primitives::Version;

use crate::state::UTXOStates;

/// Writer-owned working state, kept only after a complete walk.
pub(crate) struct LiveState {
    pub states: UTXOStates,
    /// The inputs' combined version.
    pub version: Version,
}
