use bitview_primitives::{OutputType, Sats, SentLeast};

use super::block::{Address, Payment, Payments};

/// What a payment that a day's answer lists spends and sends, beside [`Payments::sent`].
pub(super) struct Details {
    pub input_value: Sats,
    pub least: SentLeast,
    /// How many addresses it sends to that it doesn't spend from.
    pub addresses: usize,
}

/// Room for a payment's addresses, used again for the next.
#[derive(Default)]
pub(super) struct Room {
    pub own: Vec<Address>,
    others: Vec<(Address, Sats)>,
}

impl Payments {
    /// Puts its addresses in order: for the few listed, not for each of a day's.
    pub(super) fn details(&self, payment: &Payment, Room { own, others }: &mut Room) -> Details {
        own.clear();
        let mut input_value = Sats::ZERO;
        for (address, value) in self.spent(payment) {
            input_value += value;
            own.push(address);
        }
        own.sort_unstable();

        others.clear();
        let mut returned = Sats::ZERO;
        for (address, value) in self.paid(payment).filter(|((kind, _), _)| *kind != OutputType::OpReturn) {
            if own.binary_search(&address).is_ok() {
                returned += value;
            } else {
                others.push((address, value));
            }
        }
        let least = SentLeast::new(others, returned);
        // (Sorted by now.)
        others.dedup_by_key(|(address, _)| *address);
        let addresses = others.iter().filter(|(address, _)| address.0.is_addr()).count();
        Details { input_value, least, addresses }
    }
}
