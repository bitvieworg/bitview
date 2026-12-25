/// The Catalog's sheets, in the order it shows them: every number of ours is on one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sheet {
    Price,
    Coins,
    Fees,
    Transactions,
    Addresses,
    Mining,
    Holders,
}
