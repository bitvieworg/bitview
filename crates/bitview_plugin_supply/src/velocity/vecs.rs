use bitview_primitives::choices;
use bitview_primitives::Ratio;
use bitview_traversable::{State, Traversable};
use bitview_vecs::LazyPerBlock;

#[derive(Clone, Traversable)]
#[traversable(choice = choices::UNIT)]
pub struct Vecs {
    /// Trailing 365-day transfer volume in BTC divided by the all-chain supply
    /// at the represented block; undefined (null) when supply is zero. This is one
    /// kind of monetary velocity: other sites' figures may cover another span of time or leave
    /// change out.
    #[traversable(lead = "The bitcoin spent over the past year, as a multiple of the supply. Change paid back to the spender counts too.")]
    #[traversable(choice = "bitcoin")]
    pub btc: LazyPerBlock<Ratio, State>,
    /// Trailing 365-day transfer volume valued in US dollars divided by the
    /// all-chain market capitalization at the represented block; undefined (null)
    /// when market capitalization is zero, or while the 365 days reach before the first exchange
    /// price (block 74,641, August 2010).
    #[traversable(priced)]
    #[traversable(lead = "The past year's spending, at the price when each coin was spent, as a multiple of the market cap of the day. Change paid back to the spender counts too.")]
    #[traversable(choice = "dollars")]
    pub usd: LazyPerBlock<Ratio, State>,
}
