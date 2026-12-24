#![doc = env!("CARGO_PKG_DESCRIPTION")]

mod also;
mod compute;
mod dependencies;
mod endpoint;
mod has;
mod import;
mod ohlc;
mod oracle_feed;
mod split;

pub use dependencies::Dependencies;
pub use has::HasPrice;
pub use oracle_feed::{block_payments, block_tally, feed_blocks_with, warm_oracle};

use std::sync::Arc;

use arc_swap::ArcSwapOption;

use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_primitives::Float64;
use bitview_traversable::{State, Traversable, Whole};
use bitview_vecs::{LazyPerBlock, PerBlock, Price};
use bitview_oracle::{Oracle, START_HEIGHT_FAST, VERSION as ORACLE_VERSION};
use bitview_primitives::{Cents, Day1, Height, OHLCCents, Sats, Version};
use vecdb::{Database, PcoVec, ReadableVec, Rw, StorageMode};

use crate::{ohlc::OhlcPrice, split::SplitPrice};

const STORAGE: PluginStorage =
    PluginStorage::new(PluginId::new("price"), Version::new(21 + ORACLE_VERSION));
pub const ID: PluginId = STORAGE.id();

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Price, group = First, also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,

    /// Separate open, high, low, and close views of Bitview's block-level BTC/USD
    /// price series for each supported time period. Heights before 340,000 use
    /// baked historical exchange prices; later heights use an on-chain oracle
    /// that estimates price from round-USD transaction-output patterns. Null
    /// before the first exchange price (block 74,641, August 2010).
    #[traversable(flatten)]
    split: SplitPrice,
    /// Open-high-low-close (OHLC) candles formed from block-level Bitcoin spot
    /// prices within each supported time period. Heights before 340,000 use
    /// baked historical exchange prices; later heights use an on-chain oracle
    /// that estimates price from round-USD transaction-output patterns. Empty
    /// periods carry the previous close as all four candle values. Blocks before
    /// the first price (block 74,641) are left out: the period holding it starts
    /// there, and earlier periods are null.
    #[traversable(group = DayPrices, lead = "Candle: each period's opening, highest, lowest and closing prices.", period = Whole)]
    ohlc: OhlcPrice,
    /// Bitview's block-level Bitcoin (BTC/USD) spot-price estimate. Heights before
    /// 340,000 use baked historical exchange prices; later heights use an on-chain oracle
    /// that estimates price from round-USD transaction-output patterns. Against
    /// exchanges' price range at each block, half the blocks are within 0.14% and the worst
    /// was 33.8% off, in 2015; from 2022 on, no block has been 10% off. Against Coinbase's
    /// daily close since August 2015, half the days are within 0.27%, 99% within 3.7%, and
    /// the worst was 19.6% off; from 2021 on, no day has been 10% off. Part of a day's gap is
    /// that its close here is the price at its last block, not at midnight. This is a
    /// model-derived block price, not a contemporaneous exchange ticker. It follows
    /// payments on the chain, so after a sudden jump it can trail the exchanges for 20 minutes or
    /// more. Before the first exchange price (block 74,641, August 2010), this price and USD
    /// amounts valued with it are null.
    #[traversable(lead = "Price: what one bitcoin costs in US dollars, block by block. It comes from exchanges' history at first, then is estimated from the chain itself.")]
    pub spot: Price<PerBlock<Cents, State, M>>,
    /// Whole satoshis one US dollar buys at the spot price, rounded down: 100,000,000 divided
    /// by the price in USD per BTC. Null while the spot price is zero.
    #[traversable(priced)]
    #[traversable(group = DayPrices, lead = "Sats for a dollar: how many satoshis one US dollar buys.")]
    sats_per_dollar: LazyPerBlock<Option<Sats>, State, Cents>,
    /// The oracle's exact reference bin at each height (the spot price before rounding to
    /// cents), so an update resumes the oracle where the previous one left it.
    #[traversable(hidden)]
    pub oracle_bin: M::Stored<PcoVec<Height, Float64>>,
    /// Every block's price, kept between updates for the plugins that value each coin at its
    /// creation: zero where the chain has no prices, as cost-basis sums need it.
    by_height: M::WriteOnly<Vec<Cents>>,
    /// The oracle after the last computed height (the length it continues at): the next update
    /// resumes it instead of rebuilding it from the stored bin and its warmup blocks.
    oracle: M::WriteOnly<Option<(usize, Oracle)>>,
    /// A copy of `oracle` for readers: the live oracle's cache miss clones it instead of
    /// replaying the warmup blocks.
    #[traversable(skip)]
    published_oracle: Arc<ArcSwapOption<(usize, Oracle)>>,
}

impl Vecs {
    /// Every block's price through the last computed one, zero where the chain has no prices.
    pub fn by_height(&self) -> &[Cents] {
        &self.by_height
    }
}

impl<M: StorageMode> Vecs<M> {
    /// Each day's candle: one read for a reader that needs both its high and its low.
    pub fn day_candles(&self) -> &impl ReadableVec<Day1, OHLCCents> {
        &self.ohlc.cents.day1
    }

    /// Clones the retained oracle when it sits at `height` in the fast regime (where the
    /// retained state is bit-identical to `warm_oracle`, with no adaptive shape profile).
    pub fn oracle_at(&self, height: usize) -> Option<Oracle> {
        if height < START_HEIGHT_FAST {
            return None;
        }
        self.published_oracle
            .load()
            .as_ref()
            .filter(|entry| entry.0 == height)
            .map(|entry| entry.1.clone())
    }
}
