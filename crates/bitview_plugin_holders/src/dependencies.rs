use bitview_plugin_age::Vecs as Age;
use bitview_plugin_price::Vecs as Price;
use bitview_primitives::{Height, Sats};
use vecdb::ReadableBoxedVec;

pub struct Dependencies<'a> {
    pub from: Height,
    pub age: &'a Age,
    pub price: &'a Price,
    /// The UTXO set's supply after each block.
    pub all_supply: &'a ReadableBoxedVec<Height, Sats>,
}
