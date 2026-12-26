#![doc = env!("CARGO_PKG_DESCRIPTION")]
#![allow(clippy::type_complexity)]

mod addr;
mod also;
mod chain_counts;
mod compute;
mod dependencies;
mod has;
mod height;
mod height_lookup;
mod identity;
mod import;
mod lookback;
mod resolution;
mod timestamp;
mod tx_index;
mod views;

pub use dependencies::Dependencies;
pub use has::HasMappings;
pub use height_lookup::HeightMap;
pub use lookback::LookbackVecs;
pub use views::{HeightOfVec, LazyCumulativeIndexVec, LazyIndexCountVec, RangeMapLookupVec};

use bitview_primitives::leads;
use std::ops::Deref;

use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_primitives::{
    Day1, Day3, DifficultyEpoch, HalvingEpoch, Hour1, Hour4, Hour12, Minute10, Minute30, Month1,
    Month3, Month6, TxInIndex, TxOutIndex, Week1, Year1, Year10,
};
use bitview_traversable::Traversable;
use bitview_vecs::{BlockTimes, IndexSources, Midnights};
use bitview_primitives::{Height, OutputType, TxIndex, Version};
use vecdb::{Database, Rw, StorageMode};

use addr::{ScriptVecs, Vecs as AddressesVecs};
use chain_counts::ChainCounts;
use height::Vecs as HeightVecs;
use height_lookup::HeightLookup;
use identity::IdentityVecs;
use resolution::{DatedResolutionVecs, ResolutionVecs};
use timestamp::Timestamps;
use tx_index::Vecs as TxIndexVecs;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("mappings"), Version::new(9));
pub const ID: PluginId = STORAGE.id();

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Mining, group = OneByOne, also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    chain_counts: M::WriteOnly<ChainCounts>,
    #[traversable(skip)]
    sources: IndexSources,
    #[traversable(skip)]
    pub tx_heights: HeightLookup<TxIndex>,
    #[traversable(skip)]
    pub output_heights: HeightLookup<TxOutIndex>,
    #[traversable(skip)]
    pub input_heights: HeightLookup<TxInIndex>,
    #[traversable(sheet = Addresses, group = OneByOne)]
    addresses: AddressesVecs,
    #[traversable(sheet = Transactions, group = OneByOne)]
    #[traversable(lead = leads::OUTPUT_NUMBER_IN_ITS_KIND)]
    scripts: ScriptVecs,
    #[traversable(lead = "Period a block is in: the period's number, counted from Bitcoin's start.")]
    pub height: HeightVecs,
    pub difficulty_epoch: ResolutionVecs<DifficultyEpoch, M>,
    halving_epoch: ResolutionVecs<HalvingEpoch, M>,
    minute10: ResolutionVecs<Minute10, M>,
    minute30: ResolutionVecs<Minute30, M>,
    hour1: ResolutionVecs<Hour1, M>,
    hour4: ResolutionVecs<Hour4, M>,
    hour12: ResolutionVecs<Hour12, M>,
    pub day1: DatedResolutionVecs<Day1, M>,
    day3: DatedResolutionVecs<Day3, M>,
    week1: DatedResolutionVecs<Week1, M>,
    month1: DatedResolutionVecs<Month1, M>,
    month3: DatedResolutionVecs<Month3, M>,
    month6: DatedResolutionVecs<Month6, M>,
    year1: DatedResolutionVecs<Year1, M>,
    year10: DatedResolutionVecs<Year10, M>,
    #[traversable(sheet = Transactions, group = OneByOne)]
    pub tx_index: TxIndexVecs,
    /// Global zero-based transaction-input index in canonical blockchain order. At `txin_index`,
    /// returns the input index itself.
    #[traversable(sheet = Transactions, group = OneByOne)]
    #[traversable(lead = "Input number: its place among all inputs of the chain, counted from 0.")]
    txin_index: IdentityVecs<TxInIndex, TxOutIndex>,
    /// Global zero-based transaction-output index in canonical blockchain order. At
    /// `txout_index`, returns the output index itself.
    #[traversable(sheet = Transactions, group = OneByOne)]
    #[traversable(lead = "Output number: its place among all outputs of the chain, counted from 0.")]
    txout_index: IdentityVecs<TxOutIndex, OutputType>,
    pub timestamp: Timestamps<M>,
    block_times: M::WriteOnly<BlockTimes>,
    midnights: M::WriteOnly<Midnights>,
    // First block height inside each trailing duration (from the monotonic timestamps):
    // window starts for other plugins, not a public series.
    #[traversable(hidden)]
    pub lookback: LookbackVecs,
}

impl<M: StorageMode> Deref for Vecs<M> {
    type Target = IndexSources;

    fn deref(&self) -> &Self::Target {
        &self.sources
    }
}

impl Vecs {
    pub fn transaction_count_source(&self) -> LazyCumulativeIndexVec<Height, TxIndex> {
        self.chain_counts.transaction.clone()
    }

    pub fn input_count_source(&self) -> LazyCumulativeIndexVec<Height, TxInIndex> {
        self.chain_counts.input.clone()
    }

    pub fn output_count_source(&self) -> LazyCumulativeIndexVec<Height, TxOutIndex> {
        self.chain_counts.output.clone()
    }
}
