use crate::{block::DetailedSpends, metrics::PostQuantumDelta, state::ReceivedOutputs};

/// Complete block-local delta for `UTXOStates`: pure function of block outputs, inputs and prices.
#[derive(Default)]
pub struct BlockDelta {
    pub received: ReceivedOutputs,
    pub spends: DetailedSpends,
    pub post_quantum: PostQuantumDelta,
}
