use bitview_primitives::{Sats, Weight};

/// Who paid for whom among transactions mined as one (child pays for parent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Its share of the chunk's fee is at least a satoshi more than it paid itself.
    Parent,
    /// It paid at least a satoshi more than its share.
    Child,
}

/// The role of a member paying `fee` in a chunk paying `chunk_fee`, a member's share of that being
/// by weight. None within a satoshi of its share: fees are whole satoshis, so transactions meant
/// to pay one feerate still differ by up to that. Weights are what the chunk's feerate is over.
pub fn role(
    (fee, weight): (Sats, Weight),
    (chunk_fee, chunk_weight): (Sats, Weight),
) -> Option<Role> {
    let product =
        |fee: Sats, weight: Weight| u128::from(u64::from(fee)) * u128::from(u64::from(weight));
    // All three times the chunk's weight, so nothing is rounded.
    let paid = product(fee, chunk_weight);
    let share = product(chunk_fee, weight);
    let satoshi = u128::from(u64::from(chunk_weight));
    if share >= paid + satoshi {
        Some(Role::Parent)
    } else if paid >= share + satoshi {
        Some(Role::Child)
    } else {
        None
    }
}
