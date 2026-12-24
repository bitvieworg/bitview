use bitview_cohort::AmountRange;
use bitview_primitives::{Count, Version};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{LazyPerBlock, sums_from_top};
use vecdb::{Ident, ReadableCloneableVec};

use crate::{
    addr::ImportContext,
    balance::{BalanceVecs, ZeroBalanceVecs},
};

/// How many addresses hold an amount or more, ids `balance_over_<amount>_address_count`: the
/// balance bands' counts from that amount on, added up when read. 100,000 BTC or more is a band of
/// its own (`over_100k_btc`).
#[derive(Clone, Traversable)]
#[traversable(choice = "How much each holds at least", opens = _1_btc)]
pub struct AddressesHolding {
    /// At least 1,000,000 satoshis.
    #[traversable(lead = "Here, 0.01 BTC (1 million sats) or more.", choice = "0.01 BTC or more")]
    _1m_sats: LazyPerBlock<Count, State>,
    /// At least 10,000,000 satoshis.
    #[traversable(lead = "Here, 0.1 BTC (10 million sats) or more.", choice = "0.1 BTC or more")]
    _10m_sats: LazyPerBlock<Count, State>,
    /// At least a whole coin, 100,000,000 satoshis.
    #[traversable(lead = "Here, 1 BTC or more, often called wholecoiner addresses, or wholecoiners.", choice = "1 BTC or more")]
    _1_btc: LazyPerBlock<Count, State>,
    #[traversable(lead = "Here, 10 BTC or more.", choice = "10 BTC or more")]
    _10_btc: LazyPerBlock<Count, State>,
    #[traversable(lead = "Here, 100 BTC or more.", choice = "100 BTC or more")]
    _100_btc: LazyPerBlock<Count, State>,
    #[traversable(lead = "Here, 1,000 BTC or more, often called whale addresses, or whales.", choice = "1,000 BTC or more")]
    _1k_btc: LazyPerBlock<Count, State>,
    #[traversable(lead = "Here, 10,000 BTC or more.", choice = "10,000 BTC or more")]
    _10k_btc: LazyPerBlock<Count, State>,
}

impl AddressesHolding {
    pub(crate) fn new(ctx: &ImportContext<'_>, bands: &AmountRange<BalanceVecs, ZeroBalanceVecs>) -> Self {
        let version = ctx.version + Version::ONE;
        let counts = bands.split().1.map(|band| band.address_count.stored.read_only_boxed_clone());
        let [.., _1m_sats, _10m_sats, _1_btc, _10_btc, _100_btc, _1k_btc, _10k_btc, _over_100k_btc] =
            sums_from_top("addresses_holding_source", version, counts);
        let holding = |amount: &str, count| {
            let name = format!("balance_over_{amount}_address_count");
            LazyPerBlock::from_height_source::<Ident>(&name, version, &count, ctx.mappings)
        };
        Self {
            _1m_sats: holding("1m_sats", _1m_sats),
            _10m_sats: holding("10m_sats", _10m_sats),
            _1_btc: holding("1_btc", _1_btc),
            _10_btc: holding("10_btc", _10_btc),
            _100_btc: holding("100_btc", _100_btc),
            _1k_btc: holding("1k_btc", _1k_btc),
            _10k_btc: holding("10k_btc", _10k_btc),
        }
    }
}
