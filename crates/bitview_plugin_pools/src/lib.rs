#![doc = env!("CARGO_PKG_DESCRIPTION")]

mod also;
mod compute;
mod concentration;
mod dependencies;
mod has;
mod import;
mod pool;
mod pool_heights;
mod template_groups;

pub use dependencies::Dependencies;
pub use has::HasPools;
pub use pool::PoolVecs;
pub use template_groups::MEMBERS;

use std::{collections::BTreeMap, fmt::Display, ops::Deref};

use bitview_plugin::{Plugin, PluginId, PluginStorage, SeriesAlias};
use bitview_primitives::{Count, PoolSlug, Pools};
use bitview_traversable::{AnyExportableVec, AnyStoredVec, Traversable, TreeNode, Whole};
use bitview_vecs::{CumulativeRolling, DayVec, PerBlockCumulativeRolling};
use bitview_primitives::Height;
use vecdb::{BytesVec, Database, Rw, StorageMode, Version, ZeroCopyVec};

use concentration::Concentration;
use pool_heights::{PoolHeights, Running};

pub const STORAGE: PluginStorage =
    PluginStorage::new(PluginId::new("pools"), Version::new(13)).mainnet_only();
pub const ID: PluginId = STORAGE.id();

pub fn pools() -> &'static Pools {
    if STORAGE.available() {
        bitview_primitives::mainnet_pools()
    } else {
        Pools::empty()
    }
}

/// What a pool's series ids start with.
fn series_prefix(slug: impl Display) -> String {
    format!("pool_{slug}")
}

/// BTC.com's name before it became CloverPool, the same pool (v0.13.0 had it): its series, renamed
/// whole. None off mainnet, where no pool has series.
fn aliases(pools: &BySlug) -> Vec<SeriesAlias> {
    let Some(pool) = pools.get(&PoolSlug::CloverPool) else {
        return Vec::new();
    };
    let earlier = "btccom";
    SeriesAlias::branch(
        &pool.to_tree_node(),
        (&[earlier], &series_prefix(earlier)),
        (&[], &series_prefix(PoolSlug::CloverPool)),
    )
}

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Mining, group = Pools, aliases = aliases(&self.by_slug), also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    pools: M::WriteOnly<&'static Pools>,

    /// Mining pool attributed to each block: the first pool in the known-pool list that matches
    /// either a payout address among the coinbase transaction's outputs or, by case-insensitive
    /// substring, the coinbase tag (mempool.space's order). Unmatched blocks are `unknown`.
    #[traversable(lead = "Who mined each block: the mining pool that found it, as far as the block tells.")]
    pub block_pool: M::Stored<BytesVec<Height, PoolSlug>>,
    /// Per block, its pool's running totals through it; read through `heights`.
    totals: M::WriteOnly<ZeroCopyVec<Height, Running>>,
    #[traversable(skip)]
    pub heights: PoolHeights,
    // Each known mining pool, plus `unknown` for unattributed blocks.
    #[traversable(flatten)]
    #[traversable(lead = "Pool: miners who work together and share what they earn.")]
    pub by_slug: BySlug,
    /// What the largest pools of each day found, ranked by that day's blocks: how concentrated
    /// mining is. Divided by the day's blocks, counts like these make what is called a mining
    /// centralization index.
    #[traversable(lead = "The largest pools together: how many of a day's blocks they found.")]
    concentration: Concentration<M>,
    /// The same, with AntPool and the pools sharing its block templates counted as one:
    /// `pool_antpool_group_block_count_cumulative` says which, from which heights and on what evidence.
    /// That AntPool writes the templates is assumed. A pool only some of whose blocks match the group's
    /// jobs, as Luxor's and SECPOOL's do, stays a pool of its own: the chain doesn't show which.
    #[traversable(lead = "The largest pools, AntPool's group as one: how many of a day's blocks they found, with the pools that share AntPool's block templates counted as one.")]
    concentration_grouped: Concentration<M>,
    /// The pool that found the most blocks each day; on a tie, the one that reached that count
    /// first. `unknown` on a day no pool claims a block of.
    #[traversable(lead = "The day's biggest pool: the mining pool that found the most blocks.")]
    top_pool: M::Stored<DayVec<PoolSlug, Whole>>,
    /// AntPool counts throughout; Binance Pool, Ultimus and Mining Squared from height 743,088 (the
    /// first block of 2022-07-01), CloverPool from 748,849, Poolin from 765,204, Braiins from 820,859
    /// to below 956,102, BitFuFu from 872,580 to below 894,246, RedRock from 910,338 and WhitePool from
    /// 956,117.
    ///
    /// Who shares templates isn't on-chain: it is read from the jobs pools send their miners, on record
    /// only since June 2024. Who was in the group before is assumed, also for the 1,829 blocks Binance
    /// Pool and CloverPool found from April to October 2023 that paid other addresses, and so is that
    /// AntPool writes the templates. A pool only some of whose blocks match the group's jobs, as Luxor's
    /// and SECPOOL's do, isn't counted: the chain doesn't show which.
    ///
    /// AntPool's own blocks come from several template builders, some of which also build the other
    /// pools' blocks. About half of those pools' blocks since April 2025 come from builders that
    /// AntPool's own blocks don't use. Which builder made a block is read from one byte of its coinbase:
    /// that is our interpretation.
    #[traversable(
        wrap = "groups/antpool",
        rename = "block_count",
        lead = "AntPool's group: how many blocks were found by AntPool and the pools that share AntPool's block templates.",
        unit = "Blocks."
    )]
    antpool_group: CumulativeRolling<Count, M>,
    /// Blocks whose coinbase tag holds `Sv2/` in any letter case, as MARA Pool's first did at height
    /// 975,369: what a pool says of its own blocks, taken as said and with no hand overrides, so a
    /// block mined over Stratum V2 without the tag isn't counted.
    #[traversable(
        wrap = "stratum_v2",
        rename = "tagged_block_count",
        lead = "Stratum V2: how many blocks were tagged by a pool as mined over Stratum V2.",
        unit = "Blocks."
    )]
    stratum_v2_tagged: PerBlockCumulativeRolling<Count, M>,
}

/// Each pool's series, by its slug: their descriptions led by the pool they're of (see `Pool::lead`).
#[derive(Clone)]
pub struct BySlug(BTreeMap<PoolSlug, PoolVecs>);

impl Deref for BySlug {
    type Target = BTreeMap<PoolSlug, PoolVecs>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Traversable for BySlug {
    fn to_tree_node(&self) -> TreeNode {
        self.0.to_tree_node()
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.0.iter_any_exportable()
    }

    fn iter_any_visible(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.0.iter_any_visible()
    }

    fn iter_any_stored(&self) -> impl Iterator<Item = &dyn AnyStoredVec> {
        self.0.iter_any_stored()
    }

    fn iter_any_stored_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStoredVec> {
        self.0.iter_any_stored_mut()
    }

    fn collect_series_metadata<'a>(
        &'a self,
        path_fragments: &mut Vec<bitview_traversable::MetadataFragment>,
        metadata: &mut BTreeMap<&'a str, Vec<bitview_traversable::MetadataFragment>>,
    ) {
        let pools = pools();
        for (slug, vecs) in &self.0 {
            let pool = pools.get(*slug);
            let lead = bitview_traversable::MetadataFragment::Description(
                bitview_traversable::Fragment::Choice {
                    of: "Pool",
                    word: pool.name,
                    lead: pool.lead,
                    // (The largest.)
                    opens: *slug == PoolSlug::FoundryUsa,
                },
            );
            path_fragments.push(lead);
            vecs.collect_series_metadata(path_fragments, metadata);
            let popped = path_fragments.pop();
            debug_assert_eq!(popped, Some(lead));
        }
    }
}
