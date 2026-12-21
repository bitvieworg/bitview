use crate::{block::BlockDelta, state::UTXOStates};
use bitview_primitives::{CostBasisSnapshot, SupplyState};
use bitview_primitives::{Cents, OutputType};

impl UTXOStates {
    /// Removes an output that left the set without being spent: supply and realized cap drop,
    /// with no spend, volume or realized profit and loss.
    pub fn lose(&mut self, ty: OutputType, lost: &SupplyState, price: Cents) {
        let snapshot = CostBasisSnapshot::from_utxo(price, lost);
        self.type_.get_mut(ty).decrement_snapshot(&snapshot);
        self.amount_range
            .get_mut(lost.value)
            .decrement_snapshot(&snapshot);
    }

    /// Applies one block's received outputs, spent inputs and post-quantum deltas.
    /// Received outputs always apply before spends so same-block create-and-spend never underflows.
    pub fn apply_block(&mut self, delta: &BlockDelta, price: Cents) {
        let states = self.type_.iter_mut().chain(self.amount_range.iter_mut());
        let received = delta
            .received
            .by_type
            .iter()
            .chain(&delta.received.by_amount);
        let spends = delta.spends.by_type.iter().chain(&delta.spends.by_amount);
        for ((state, recv), spend) in states.zip(received).zip(spends) {
            if recv.utxo_count > 0 {
                state.receive_utxo(recv, price);
            }
            if spend.supply.utxo_count > 0 {
                let (previous, profit, loss) = spend.resolve(price);
                state.send_minimal(&spend.supply, previous, profit, loss);
            }
        }
        self.post_quantum_script.apply(&delta.post_quantum);
    }
}
