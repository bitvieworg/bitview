use std::cmp::Ordering;

use bitview_cohort::{AmountRangeId, SpendableTypeId};
use bitview_primitives::{Cents, CentsSats, OutputType, Sats};

use crate::{AMOUNT_COUNT, TYPE_COUNT, block::spend_delta::SpendDelta};

#[derive(Default)]
pub struct DetailedSpends {
    pub by_type: [SpendDelta; TYPE_COUNT],
    pub by_amount: [SpendDelta; AMOUNT_COUNT],
}

impl DetailedSpends {
    pub fn add(&mut self, value: Sats, ty: OutputType, previous: Cents, current: Cents) {
        // Inputs never spend an OP_RETURN output: it never enters the UTXO set. (The type alone
        // can't rule out the unknown scripts that never do either: oversized, or opening with
        // OP_RETURN.)
        debug_assert!(ty != OutputType::OpReturn);
        let type_idx = SpendableTypeId::from_output_type(ty)
            .expect("spendable output type")
            .index();
        let amount_idx = AmountRangeId::from(value).index();
        let by_type = &mut self.by_type[type_idx];
        let by_amount = &mut self.by_amount[amount_idx];
        match current.cmp(&previous) {
            Ordering::Greater => {
                let prev = CentsSats::from_price_sats(previous, value);
                by_type.add_profit(value, prev);
                by_amount.add_profit(value, prev);
            }
            Ordering::Less => {
                let prev = CentsSats::from_price_sats(previous, value);
                by_type.add_loss(value, prev);
                by_amount.add_loss(value, prev);
            }
            Ordering::Equal => {
                by_type.add_equal(value);
                by_amount.add_equal(value);
            }
        }
    }
}
