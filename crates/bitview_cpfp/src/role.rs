use bitview_primitives::{Sats, Weight};

/// Who paid for whom among transactions mined as one (child pays for parent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// It paid less than its share of the chunk's fee.
    Parent,
    /// It paid more than its share.
    Child,
}

/// The role of a member paying `fee` in a chunk paying `chunk_fee`, a member's share of that being
/// by weight, the one the chunk's feerate is over. None for less than a satoshi, or less than a
/// virtual byte at the chunk's feerate: fees are whole satoshis for whole virtual bytes, so
/// transactions meant to pay one feerate still differ by about that. A chunk can have a child and
/// no parent, or the reverse: many each given too little to count, by one that gave their sum.
pub fn role(
    (fee, weight): (Sats, Weight),
    (chunk_fee, chunk_weight): (Sats, Weight),
) -> Option<Role> {
    let [fee, chunk_fee] = [fee, chunk_fee].map(|fee| u128::from(u64::from(fee)));
    let [weight, chunk_weight] = [weight, chunk_weight].map(|weight| u128::from(u64::from(weight)));
    // All three times the chunk's weight, so nothing is rounded.
    let paid = fee * chunk_weight;
    let share = chunk_fee * weight;
    let least = chunk_weight.max(4 * chunk_fee);
    if share >= paid + least {
        Some(Role::Parent)
    } else if paid >= share + least {
        Some(Role::Child)
    } else {
        None
    }
}
