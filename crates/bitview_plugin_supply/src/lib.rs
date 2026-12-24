mod compute;
mod dependencies;
mod import;
mod velocity;

pub use dependencies::Dependencies;

use bitview_primitives::leads;
use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_primitives::{Multiple, PartsPerMillionSigned64};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{
    LazyFiatPerBlock, LazyPerBlock, LazyPercentPerBlock, LazyRollingDeltasFiatFromHeight,
    ValuePerBlockCumulativeRolling,
};
use bitview_primitives::{Bitcoin, Cents, CentsSigned, Sats, Version};
use vecdb::{Database, Rw, StorageMode};

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("supply"), Version::new(10));
pub const ID: PluginId = STORAGE.id();

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Coins, group = First)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,

    /// Total value of all unspent transaction outputs in the UTXO set; its USD
    /// value is the market cap.
    #[traversable(lead = leads::CIRCULATING_SUPPLY)]
    circulating: LazyPerBlock<Bitcoin, State, Bitcoin>,
    /// Value made provably unspendable: the genesis subsidy, the values of outputs
    /// Bitcoin Core leaves out of its UTXO set (`OP_RETURN`, or a locking script over
    /// 10,000 bytes), unclaimed block rewards and the two coinbase outputs that BIP30
    /// duplicates overwrote (blocks 91812 and 91722, at 91842 and 91880).
    /// Bitcoin locked by any other script that can only fail isn't counted here: Bitcoin Core
    /// keeps those outputs in its UTXO set, so they stay in the circulating supply. By block
    /// 981373 (December 2026) they held at least 2,616 BTC, 2,609 of it from block 150951 (October
    /// 2011).
    #[traversable(
        lead = "Burned: bitcoin made unspendable for good.",
        also(
            "burned_cumulative",
            "This is the bitcoin certain to be lost forever. What some sites call provably lost supply is far more bitcoin: it includes what was sent to addresses that no one is thought to hold a key for. Those aren't counted here, as nothing on the chain proves that no key exists."
        )
    )]
    burned: ValuePerBlockCumulativeRolling<M>,
    /// Scheduled annual issuance over the circulating supply: the represented
    /// block's scheduled subsidy times 52,560 blocks, divided by the supply. Null
    /// without supply (block 0, whose output is unspendable).
    #[traversable(lead = "Growth in a year: the new bitcoin a year brings, against the supply, which is Bitcoin's inflation rate.")]
    pub inflation_rate: LazyPercentPerBlock<PartsPerMillionSigned64, State>,
    /// Bitcoin the issuance schedule has yet to create after the represented block: the
    /// subsidies of the rest of its halving epoch and of every later epoch. On mainnet the schedule
    /// creates 20,999,999.9769 BTC in all, so at every block this, the circulating supply and the
    /// cumulative burned bitcoin add up to it.
    #[traversable(lead = "Still to be mined: the bitcoin left of the 21 million, the last of it around 2140.")]
    unmined: LazyPerBlock<Bitcoin, State, Sats>,
    #[traversable(lead = "Velocity: how many times over the bitcoin there is was spent in a year.")]
    velocity: velocity::Vecs,
    /// Circulating supply valued at the represented block's Bitcoin spot price.
    #[traversable(wrap = "market_cap", rename = "value")]
    #[traversable(lead = "Market cap: all the bitcoin, at the price of the day.")]
    #[traversable(sheet = Price, group = Worth)]
    market_cap: LazyFiatPerBlock<Cents, State>,
    /// Absolute and relative change in market capitalization from the last
    /// block before each supported trailing monotonic-time window.
    #[traversable(priced)]
    #[traversable(wrap = "market_cap", rename = "delta")]
    #[traversable(lead = "Market cap change: how much more or less all the bitcoin is worth than when the period began.")]
    #[traversable(sheet = Price, group = Worth)]
    market_cap_delta: LazyRollingDeltasFiatFromHeight<Cents, CentsSigned, PartsPerMillionSigned64>,
    /// Network value to transactions (NVT): market cap divided by trailing-24h
    /// transfer volume in USD. Volume is non-coinbase transaction input value,
    /// valued at each spending block's price; it includes change and self-transfers,
    /// so this is unadjusted on-chain volume, not economic or entity-adjusted volume.
    /// Null without a wholly priced volume window or when volume is zero. Some sites leave out
    /// change, the bitcoin that comes back to its sender, so their volume is lower and their NVT
    /// higher.
    #[traversable(priced)]
    #[traversable(lead = "NVT: what all the bitcoin is worth, divided by the dollar value moved in a day, change included. High when little moves for its worth.")]
    #[traversable(sheet = Price, group = Worth)]
    nvt: LazyPerBlock<Multiple, State>,
    /// NVT signal (Dmitry Kalichkin, 2018): market cap divided by the mean daily transfer volume
    /// in USD over the trailing 90 days (the 90-day sum over 90), the volume `nvt` uses. The
    /// window ends at the represented block, so each value reads only what came before it. Null
    /// without a wholly priced 90-day window or when volume is zero.
    #[traversable(priced)]
    #[traversable(lead = "NVT signal: what all the bitcoin is worth, divided by the dollar value moved in a day, averaged over 90 days. Dmitry Kalichkin's smoother NVT.")]
    #[traversable(sheet = Price, group = Worth)]
    nvt_signal: LazyPerBlock<Multiple, State>,
}
