#![doc = env!("CARGO_PKG_DESCRIPTION")]

mod also;
mod batch;
mod breakdown;
mod by_kind;
mod compute;
mod dependencies;
mod import;
mod policy;

pub use dependencies::Dependencies;

use bitview_primitives::{Index, leads};
use bitview_plugin::{Plugin, PluginId, PluginStorage, Retired, SeriesAlias};
use bitview_plugin_indexer::FlagView;
use bitview_traversable::Traversable;
use bitview_error::Result;
use bitview_primitives::Version;
use vecdb::{AnyStoredVec, Database, Rw, StorageMode};

use bitview_primitives::Count;
use bitview_vecs::{IndexSources, LazyWindowStartVec, PerBlockCumulativeRolling, shapes::Windows};
use breakdown::{BucketVecs, KindBreakdownVecs, PolicyBreakdownVecs};

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("op_return"), Version::new(11));
pub const ID: PluginId = STORAGE.id();

/// v0.13.0's names of the two relay-limit categories, which read as full standardness: the same
/// series, each renamed whole.
fn aliases(vecs: &impl Traversable) -> Vec<SeriesAlias> {
    let tree = vecs.to_tree_node();
    [
        ("pre_v30_standard", "within_pre_v30_relay_limits"),
        ("pre_v30_nonstandard", "beyond_pre_v30_relay_limits"),
    ]
    .into_iter()
    .flat_map(|(earlier, current)| {
        SeriesAlias::branch(
            &tree,
            (&["policies", earlier], &format!("op_return_{earlier}")),
            (&["policies", current], &format!("op_return_{current}")),
        )
    })
    .collect()
}

/// Memo's series, one for each of the unrecognized kind's.
fn retired(vecs: &impl Traversable) -> Vec<Retired> {
    let mut retired = Vec::new();
    vecs.to_tree_node().for_each_leaf(&mut |leaf| {
        let series = &leaf.leaf.name;
        let Some(metric) = series.strip_prefix("op_return_unknown_") else { return };
        let index = if leaf.leaf.indexes.contains(&Index::Day1) { Index::Day1 } else { Index::Height };
        retired.push(Retired {
            name: format!("op_return_memo_{metric}"),
            what: "is gone: Memo's posts are on another chain, Bitcoin Cash, and what was counted here began with the same two bytes by chance",
            instead: vec![("the same of data of no recognized kind", series.clone(), index)],
        });
    });
    retired
}

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Transactions, group = ChainData, aliases = aliases(self), retired = retired(self), also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    /// Transactions that create at least one `op_return` output: `OP_RETURN` and then only pushes,
    /// Core's nulldata.
    /// Whether the transaction is one of them.
    #[traversable(group = OneByOne, lead = "Has an OP_RETURN: whether a transaction writes data on the chain that way.")]
    flag: FlagView,
    /// Metrics across every `op_return` output and every transaction creating at least one.
    #[traversable(flatten)]
    #[traversable(lead = leads::OP_RETURN_OUTPUTS)]
    total: BucketVecs<M>,
    /// Metrics by detected `OP_RETURN` payload protocol. Output bytes belong
    /// to one protocol, while transaction counts, full virtual sizes, and full
    /// fees are counted once for every protocol present in a transaction, so
    /// those metrics can overlap across protocols.
    #[traversable(lead = "OP_RETURN by protocol: data written on the chain, by the project whose format it follows.")]
    protocols: KindBreakdownVecs<M>,
    /// Metrics by the size and count limits of the pre-v30 `OP_RETURN` relay
    /// policy, over non-coinbase transactions. These categories check output
    /// count and data size only, not full relay standardness. `oversized` and `multiple` can
    /// overlap, and both are subsets of `beyond_pre_v30_relay_limits`;
    /// `within_pre_v30_relay_limits` is the complementary category.
    policies: PolicyBreakdownVecs<M>,
    /// `op_return` outputs by how many bytes follow the opcode.
    #[traversable(lead = "OP_RETURN over a size: how many write more than a set number of bytes.")]
    sizes: Sizes<M>,
}

/// Outputs over each limit: the difference of two is the outputs between them.
#[derive(Traversable)]
#[traversable(choice = "How long", opens = over_42_bytes)]
pub(crate) struct Sizes<M: StorageMode = Rw> {
    /// More than 42 bytes after the opcode.
    #[traversable(
        wrap = "over_42_bytes",
        rename = "output_count",
        client = "OutputCount",
        lead = "OP_RETURN outputs over 42 bytes."
    )]
    #[traversable(choice = "over 42 bytes")]
    over_42_bytes: PerBlockCumulativeRolling<Count, M>,
    /// More than 520 bytes after the opcode: more than one data push can hold.
    #[traversable(
        wrap = "over_520_bytes",
        rename = "output_count",
        client = "OutputCount",
        lead = "OP_RETURN outputs over 520 bytes."
    )]
    #[traversable(choice = "over 520 bytes")]
    over_520_bytes: PerBlockCumulativeRolling<Count, M>,
    /// More than 10,000 bytes after the opcode.
    #[traversable(
        wrap = "over_10k_bytes",
        rename = "output_count",
        client = "OutputCount",
        lead = "OP_RETURN outputs over 10,000 bytes."
    )]
    #[traversable(choice = "over 10,000 bytes")]
    over_10k_bytes: PerBlockCumulativeRolling<Count, M>,
}

impl Sizes {
    const LIMITS: [u32; 3] = [42, 520, 10_000];

    fn import(
        db: &Database,
        version: Version,
        indexes: &IndexSources,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        let over = |name: &str| {
            PerBlockCumulativeRolling::import(
                db,
                &format!("op_return_data_over_{name}_bytes_output_count"),
                version,
                indexes,
                window_starts,
            )
        };
        Ok(Self {
            over_42_bytes: over("42")?,
            over_520_bytes: over("520")?,
            over_10k_bytes: over("10k")?,
        })
    }

    fn all_mut(&mut self) -> [&mut PerBlockCumulativeRolling<Count>; 3] {
        [
            &mut self.over_42_bytes,
            &mut self.over_520_bytes,
            &mut self.over_10k_bytes,
        ]
    }

    /// Adds an output of `bytes` to a block's count over each limit.
    fn add_output(counts: &mut [u64; 3], bytes: u32) {
        for (count, limit) in counts.iter_mut().zip(Self::LIMITS) {
            *count += u64::from(bytes > limit);
        }
    }

    fn push_block(&mut self, counts: [u64; 3]) {
        for (over, count) in self.all_mut().into_iter().zip(counts) {
            over.push_block(Count::from(count));
        }
    }
}

impl Vecs {
    /// Every bucket: the total, then the protocols and the policies.
    fn buckets_mut(&mut self) -> impl Iterator<Item = &mut BucketVecs> {
        [&mut self.total]
            .into_iter()
            .chain(self.protocols.iter_mut())
            .chain(self.policies.iter_mut())
    }

    /// Every column a block pushes to, in all buckets.
    fn stored_mut(&mut self) -> Vec<&mut dyn AnyStoredVec> {
        let Self {
            total,
            protocols,
            policies,
            sizes,
            ..
        } = self;
        [total]
            .into_iter()
            .chain(protocols.iter_mut())
            .chain(policies.iter_mut())
            .flat_map(BucketVecs::stored_mut)
            .chain(sizes.iter_any_stored_mut())
            .collect()
    }
}
