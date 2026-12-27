use std::ops::Range;

use bitview_primitives::{OutputType, Sats, SentLeast};
use vecdb::VecIndex;

use super::block::{Address, BlockColumns};

/// What a transaction spends and sends.
pub(super) struct Payment {
    /// Where its inputs and outputs are among the chain's.
    pub inputs: Range<usize>,
    pub outputs: Range<usize>,
    pub input_value: Sats,
    /// All its outputs but those to an address it spends from and `OP_RETURN` ones.
    pub sent: Sats,
    pub least: SentLeast,
    /// How many addresses it sends that to.
    pub addresses: usize,
}

/// Room for a payment's addresses, used again for the next.
#[derive(Default)]
pub(super) struct Room {
    own: Vec<Address>,
    others: Vec<(Address, Sats)>,
}

impl BlockColumns {
    /// The transaction at `place` in the block. For a whole day of them: `block_payments` makes lists of a block's coins
    /// first, which take 7 of 44 ms on a full day.
    pub(super) fn payment(&self, place: usize, Room { own, others }: &mut Room) -> Payment {
        let inputs = self.first_inputs[place].to_usize()
            ..self.first_inputs.get(place + 1).map_or(self.in_rows.end, |next| next.to_usize());
        let outputs = self.first_outputs[place].to_usize()
            ..self.first_outputs.get(place + 1).map_or(self.out_rows.end, |next| next.to_usize());

        own.clear();
        let mut input_value = Sats::ZERO;
        for input in inputs.start - self.in_rows.start..inputs.end - self.in_rows.start {
            input_value += self.spent[input].value;
            own.push((self.spent[input].output_type, self.spent_numbers[input]));
        }
        own.sort_unstable();

        others.clear();
        let (mut sent, mut returned) = (Sats::ZERO, Sats::ZERO);
        for output in outputs.start - self.out_rows.start..outputs.end - self.out_rows.start {
            let (to, value) = ((self.types[output], self.numbers[output]), self.values[output]);
            if to.0 == OutputType::OpReturn {
                continue;
            }
            // (An output without an address has a number of its own, so it is never spent from and sent to at once.)
            if own.binary_search(&to).is_ok() {
                returned += value;
            } else {
                sent += value;
                others.push((to, value));
            }
        }
        let least = SentLeast::new(others, returned);
        // (Sorted by now.)
        others.dedup_by_key(|(to, _)| *to);
        let addresses = others.iter().filter(|(to, _)| to.0.is_addr()).count();
        Payment { inputs, outputs, input_value, sent, least, addresses }
    }
}
