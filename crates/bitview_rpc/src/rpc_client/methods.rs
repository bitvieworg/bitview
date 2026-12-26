use std::{
    // Outsiders choose txids and outpoints: maps over them take std's keyed SipHash.
    collections::HashMap,
    thread::sleep,
    time::{Duration, Instant},
};

use bitcoin::{
    BlockHash as BitcoinBlockHash, Network, ScriptBuf, Transaction, Txid as BitcoinTxid,
    consensus::encode,
};
use bitview_error::{Error, Result};
use bitview_primitives::{
    Bitcoin, BlockHash, Chain, FeeRate, Height, MempoolEntryInfo, Sats, Timestamp, TxOut, Txid,
    Vout,
};
use serde_json::{from_str, json, value::RawValue};
use tracing::{debug, info, warn};

use super::{
    BlockSpends, Client, NOW,
    mempool_entry::MempoolEntry,
    mempool_observation::MempoolObservation,
    responses::{
        GetBlockCount, GetBlockHeaderVerbose, GetBlockchainInfo, GetChainTip, GetMempoolInfo,
        WaitForNewBlock,
    },
    rpc_call::RpcCall,
    txid_array_parser::parse_txid_array,
};

/// Bitcoin Core's `-5` (`RPC_INVALID_ADDRESS_OR_KEY`): a block hash the node
/// doesn't know, or a confirmed transaction queried without `-txindex`. The
/// mempool fetcher tolerates these per-item failures silently.
const RPC_NOT_FOUND: i32 = -5;
const NO_ARGS: [(); 0] = [];
/// How often a wait for the node's own sync says how far it is.
const SAY_EVERY: Duration = Duration::from_secs(10);

/// Per-batch request count for `get_block_hashes_range`,
/// `fetch_new_pool_data`, and `get_tx_outs`. Sized so the JSON
/// request body stays well under a megabyte and bitcoind doesn't spend
/// too long on a single batch before yielding results. Mixed mempool batches send
/// two requests per txid.
const BATCH_CHUNK: usize = 2000;

impl Client {
    /// Full current best-chain identity for bracketing related observations.
    pub fn get_best_block_hash(&self) -> Result<BlockHash> {
        let hash: BitcoinBlockHash = self.0.call_with_retry("getbestblockhash", &NO_ARGS)?;
        Ok(hash.into())
    }

    /// The node's tip once it isn't `from`, at once if it already isn't, or after `timeout` whatever
    /// it is (under the client's own 60 s for a read). Holds one of the node's RPC threads meanwhile.
    /// Needs Bitcoin Core 30: older ones take no `from` and refuse the call.
    pub fn wait_for_tip_change(&self, from: &BlockHash, timeout: Duration) -> Result<BlockHash> {
        let from: &BitcoinBlockHash = from.into();
        let tip: WaitForNewBlock = self
            .0
            .call_with_retry("waitfornewblock", &(timeout.as_millis() as u64, from))?;
        Ok(tip.hash.into())
    }

    /// Convert one of bitcoind's fee rates (BTC/kvB f64) to sat/vB. Round-trip
    /// via integer sat/kvB (bitcoind's native CFeeRate unit) so JSON f64 drift
    /// cannot move an exact sat/vB boundary upward.
    fn build_fee_rate(btc_per_kvb: f64) -> Result<FeeRate> {
        let sat_per_kvb = (btc_per_kvb * 100_000_000.0).round();
        if !btc_per_kvb.is_finite() || btc_per_kvb < 0.0 || sat_per_kvb >= u64::MAX as f64 {
            return Err(Error::Parse(format!(
                "mempool fee rate out of range: {btc_per_kvb}"
            )));
        }
        Ok(FeeRate::from_milli(sat_per_kvb as u64))
    }

    /// Core's verdict on a block extending its tip (`getblocktemplate` in proposal mode: every
    /// check but proof of work), the block as hex: `None` when valid, else Core's reason.
    pub fn propose_block(&self, block_hex: &str) -> Result<Option<String>> {
        self.0.call_with_retry(
            "getblocktemplate",
            &(json!({ "mode": "proposal", "data": block_hex }),),
        )
    }

    /// Submits a transaction, as hex, once, giving up waiting at `deadline`: its txid once the
    /// node accepts it. Blocking. Core's decode and policy refusals come back as `TxRejected`, the
    /// client's fault; any other failure after the request left leaves the outcome unknown: the
    /// node may hold it.
    pub fn send_raw_transaction(&self, hex: &str, deadline: Instant) -> Result<Txid> {
        match self.0.call_once::<BitcoinTxid, _>("sendrawtransaction", &[hex], deadline) {
            Ok(txid) => Ok(txid.into()),
            Err(Error::Rpc(rpc)) if matches!(rpc.code, -22 | -25 | -26 | -27) => {
                Err(Error::TxRejected(rpc.message))
            }
            Err(error) => Err(error),
        }
    }

    /// The best chain's tip height.
    pub fn get_last_height(&self) -> Result<Height> {
        let r: GetBlockCount = self.0.call_with_retry("getblockcount", &NO_ARGS)?;
        Ok(Height::from(r.0))
    }

    /// The height of the best chain of headers, past the blocks while the node catches up, and the node's estimate of its
    /// block and undo files' bytes
    /// (`size_on_disk`), from one `getblockchaininfo`: one moment, one method the node must allow.
    pub fn get_tip_height_and_blocks_size(&self) -> Result<(Height, u64)> {
        let info = self.get_blockchain_info()?;
        Ok((Height::from(info.headers as u64), info.size_on_disk))
    }

    pub fn get_block_header_info<'a, H>(&self, hash: &'a H) -> Result<GetBlockHeaderVerbose>
    where
        &'a H: Into<&'a BitcoinBlockHash>,
    {
        let hash: &BitcoinBlockHash = hash.into();
        self.0.call_with_retry("getblockheader", &(hash,))
    }

    /// The tip of every branch the node knows, the best chain's included.
    pub fn get_chain_tips(&self) -> Result<Vec<GetChainTip>> {
        self.0.call_with_retry("getchaintips", &NO_ARGS)
    }

    /// Whether the node knows of 1 to `within` blocks past `last`, each of its best branches going on from the block it has
    /// connected there: that block then stays while it connects them. False in any doubt, a refused call included.
    pub fn goes_on_from(&self, last: Height, within: u32) -> bool {
        let Ok(mut tips) = self.get_chain_tips() else {
            return false;
        };
        // The best by height, whatever else its status: blocks that came and aren't connected yet change it.
        tips.retain(|tip| tip.status != "invalid");
        let best = tips.iter().map(|tip| tip.height).max().unwrap_or_default();
        tips.retain(|tip| tip.height == best);
        (1..=within).contains(&best.saturating_sub(*last))
            && tips.iter().all(|tip| tip.height - tip.branchlen >= *last)
    }

    /// The canonical block hashes of the inclusive height range `start..=end`, in height order,
    /// in sequential batches of `BATCH_CHUNK` (2,000) requests, each retried as single calls are
    /// (lost connections, the node warming up).
    pub fn get_block_hashes_range(&self, start: Height, end: Height) -> Result<Vec<BlockHash>> {
        let heights: Vec<u32> = (*start..=*end).collect();
        let mut hashes = Vec::with_capacity(heights.len());
        for chunk in heights.chunks(BATCH_CHUNK) {
            let calls = chunk.iter().map(|height| RpcCall::new("getblockhash", &(height,)));
            for raw in self.0.call_batch(calls)? {
                let hash: BitcoinBlockHash = raw
                    .and_then(|raw| Ok(from_str(raw.get())?))
                    .map_err(|e| Error::Parse(format!("batch getblockhash result: {e}")))?;
                hashes.push(BlockHash::from(hash));
            }
        }
        Ok(hashes)
    }

    /// The chain tip (`getbestblockhash`), the live mempool txids (`getrawmempool false`),
    /// `mempoolminfee` and `incrementalrelayfee` (`getmempoolinfo`) and the modified fees of
    /// prioritised transactions
    /// (`getprioritisedtransactions`), in one batched round trip. A failed priority read retains
    /// `previous` with a warning; membership still updates.
    pub fn fetch_mempool_state(
        &self,
        previous: &[(Txid, i64)],
    ) -> Result<MempoolObservation> {
        let calls = [
            RpcCall::new("getbestblockhash", &NO_ARGS),
            // Before the listing (Core runs a batch in order): a load reported finished was
            // finished when the listing was taken.
            RpcCall::new("getmempoolinfo", &NO_ARGS),
            RpcCall::new("getrawmempool", &(false,)),
            RpcCall::new("getprioritisedtransactions", &NO_ARGS),
        ];
        let [tip_raw, info_raw, txids_raw, priorities_raw] =
            <[_; 4]>::try_from(self.0.call_batch(calls)?).expect("one result per call");
        let tip: String = from_str(tip_raw?.get())?;
        let info: GetMempoolInfo = from_str(info_raw?.get())?;

        Ok(MempoolObservation {
            live_txids: parse_txid_array(txids_raw?.get())?,
            min_fee: Self::build_fee_rate(info.mempool_min_fee)?,
            incremental_fee: Self::build_fee_rate(info.incremental_relay_fee)?,
            tip_hash: Self::parse_block_hash(&tip, "getbestblockhash")?,
            loaded: info.loaded,
            modified_fees: Self::modified_fees(priorities_raw, previous),
        })
    }

    fn modified_fees(raw: Result<Box<RawValue>>, previous: &[(Txid, i64)]) -> Box<[(Txid, i64)]> {
        Self::build_modified_fees(raw).unwrap_or_else(|error| {
            warn!(%error, "getprioritisedtransactions: stale ranking metadata, retaining previous modified fees");
            previous.into()
        })
    }

    /// Unsupported (-32601) alone permits base-fee compatibility. An empty successful map,
    /// a transient RPC error and malformed metadata are different observations.
    fn build_modified_fees(raw: Result<Box<RawValue>>) -> Result<Box<[(Txid, i64)]>> {
        #[derive(serde::Deserialize)]
        struct Prioritised {
            in_mempool: bool,
            modified_fee: Option<i64>,
        }
        let raw = match raw {
            Ok(raw) => raw,
            Err(Error::Rpc(rpc)) if rpc.code == -32601 => {
                debug!("getprioritisedtransactions unsupported: local projection uses base fees");
                return Ok(Box::default());
            }
            Err(error) => return Err(error),
        };
        let map: HashMap<Txid, Prioritised> = from_str(raw.get())?;
        let mut modified = Vec::new();
        for (txid, priority) in map {
            if !priority.in_mempool {
                continue;
            }
            let fee = priority.modified_fee.ok_or_else(|| Error::Parse("live priority entry lacks modified_fee".into()))?;
            modified.push((txid, fee));
        }
        modified.sort_unstable_by_key(|(txid, _)| **txid);
        Ok(modified.into())
    }

    /// The outputs at `outpoints` from the node's UTXO set (`gettxout`, the mempool's spends not
    /// counted): what a pending transaction's confirmed parents left it, with no `-txindex`
    /// needed. One the set doesn't hold (unknown, or spent in a block) is left out, and so is a
    /// batch that fails: the others' answers stand.
    pub fn get_tx_outs(&self, outpoints: &[(Txid, Vout)]) -> HashMap<(Txid, Vout), TxOut> {
        #[derive(serde::Deserialize)]
        struct Unspent {
            value: Bitcoin,
            #[serde(rename = "scriptPubKey")]
            script: Script,
        }
        #[derive(serde::Deserialize)]
        struct Script {
            hex: String,
        }
        let mut out = HashMap::with_capacity(outpoints.len());
        for chunk in outpoints.chunks(BATCH_CHUNK) {
            let calls = chunk.iter().map(|(txid, vout)| {
                let txid: &BitcoinTxid = txid.into();
                RpcCall::new("gettxout", &(txid, u32::from(*vout), false))
            });
            let results = match self.0.call_batch(calls) {
                Ok(results) => results,
                Err(error) => {
                    warn!(%error, outpoints = chunk.len(), "gettxout batch failed");
                    continue;
                }
            };
            for (outpoint, result) in chunk.iter().zip(results) {
                let unspent = result.and_then(|raw| Ok(from_str::<Option<Unspent>>(raw.get())?));
                match unspent {
                    Ok(Some(unspent)) => match ScriptBuf::from_hex(&unspent.script.hex) {
                        Ok(script) => {
                            out.insert(*outpoint, TxOut::from((script, Sats::from(unspent.value))));
                        }
                        Err(error) => debug!(%error, "gettxout: an unreadable script"),
                    },
                    Ok(None) => {}
                    Err(error) => debug!(%error, "gettxout batch: item failed"),
                }
            }
        }
        out
    }

    /// The block of that hash, wherever the node keeps it.
    pub fn get_block(&self, hash: &BlockHash) -> Result<bitcoin::Block> {
        let hash: &BitcoinBlockHash = hash.into();
        let hex: String = self.0.call_with_retry("getblock", &(hash, 0))?;
        let block: bitcoin::Block = encode::deserialize_hex(&hex)?;
        // (Core sends what its file holds, unread.)
        if block.block_hash() != *hash {
            return Err(Error::NotFound(format!("Bitcoin Core's copy of block {hash} is damaged")));
        }
        Ok(block)
    }

    /// Block `hash`'s transactions and what their inputs spend (`getblock` raw, decoded once).
    pub fn get_block_spends(&self, hash: &BlockHash) -> Result<BlockSpends> {
        let block = self.get_block(hash)?;
        let mut spends = Vec::new();
        let txids = block
            .txdata
            .iter()
            .map(|tx| {
                let txid = Txid::from(tx.compute_txid());
                if !tx.is_coinbase() {
                    spends.extend(tx.input.iter().map(|input| {
                        let outpoint = &input.previous_output;
                        ((Txid::from(outpoint.txid), Vout::from(outpoint.vout)), txid)
                    }));
                }
                txid
            })
            .collect();
        Ok(BlockSpends {
            prev: BlockHash::from(block.header.prev_blockhash),
            txids,
            spends,
        })
    }

    /// Fetch the entries and bodies of `txids` with paired `getmempoolentry` and
    /// `getrawtransaction` calls. Delivers matching pairs as each batch arrives. The caller
    /// can retry missing pairs after item errors or a failed round trip.
    pub fn fetch_new_pool_data(
        &self,
        txids: &[Txid],
        mut paired: impl FnMut(MempoolEntryInfo, Transaction),
    ) -> Result<()> {
        for chunk in txids.chunks(BATCH_CHUNK) {
            let calls = chunk.iter().flat_map(|txid| {
                let txid: &BitcoinTxid = txid.into();
                [
                    RpcCall::new("getmempoolentry", &(txid,)),
                    RpcCall::new("getrawtransaction", &(txid, false)),
                ]
            });
            let mut results = self.0.call_batch(calls)?.into_iter();
            for txid in chunk {
                let entry = results
                    .next()
                    .expect("one result per call")
                    .and_then(|raw| from_str::<MempoolEntry>(raw.get())?.into_info(*txid));
                let entry = Self::pool_item(entry, "getmempoolentry", txid);
                let tx = results
                    .next()
                    .expect("one result per call")
                    .and_then(|raw| Self::decode_raw_tx(&raw));
                let tx = Self::pool_item(tx, "getrawtransaction", txid);
                // A witness change between the two calls invalidates the pair.
                match (entry, tx) {
                    (Some(entry), Some(tx)) if tx.compute_wtxid() == entry.wtxid => {
                        paired(entry, tx)
                    }
                    (Some(_), Some(_)) => {
                        debug!(%txid, "mempool RPC pair's witness changed between its calls")
                    }
                    _ => {}
                }
            }
        }

        Ok(())
    }

    fn pool_item<T>(result: Result<T>, method: &str, txid: &Txid) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(Error::Rpc(rpc)) if rpc.code == RPC_NOT_FOUND => None,
            Err(error) => {
                debug!(method, %txid, %error, "mempool RPC batch item failed");
                None
            }
        }
    }

    /// Whether `hash` is on the node's best chain: false off it or unknown.
    pub fn is_in_best_chain(&self, hash: &BlockHash) -> Result<bool> {
        match self.get_block_header_info(hash) {
            Ok(info) => Ok(info.confirmations > 0),
            Err(Error::Rpc(rpc)) if rpc.code == RPC_NOT_FOUND => Ok(false),
            Err(e) => Err(e),
        }
    }

    fn get_blockchain_info(&self) -> Result<GetBlockchainInfo> {
        self.0.call_with_retry("getblockchaininfo", &NO_ARGS)
    }

    /// Since when the node leaves calls unanswered, `None` while it answers: as the last call found
    /// it, without asking.
    pub fn silent_since(&self) -> Option<Timestamp> {
        self.0.silent_since()
    }

    /// How many other nodes the node is connected to, in or out.
    pub fn get_connection_count(&self) -> Result<u32> {
        self.0.call_with_retry("getconnectioncount", &NO_ARGS)
    }

    /// Whether the node deletes old block files.
    pub fn is_pruned(&self) -> Result<bool> {
        Ok(self.get_blockchain_info()?.pruned)
    }

    /// The chain of [`Self::get_network`].
    pub fn chain(&self) -> Result<&'static Chain> {
        self.get_network().map(Chain::for_network)
    }

    /// Bitcoin network the connected node is running on, derived from
    /// `getblockchaininfo.chain`.
    pub fn get_network(&self) -> Result<Network> {
        let chain = self.get_blockchain_info()?.chain;
        Network::from_core_arg(&chain)
            .map_err(|e| Error::Parse(format!("getblockchaininfo.chain '{chain}': {e}")))
    }

    /// Errs with how far the node is while it isn't [`GetBlockchainInfo::synced`].
    pub fn check_synced(&self) -> Result<()> {
        let info = self.get_blockchain_info()?;
        if info.synced() { Ok(()) } else { Err(Error::NodeNotReady(info.progress())) }
    }

    /// Whether the node has every block there is, as far as its peers told it. Just started, it knows what it knew when it
    /// stopped, and is synced with that. A regtest node has no peers, and one that refuses the call can't be asked.
    pub fn is_current(&self) -> Result<bool> {
        #[derive(serde::Deserialize)]
        struct Peer {
            /// The last header it has in common with the node, -1 before it sent any.
            synced_headers: i64,
        }
        // The peers first: what one told by then, the headers below count.
        let told = self
            .0
            .call_with_retry::<Vec<Peer>, _>("getpeerinfo", &NO_ARGS)
            .map_or(true, |peers| peers.iter().any(|peer| peer.synced_headers >= 0));
        let info = self.get_blockchain_info()?;
        Ok(info.synced() && (told || info.chain == "regtest"))
    }

    /// Waits until the node is [`GetBlockchainInfo::synced`]: a new node answers 0 headers and 0 blocks before it has
    /// synced a header, which is no chain to index.
    pub fn wait_for_synced_node(&self) -> Result<()> {
        self.wait_until(|info| Ok(info.synced()))
            .map(|_| ())
    }

    /// Waits until the node has validated every header it knows and either its chain reaches
    /// `height` or it left `ours` (our block at a height), returning the lowest height it reported
    /// meanwhile. A node below `height` with no header left to validate is behind (back from a
    /// crash, it comes back below the blocks it lost; until its peers return them it knows of no
    /// header left to validate) while our block at its height is in its best chain; once it isn't,
    /// its chain left ours, shorter (heavier): a reorg to find, not a node to wait for. Free while the
    /// node is at `height` or above. Left as is: a node back from a crash on the branch it had just
    /// left (ours lost with it) is followed there, then back once it recovers ours: the index always
    /// matches the node, the blocks between reindexed twice.
    pub fn wait_for_node_at(
        &self,
        height: Height,
        ours: impl Fn(Height) -> BlockHash,
    ) -> Result<Height> {
        self.wait_until(|info| {
            if info.headers != info.blocks {
                return Ok(false);
            }
            if info.blocks >= i64::from(*height) {
                return Ok(true);
            }
            let tip = Height::from(info.blocks as u64);
            Ok(!self.is_in_best_chain(&ours(tip))?)
        })
    }

    /// Polls the node every second until `done`, returning the lowest height it reported.
    fn wait_until(
        &self,
        mut done: impl FnMut(&GetBlockchainInfo) -> Result<bool>,
    ) -> Result<Height> {
        let mut info = self.get_blockchain_info()?;
        let mut lowest = info.blocks;
        let mut said = None;
        while !done(&info)? {
            if said.is_none_or(|(at, blocks): (Instant, _)| blocks != info.blocks && at.elapsed() >= SAY_EVERY) {
                info!(target: NOW, "{}", info.progress());
                said = Some((Instant::now(), info.blocks));
            }
            sleep(Duration::from_secs(1));
            info = self.get_blockchain_info()?;
            lowest = lowest.min(info.blocks);
        }
        Ok(Height::from(lowest as u64))
    }

    /// A `getrawtransaction` (non-verbose) result: the JSON string of the tx hex.
    fn decode_raw_tx(raw: &RawValue) -> Result<Transaction> {
        let hex: &str = from_str(raw.get())?;
        Ok(encode::deserialize_hex(hex)?)
    }

    fn parse_block_hash(s: &str, label: &str) -> Result<BlockHash> {
        s.parse::<BitcoinBlockHash>()
            .map(BlockHash::from)
            .map_err(|e| Error::Parse(format!("{label}: {e}")))
    }
}

#[cfg(test)]
mod priority_tests {
    use super::*;

    fn rpc_error(code: i32) -> Error {
        Error::Rpc(serde_json::from_value(json!({"code": code, "message": "fixture"})).unwrap())
    }

    #[test]
    fn priority_metadata_distinguishes_unsupported_empty_and_failed() {
        assert!(Client::build_modified_fees(Err(rpc_error(-32601))).unwrap().is_empty());
        assert!(Client::build_modified_fees(Ok(RawValue::from_string("{}".into()).unwrap())).unwrap().is_empty());
        assert!(Client::build_modified_fees(Err(rpc_error(-28))).is_err());
        let previous = [("00".repeat(32).parse::<Txid>().unwrap(), i64::MIN)];
        assert_eq!(&*Client::modified_fees(Err(rpc_error(-1)), &previous), &previous);
        assert_eq!(&*Client::modified_fees(Err(Error::Parse("fixture".into())), &previous), &previous);
        assert!(Client::modified_fees(Err(rpc_error(-32601)), &previous).is_empty());
        assert!(Client::modified_fees(Ok(RawValue::from_string("{}".into()).unwrap()), &previous).is_empty());
        assert!(Client::build_modified_fees(Err(Error::Parse("fixture".into()))).is_err());
        let txid = "00".repeat(32);
        for (delta, modified) in [(i64::MAX, i64::MIN), (0, 4_200_000_000_000_000)] {
            let raw = RawValue::from_string(format!(r#"{{"{txid}":{{"fee_delta":{delta},"in_mempool":true,"modified_fee":{modified}}}}}"#)).unwrap();
            let fees = Client::build_modified_fees(Ok(raw)).unwrap();
            assert_eq!(fees[0].1, modified); // Authoritative amount, never base+delta.
        }
        let raw = RawValue::from_string(format!(r#"{{"{txid}":{{"fee_delta":1,"in_mempool":true}}}}"#)).unwrap();
        assert!(Client::build_modified_fees(Ok(raw)).is_err());
        let raw = RawValue::from_string(format!(r#"{{"{txid}":{{"fee_delta":1,"in_mempool":false}}}}"#)).unwrap();
        assert!(Client::build_modified_fees(Ok(raw)).unwrap().is_empty());
    }
}
