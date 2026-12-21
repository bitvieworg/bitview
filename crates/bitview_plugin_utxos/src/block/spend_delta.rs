use bitview_primitives::SupplyState;
use bitview_primitives::{Cents, CentsSats, Sats};

/// Per-cohort spend accumulator within one block.
///
/// `CentsSats::from_price_sats` is exact `u128` multiplication with no per-input rounding, and
/// the block's `current` price is constant across every input in the block. Factoring `current`
/// out lets each input do at most one `u128` multiply (zero when `current == previous`) and
/// resolves `(previous, profit, loss)` once per cohort at the end of the block.
#[derive(Default, Clone, Copy)]
pub struct SpendDelta {
    pub supply: SupplyState,
    profit_sats: Sats,
    loss_sats: Sats,
    profit_prev_cost: CentsSats,
    loss_prev_cost: CentsSats,
}

impl SpendDelta {
    pub fn add_profit(&mut self, value: Sats, previous_cost: CentsSats) {
        self.supply.utxo_count += 1;
        self.supply.value += value;
        self.profit_sats += value;
        self.profit_prev_cost += previous_cost;
    }

    pub fn add_loss(&mut self, value: Sats, previous_cost: CentsSats) {
        self.supply.utxo_count += 1;
        self.supply.value += value;
        self.loss_sats += value;
        self.loss_prev_cost += previous_cost;
    }

    pub fn add_equal(&mut self, value: Sats) {
        self.supply.utxo_count += 1;
        self.supply.value += value;
    }

    /// Resolves `(total_previous_cost, total_profit, total_loss)` for all inputs accumulated at
    /// block spot price `current`.
    pub fn resolve(&self, current: Cents) -> (CentsSats, CentsSats, CentsSats) {
        let profit_now = CentsSats::from_price_sats(current, self.profit_sats);
        let loss_now = CentsSats::from_price_sats(current, self.loss_sats);
        let equal_sats = self.supply.value - self.profit_sats - self.loss_sats;
        let equal_prev = CentsSats::from_price_sats(current, equal_sats);
        let previous = self.profit_prev_cost + self.loss_prev_cost + equal_prev;
        let profit = profit_now - self.profit_prev_cost;
        let loss = self.loss_prev_cost - loss_now;
        (previous, profit, loss)
    }
}
