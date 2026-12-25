use bitview_primitives::choices;
use bitview_traversable::Traversable;

/// A Bitcoin amount and its fiat value, with independently chosen representations.
/// Series expose BTC and USD over their sats and cents.
#[derive(Clone, Traversable)]
pub struct Value<S, C, B, U> {
    /// Reported in BTC; one BTC equals 100,000,000 satoshis.
    pub btc: B,
    /// Reported in satoshis.
    #[traversable(hidden)]
    pub sats: S,
    /// Reported in US dollars, each block's amount valued at that block's spot price (null before
    /// the first exchange price, block 74,641).
    pub usd: U,
    /// Reported in US cents; 100 cents equal one US dollar.
    #[traversable(hidden)]
    pub cents: C,
}

/// A Bitcoin amount at the spot price, in BTC, USD and satoshis.
#[derive(Clone, Traversable)]
#[traversable(choice = choices::UNIT)]
pub struct SpotValue<S, B, U> {
    /// Reported in BTC; one BTC equals 100,000,000 satoshis.
    pub btc: B,
    /// Reported in satoshis.
    #[traversable(hidden)]
    pub sats: S,
    /// Reported in US dollars: the amount at the spot price (its market cap), null before the
    /// first exchange price (block 74,641, August 2010).
    #[traversable(lead = "Market value: the bitcoin held, valued at the price of the day, in US dollars.")]
    #[traversable(choice = "dollars")]
    pub usd: U,
    /// Reported in US dollars: the amount at the spot price as its market cap, the same values
    /// as its USD series, null before the first exchange price (block 74,641, August 2010).
    // `None` where the amount is listed in dollars under its USD id only.
    #[traversable(flatten, twin, lead = "Market cap: the bitcoin held, valued at the price of the day.")]
    #[traversable(choice = "dollars")]
    pub market_cap: Option<U>,
}
