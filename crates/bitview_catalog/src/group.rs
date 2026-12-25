macro_rules! groups {
    ($($(#[$doc:meta])* $group:ident: $words:literal,)+) => {
        /// The words above a few figures of a sheet, in the order they are read: numbers of one group stand together,
        /// whichever plugin they come from.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub enum Group {
            $($(#[$doc])* $group,)+
        }

        impl Group {
            pub fn words(self) -> &'static str {
                match self {
                    $(Self::$group => $words,)+
                }
            }
        }
    };
}

groups! {
    /// What a sheet begins with: nothing stands above it.
    First: "",
    // Price
    DayPrices: "The price of a day",
    Returns: "How much it changed",
    Extremes: "Highs and lows",
    Averages: "Averages of the price",
    LongTermLines: "Long-term lines",
    Worth: "What all bitcoin is worth",
    FromCoins: "Worked out from the coins",
    Rarity: "How rare the price is",
    Floors: "Price floors, by Bedrock",
    Pendulum: "The market's mood, by the Pendulum",
    // Coins
    InUse: "In use, or unmoved",
    FirstMiner: "The first miner, likely Satoshi",
    // Fees
    FeeRates: "By fee rate",
    Carried: "By what the transactions carry",
    PaidByAnother: "Paying for another transaction",
    // Transactions
    Uses: "What people do with them",
    Unusual: "Outside the usual",
    Written: "How they are written",
    Inputs: "What goes in",
    Outputs: "What comes out",
    ChainData: "Data written on the chain",
    // Addresses
    Held: "What they hold",
    Moved: "What they move",
    Reused: "Received more than once",
    Respent: "Spent from more than once",
    Exposed: "With their key on the chain",
    // Mining
    Pools: "Pools",
    MinersPay: "What miners earn",
    Countdowns: "What comes next",
    Blocks: "The blocks",
    Signals: "What blocks signal",
    // Holders
    Supply: "How much there is",
    Capital: "What it was worth when it last moved",
    CostBasis: "The price it last moved at",
    Unrealized: "Worth more or less since",
    Realized: "Worth more or less, once moved",
    Activity: "What moves",
    Utxos: "In how many pieces",
    Readiness: "How readily they move",
    EveryCoin: "All coins as one",
    // Any sheet: its raw columns, last.
    OneByOne: "One by one",
}
