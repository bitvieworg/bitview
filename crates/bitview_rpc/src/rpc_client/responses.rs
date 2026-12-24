//! The fields Bitview reads of Bitcoin Core's RPC answers, under Core's names. serde skips
//! every other field, so Core adding or reshaping those changes nothing here.

use bitcoin::BlockHash;
use serde::Deserialize;

/// `getblockcount`: the best chain's height.
#[derive(Deserialize)]
pub struct GetBlockCount(pub u64);

/// `waitfornewblock`: the tip when it answered.
#[derive(Deserialize)]
pub struct WaitForNewBlock {
    pub hash: BlockHash,
}

/// `getblockheader`, verbose.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GetBlockHeaderVerbose {
    /// Zero or less when the block is off the best chain.
    pub confirmations: i64,
    pub height: i64,
    /// The header's time field.
    pub time: u32,
    /// `None` at genesis.
    #[serde(rename = "previousblockhash")]
    pub previous_block_hash: Option<BlockHash>,
}

/// One of `getchaintips`' tips.
#[derive(Debug, Clone, Deserialize)]
pub struct GetChainTip {
    pub height: u32,
    pub hash: BlockHash,
    /// The tip's blocks off the best chain.
    pub branchlen: u32,
    pub status: String,
}

/// `getmempoolinfo`.
#[derive(Deserialize)]
pub struct GetMempoolInfo {
    /// In BTC per kvB.
    #[serde(rename = "mempoolminfee")]
    pub mempool_min_fee: f64,
    /// In BTC per kvB. Core says it since 24.0: an older node's is the default it had.
    #[serde(rename = "incrementalrelayfee", default = "GetMempoolInfo::old_incremental_relay_fee")]
    pub incremental_relay_fee: f64,
    /// Whether the node finished loading its saved mempool (false while it reloads after a
    /// restart: the listing then lacks what it hasn't read back yet).
    pub loaded: bool,
    /// The bytes it may take in memory.
    #[serde(rename = "maxmempool")]
    pub max_mempool: u64,
}

impl GetMempoolInfo {
    fn old_incremental_relay_fee() -> f64 {
        0.000_01
    }
}

/// `getblockchaininfo`.
#[derive(Deserialize)]
pub struct GetBlockchainInfo {
    pub chain: String,
    pub blocks: i64,
    pub headers: i64,
    /// The node's estimate of its block and undo files' bytes.
    pub size_on_disk: u64,
    /// Whether the node deletes old block files.
    pub pruned: bool,
    /// Core's own word on whether it is still in its initial block download: true while its best chain's work is below
    /// the minimum or its tip is older than `-maxtipage` (a day), and so through its headers presync, where `headers`
    /// and `blocks` are both 0. Once false it stays false until Core restarts.
    pub initialblockdownload: bool,
}

impl GetBlockchainInfo {
    /// What `wait_for_synced_node` waits for: every header the node knows validated, and out of its initial block
    /// download. A regtest node has no peers to download from, and Core keeps it in that download at genesis and
    /// whenever its tip is over a day old, so there only the headers count.
    pub(super) fn synced(&self) -> bool {
        self.headers == self.blocks && (!self.initialblockdownload || self.chain == "regtest")
    }

    /// How far a node that isn't synced is.
    pub(super) fn progress(&self) -> String {
        let (at, alone) = match (self.blocks, self.headers) {
            // Before its first header, or while it checks how much work all of them hold.
            (0, 0) => ("it has just begun".to_owned(), ""),
            (blocks, headers) if blocks == headers => (
                format!("block {blocks} of {headers}"),
                " (with no peer and a last block over a day old it stays so: connect it, or start it with -maxtipage)",
            ),
            (blocks, headers) => (format!("block {blocks} of {headers}"), ""),
        };
        format!("Bitcoin Core is still syncing: {at}. Bitview goes on once it's done{alone}")
    }
}
