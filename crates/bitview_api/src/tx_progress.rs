use bitview_primitives::{BlockHash, Height, Sats, Timestamp, Txid, VSize};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where a payment stands. Every field is always there, null where it says nothing of the state or
/// can't be told.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TxProgress {
    pub state: TxState,
    /// When this server's node first saw it waiting: null once that is no longer remembered.
    pub first_seen: Option<Timestamp>,
    /// Its place in the line, while it waits. Null for the moment between a new block and the
    /// mempool following it, and so are `minutes`, `fee`, `vsize` and `bump`.
    pub position: Option<MempoolPosition>,
    /// When it should be in a block, counted from now, while it waits in the next three blocks'
    /// worth of the line (`position.block` 0 to 2). Null further back, where a time is wrong too
    /// often, and when `early` and `late` would be over 6 hours apart: it may take hours or days.
    /// Null once ten blocks have passed it over, taking payments as cheap or cheaper since it came
    /// (or since the last one it is mined with did): a time told then was wrong more often than
    /// right. Null too until this server has followed the mempool for an hour without a gap of 5
    /// minutes, and once its node hasn't answered for that long.
    pub minutes: Option<LandingMinutes>,
    /// What it pays now, in all, while it waits (sats, not a rate)
    #[schemars(example = 282)]
    pub fee: Option<Sats>,
    /// Its size as fee rates count it, while it waits (vbytes): an amount in sats over it is a rate in sat/vB. Larger than its weight / 4 where it holds many signature operations
    #[schemars(example = 141)]
    pub vsize: Option<VSize>,
    /// What a new version of it would have to pay in place of `fee`, while it waits. Only whoever
    /// sent it can make one, not whoever is to receive it. Null when that can't be told: the
    /// server's operator ranks it, or one it waits with, by other than its fee.
    pub bump: Option<TxBump>,
    /// The block that holds it, once mined.
    pub block: Option<TxBlock>,
    /// What took its place, once replaced: the last version, when that one was replaced too.
    pub replaced_by: Option<TxReplacement>,
}

/// `waiting`: in the mempool. `mined`: in a block of the chain. `replaced`: another payment spent
/// the same coins, or those of a payment this one spent from, and took its place in the mempool;
/// until that one is in a block, this one can still be mined instead. `dropped`: this server saw it
/// leave the mempool with neither a replacement nor a block; it may still wait on other nodes.
/// `unknown`: not seen here yet, or no longer remembered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TxState {
    Waiting,
    Mined,
    Replaced,
    Dropped,
    Unknown,
}

/// Where a waiting transaction stands in the mempool's line, the order the projected blocks take
/// it in: exact in the projected blocks, by rank only past them. Transactions that pay for one
/// another (CPFP) and are mined together hold one place: what is ahead of one is ahead of them all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MempoolPosition {
    /// Its projected block, 0 the next one, as `/api/v1/fees/mempool-blocks` lists them. That
    /// list's last entry can hold more than a block: the count goes on through it, one more for
    /// each block's worth of room ahead there, so it is an estimate from that entry on.
    #[schemars(example = 12)]
    pub block: u32,
    /// Room taken ahead of it, from the front of the line (vbytes)
    #[schemars(example = 12_480_112)]
    pub vsize_ahead: VSize,
    /// Number of transactions ahead of it
    #[schemars(example = 48_211)]
    pub count_ahead: u32,
}

/// Minutes from now until a waiting payment is in a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LandingMinutes {
    /// The earliest that is likely: 0 when the next block can take it
    #[schemars(example = 4)]
    pub early: u32,
    /// The latest that is likely: one in ten comes later, or never
    #[schemars(example = 71)]
    pub late: u32,
    /// The middle: about as likely sooner as later, but more often later at the lowest rates
    #[schemars(example = 23)]
    pub likely: u32,
}

/// What a new version of a waiting payment would have to pay, in all (sats, not a rate), spending
/// the same coins and as big as this one, give or take what signing anew changes (2% allowed for it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TxBump {
    /// The least this server's node would take it for in place of this one (sats): more than this
    /// one and every payment that spends from it pay together, since all of them go. Other nodes
    /// can ask for more.
    #[schemars(example = 1_410)]
    pub least: Sats,
    /// What would put it three tenths of a block from the front of the line as the mempool stands
    /// now (sats). That is no promise of the next block: of the payments that stood that far
    /// forward, about 7 in 10 got it, since dearer ones keep coming until it is found. It pays for
    /// parents that wait and pay too little, and is never under `least`. Null when it is that far
    /// forward already.
    #[schemars(example = 2_115)]
    pub next_block: Option<Sats>,
}

/// The block that holds a transaction.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TxBlock {
    pub height: Height,
    pub hash: BlockHash,
    /// Its header's time
    pub time: Timestamp,
}

/// What took a payment's place, and where that one stands.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TxReplacement {
    pub txid: Txid,
    pub state: TxState,
}
