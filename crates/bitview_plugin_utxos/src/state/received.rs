use bitview_cohort::{AmountRangeId, SpendableTypeId};
use bitview_primitives::{Boolean, SupplyState};
use bitview_primitives::{OutputType, Sats};
use vecdb::unlikely;

use crate::{AMOUNT_COUNT, TYPE_COUNT};

#[derive(Default, Debug)]
pub struct ReceivedOutputs {
    pub by_type: [SupplyState; TYPE_COUNT],
    pub by_amount: [SupplyState; AMOUNT_COUNT],
}

impl ReceivedOutputs {
    /// An output the block created; an unspendable one (Core's coin-pruning rule) never enters
    /// the UTXO set.
    pub fn add(&mut self, value: Sats, ty: OutputType, unspendable: Boolean) {
        if unlikely(unspendable.is_true()) {
            return;
        }
        let type_idx = SpendableTypeId::from_output_type(ty)
            .expect("spendable output type")
            .index();
        let amount_idx = AmountRangeId::from(value).index();
        let supply = SupplyState {
            utxo_count: 1,
            value,
        };
        self.by_type[type_idx] += &supply;
        self.by_amount[amount_idx] += &supply;
    }
}
