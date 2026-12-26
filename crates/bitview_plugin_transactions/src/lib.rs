#![doc = env!("CARGO_PKG_DESCRIPTION")]
#![allow(clippy::type_complexity)]

mod also;
mod compute;
mod counts;
mod dependencies;
mod distribution;
mod features;
mod fees;
mod flagged;
mod has;
mod import;
mod inscription;
mod patterns;
mod resume;
mod versions;
mod vsize;

pub use dependencies::Dependencies;
pub use fees::{BlockComponents, Vecs as FeesVecs};
pub use has::HasTransactions;

use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_primitives::{Count, Count16};
use bitview_traversable::Traversable;
use bitview_vecs::{
    LazyPerSecondWindows, PerBlockCumulativeRolling, PerBlockFullFromCumulative,
    ValuePerBlockCumulativeRolling,
};
use bitview_primitives::Version;
use vecdb::{Database, Rw, StorageMode};

use counts::{Payments, Spending, Timelocks};
use features::Vecs as FeaturesVecs;
use flagged::{Classified, TxCount};
use inscription::Vecs as InscriptionVecs;
use patterns::Vecs as PatternsVecs;
use versions::Vecs as VersionsVecs;
use vsize::Vecs as VSizeVecs;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("transactions"), Version::new(9));
pub const ID: PluginId = STORAGE.id();

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Transactions, aliases = fees::aliases(), retired = distribution::retired(), also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,

    /// Number of transactions, including the coinbase transaction.
    #[traversable(group = First)]
    #[traversable(lead = "Transactions: how many were confirmed.", unit = "Transactions, the miners' own reward transactions included.")]
    pub count: PerBlockFullFromCumulative<Count16, M>,
    /// Non-coinbase transactions with neither an `OP_RETURN` output nor an inscription. Data written
    /// another way, as false keys or false script hashes, isn't told apart: those transactions count.
    #[traversable(group = Uses)]
    #[traversable(lead = "Plain transactions: ones that only move bitcoin, with no message, token or picture written in an OP_RETURN or an inscription.")]
    plain: TxCount<M>,
    #[traversable(group = Uses)]
    features: FeaturesVecs<M>,
    /// Transaction virtual size in vbytes: BIP-141 weight divided by four, rounded up.
    #[traversable(group = First)]
    vsize: VSizeVecs<M>,
    #[traversable(sheet = Fees, group = First)]
    pub fees: FeesVecs<M>,
    #[traversable(group = Uses)]
    inscription: InscriptionVecs<M>,
    #[traversable(group = Uses)]
    pub patterns: PatternsVecs<M>,
    /// Transactions nonstandard under Bitview's transaction-local approximation of
    /// default Bitcoin Core relay standardness at the represented block height.
    /// It checks version, size and weight, scripts and witnesses,
    /// signature-operation limits, dust, and `OP_RETURN` policy. It does not
    /// model node adoption, fee floors, mempool or package topology, conflicts or
    /// replacement, or node-specific settings. Modeled rules change after height
    /// 863,500 and at heights 892,500 and 921,000; coinbase transactions are not
    /// evaluated (never nonstandard).
    #[traversable(
        client = "TransactionsFlagged",
        lead = "Nonstandard: transactions Bitcoin Core's default policy likely wouldn't relay, as far as one transaction shows."
    )]
    #[traversable(group = Unusual)]
    pub nonstandard: Classified<M>,
    /// Counts every transaction, including coinbase, by its signed 32-bit
    /// Bitcoin transaction version.
    #[traversable(group = Written)]
    #[traversable(lead = "Transactions by version: the number each transaction opens with, which says what rules it may use.")]
    versions: VersionsVecs<M>,
    /// Sum of the input values of non-coinbase transactions. This equals their
    /// total output value plus transaction fees and is not adjusted to estimate
    /// economic payment volume.
    #[traversable(group = First)]
    #[traversable(lead = "Transfer volume: the bitcoin transactions moved, change included.")]
    pub transfer_volume: ValuePerBlockCumulativeRolling<M>,
    /// An estimate: one payment for each output of a transaction, leaving out those that only carry
    /// data (OP_RETURN) and, when two or more remain, one taken to be the change.
    #[traversable(group = First)]
    #[traversable(lead = "Payments: a transaction can pay several people at once, and each one counts.")]
    payments: Payments<M>,
    /// Transactions by their timelocks.
    #[traversable(group = Uses)]
    #[traversable(lead = "Locked until later: transactions that name a block or a time to wait for (a timelock), though not all are held to it.")]
    timelocks: Timelocks<M>,
    /// Non-coinbase transactions by which of their inputs spend SegWit: a witness program, native
    /// or nested. Every such spend has a witness but pay-to-anchor's, which is empty.
    #[traversable(lead = "Spending SegWit or older: transactions by the coins they spend: SegWit ones, whose signatures take less space, older ones, or both.")]
    #[traversable(group = Written)]
    spending: Spending<M>,
    /// Transactions spending the single dust output of a fee-less transaction in the same block,
    /// as Core's policy relays it since version 29.
    #[traversable(lead = "Passing dust, spent at once: transactions spending a tiny output (ephemeral dust) that a transaction without a fee made in the same block, only for that.")]
    #[traversable(group = Unusual)]
    ephemeral_dust: PerBlockCumulativeRolling<Count, M>,
    /// Transactions with an input spending an output of their own block.
    #[traversable(lead = "Spent in the block it was made: transactions that spend a coin made in their own block.")]
    #[traversable(group = Uses)]
    same_block_spending: PerBlockCumulativeRolling<Count, M>,
    /// Transaction rate, including coinbase transactions.
    #[traversable(group = First)]
    #[traversable(lead = "Transactions a second: how many are confirmed each second.")]
    per_second: LazyPerSecondWindows,
}
