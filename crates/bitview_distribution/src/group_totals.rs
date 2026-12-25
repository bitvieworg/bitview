use bitview_primitives::{Cents, Height, Sats};
use vecdb::ReadableBoxedVec;

/// A holder group's supply and realized cap: the wholes its weighted coins are a part of.
#[derive(Clone)]
pub struct GroupTotals {
    pub supply: ReadableBoxedVec<Height, Sats>,
    pub realized_cap: ReadableBoxedVec<Height, Cents>,
}
