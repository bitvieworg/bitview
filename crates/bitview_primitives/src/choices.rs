//! What the words that tell a figure's series apart are a choice of (`#[traversable(choice = choices::SHOWN)]` on their
//! struct), where several places share it.

/// How many, their share, the change: what a series gives of the thing its figure is about.
pub const SHOWN: &str = "What is shown";
/// All coins, or each weighted by how much it takes part in the economy.
pub const COINS: &str = "Which coins";
/// All addresses, or those paid twice, spent from twice, or with their key on the chain.
pub const ADDRESSES: &str = "Which addresses";
/// The calendar year something was last done in: the Catalog leaves out those to come.
pub const YEAR: &str = "Year";
/// Which one of the values it is taken over: the lowest, the median.
pub const FIGURE: &str = "Which figure";
/// The days its values are taken over, or one block.
pub const TIME: &str = "Over what time";
/// What its values are in: bitcoin, dollars.
pub const UNIT: &str = "In";
