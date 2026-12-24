use aide::axum::{ApiRouter, routing::get_with};
use axum::{
    body::Bytes,
    extract::Path,
    http::{HeaderMap, Method, header},
    response::{IntoResponse, Response},
};
use bitview_query::{Error as QueryError, Query, ResolvedBlocks, Result as QueryResult};
use bitview_api::{
    BlockInfo, BlockInfoV1, BlockNotes, BlockSent, BlockStatus, BlockTimestamp, BlockTxIndex, BlockTxSummary, ChainTip,
};
use bitview_primitives::{BlockHash, Height, Hex, Timestamp, Transaction, Txid};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{
    AppState,
    answer::{Answer, Content, JSON, Settle},
    api::tags,
    extended::TransformResponseExtended,
    gates::Gate,
    params::{BlockHashParam, BlockTxidParam, Empty, HeightParam},
    request_state::RequestState,
};

const BLOCK_TXS_PAGE_SIZE: u32 = 25;

#[derive(Deserialize, JsonSchema)]
struct BlockHashStartIndex {
    hash: BlockHash,

    /// Starting transaction index within the block (0-based)
    #[schemars(example = 0)]
    #[serde(deserialize_with = "bitview_api::de_plain")]
    start_index: BlockTxIndex,
}

#[derive(Deserialize, JsonSchema)]
struct BlockHashTxIndex {
    hash: BlockHash,

    /// Transaction index within the block (0-based)
    #[schemars(example = 0)]
    #[serde(deserialize_with = "bitview_api::de_plain")]
    index: BlockTxIndex,
}

#[derive(Deserialize, JsonSchema)]
struct TimestampParam {
    #[serde(deserialize_with = "bitview_api::de_plain")]
    timestamp: Timestamp,
}

/// What a block summary holds, and where it parts from mempool.space's on purpose.
const SUMMARY: &str = "Every transaction of a block, in block order, as mempool.space summarises them.\n\n\
`vsize` is the weight / 4, unrounded, and `value` the sum of the outputs. `rate` is the effective feerate, unrounded: \
the fee over the virtual size Bitcoin Core's policy uses (larger for a transaction with many signature operations), as \
`GET /api/v1/cpfp/{txid}` measures it, or that of its chunk, the group of related transactions it was worth mining \
with. mempool.space's rates can differ: in many blocks it divides by the weight / 4 \
rounded up, which makes most of them slightly lower, and it groups transactions by a quicker approximation.\n\n\
`flags` takes mempool.space's bits. Some follow Bitview's own definition:\n\
- `nonstandard`: Bitcoin Core's default policy at the block's height, as far as one transaction shows.\n\
- `p2pk`: only when the key's first byte fits its length; mempool.space goes by the script's shape.\n\
- `cpfp_parent`, `cpfp_child`: only where a transaction paid less, or more, than its share of its group's fee, by \
weight, by at least one satoshi and the price of one vbyte at the group's rate; mempool.space marks any relative in the \
block.\n\
- `op_return`: only when nothing but data follows `OP_RETURN`.\n\
- `inscription`: Ordinals envelopes only, not other protocols'.\n\
- `fake_scripthash`: data that fills its scripts exactly counts only over two outputs or more, the last of at most \
10,000 sats.\n\
- `coinjoin`: no address may repeat, even among the inputs alone, and a bare public key counts as an address; \
mempool.space allows both. There is no `OP_RETURN` output and no inscription, and neither the inputs nor the outputs are \
five times as many as the other, or more. An amount found on both sides counts once, where mempool.space counts it on \
each.\n\
- `batch_payout`: never the coinbase.\n\
- `sighash_*`: from signatures read as a node reads them, where mempool.space goes by their sizes.\n\
- `replacement`: never set, as the chain doesn't tell.";

/// One way a block is sent by its hash: the name its tag carries and its kind once settled. The
/// hash commits to every byte of a header, of the raw block and of a txid; the JSON forms are the
/// server's.
#[derive(Clone, Copy)]
struct BlockForm {
    name: &'static str,
    settle: Settle,
}

impl BlockForm {
    const JSON: Self = Self::new("json", Answer::settled);
    const HEADER: Self = Self::new("header", Answer::committed);
    const RAW: Self = Self::new("raw", Answer::committed);
    const TXID: Self = Self::new("txid", Answer::committed);
    const TXIDS: Self = Self::new("txids", Answer::settled);
    const TXS: Self = Self::new("txs", Answer::settled);
    const SUMMARY: Self = Self::new("summary", Answer::settled);
    const SENT: Self = Self::new("sent", Answer::settled);
    const NOTES: Self = Self::new("notes", Answer::settled);

    const fn new(name: &'static str, settle: Settle) -> Self {
        Self { name, settle }
    }
}

const MISSING_BLOCK: QueryError = QueryError::Internal("Missing resolved block");

#[derive(Clone, Copy)]
enum BlockTxSelection {
    Index(BlockTxIndex),
    Page(BlockTxIndex),
}

impl BlockTxSelection {
    fn validate(self, q: &Query, snapshot: &ResolvedBlocks) -> QueryResult<()> {
        let index = match self {
            Self::Index(index) | Self::Page(index) => index,
        };
        snapshot.validate_tx_index(q, index)?;
        // Keep range errors first, as on the ordinary Esplora response.
        if matches!(self, Self::Page(_)) && u32::from(index) % BLOCK_TXS_PAGE_SIZE != 0 {
            return Err(QueryError::InvalidParam(format!(
                "start index must be a multiple of {BLOCK_TXS_PAGE_SIZE}"
            )));
        }
        Ok(())
    }
}

impl AppState {
    fn respond_block_tip(&self, headers: &HeaderMap, hash: bool) -> Response {
        // Both tip height and tip hash live in memory inside the published pin.
        let Some((height, tip_hash)) = self.query.sync(Query::tip_block) else {
            return crate::Error::from(QueryError::updating()).into_response();
        };
        let value = if hash {
            tip_hash.to_string()
        } else {
            height.to_string()
        };
        // The value is the whole representation. In particular, a same-height reorg
        // changes the hash endpoint but not the height.
        self.respond_now(
            headers,
            Answer::new(format!("block-tip-{value}"), move |_| {
                Ok(Content::text(value))
            }),
        )
    }

    /// An answer about the block at `hash`, which `tx_selection` must fit: named by the block
    /// (its height and hash under the form's name) before `build` reads any of it.
    async fn respond_block(
        &self,
        headers: &HeaderMap,
        gate: Gate<'_>,
        hash: BlockHash,
        form: BlockForm,
        tx_selection: Option<BlockTxSelection>,
        build: impl FnOnce(&Query, ResolvedBlocks) -> QueryResult<Content> + Clone + Send + 'static,
    ) -> Response {
        let want_tx_range = tx_selection.is_some() || form.name == BlockForm::TXIDS.name;
        let want_timestamp = matches!(tx_selection, Some(BlockTxSelection::Page(_)))
            && !headers.contains_key(header::IF_NONE_MATCH);
        self.respond(headers, gate, move |q| {
            let snapshot = if want_tx_range {
                q.resolve_block_tx_snapshot(&hash, want_timestamp)?
            } else {
                q.resolve_block_snapshot(&hash)?
            };
            if let Some(selection) = tx_selection {
                selection.validate(q, &snapshot)?;
            }
            let height = snapshot.last_height().ok_or(MISSING_BLOCK)?;
            let hash = snapshot.anchor().ok_or(MISSING_BLOCK)?;
            let settled = snapshot.is_settled();
            let tag = format!("block-{}-{height}-{hash}", form.name);
            let answer = Answer::new(tag, move |q| build(q, snapshot));
            Ok((form.settle)(answer, settled))
        })
        .await
    }

    async fn respond_block_raw(
        &self,
        headers: &HeaderMap,
        hash: BlockHash,
        head: bool,
    ) -> Response {
        const RAW: &str = "application/octet-stream";
        let gate = self.raw_block();
        // A `HEAD` reads the block's length alone: it keeps no body in memory.
        let gate = if head { gate.without_bodies() } else { gate };
        self.respond_block(headers, gate, hash, BlockForm::RAW, None, move |q, block| {
            Ok(if head {
                let length = block.anchor_raw_size(q)?;
                Content::new(RAW, Bytes::new()).with(header::CONTENT_LENGTH, length.into())
            } else {
                Content::new(RAW, block.anchor_raw(q)?)
            })
        })
        .await
    }

    /// A page of the block's transactions from `start`.
    async fn respond_block_txs(
        &self,
        headers: &HeaderMap,
        hash: BlockHash,
        start: BlockTxIndex,
    ) -> Response {
        self.respond_block(
            headers,
            self.chain(),
            hash,
            BlockForm::TXS,
            Some(BlockTxSelection::Page(start)),
            move |q, block| {
                Ok(Content::new(
                    JSON,
                    block.anchor_txs_json(q, start, BLOCK_TXS_PAGE_SIZE)?,
                ))
            },
        )
        .await
    }

    async fn respond_block_v1(&self, headers: &HeaderMap, hash: BlockHash) -> Response {
        self.respond(headers, self.chain(), move |q| {
            let snapshot = q.resolve_block_v1(&hash)?;
            let height = snapshot.last_height().ok_or(MISSING_BLOCK)?;
            let tag = format!("block-v1-{height}-{:x}", snapshot.identity());
            let settled = snapshot.is_settled();
            Ok(
                Answer::json(tag, move |q| snapshot.build(q)?.pop().ok_or(MISSING_BLOCK))
                    .settled(settled),
            )
        })
        .await
    }

    async fn respond_blocks_v1(
        &self,
        headers: &HeaderMap,
        start_height: Option<Height>,
    ) -> Response {
        self.respond(headers, self.chain(), move |q| {
            let snapshot = q.resolve_blocks_v1(start_height, 15)?;
            let tag = format!("blocks-v1-{:x}", snapshot.identity());
            let settled = snapshot.is_settled();
            Ok(Answer::json(tag, move |q| snapshot.build(q)).settled(settled))
        })
        .await
    }

    async fn respond_blocks(&self, headers: &HeaderMap, start_height: Option<Height>) -> Response {
        self.respond(headers, self.chain(), move |q| {
            let snapshot = q.resolve_blocks(start_height, 10)?;
            let tag = match snapshot.anchor() {
                Some(hash) => format!("blocks-{hash}"),
                None => "blocks-empty".to_owned(),
            };
            let settled = snapshot.is_settled();
            Ok(Answer::json(tag, move |q| snapshot.build(q)).settled(settled))
        })
        .await
    }
}

pub(super) fn add_routes(router: ApiRouter<AppState>) -> ApiRouter<AppState> {
    router.api_route("/api/block/{hash}", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_block(
                &headers, state.chain(), path.hash, BlockForm::JSON, None,
                |q, block| Content::json(&block.build(q)?.pop().ok_or(MISSING_BLOCK)?),
            ).await
        },
        |op| op.id("get_block").tag(tags::BLOCKS).summary("Block information")
            .description("Details of a block by hash: height, time, transaction count, size, weight, and difficulty.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block)*")
            .json_response::<BlockInfo>().not_modified().not_found(),
    )).api_route("/api/v1/block/{hash}", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_block_v1(&headers, path.hash).await
        },
        |op| op.id("get_block_v1").tag(tags::BLOCKS).summary("Block with extras")
            .description("A block's details with its fees, its reward and the mining pool that found it. It answers every field of `GET /api/block/{hash}`, plus `extras` and `stale`. `extras` holds the fees (total, median, percentiles), the reward, the pool, the coinbase, the input and output totals, the UTXO set's size, the bitcoin price in USD, the stale blocks at its height (`orphans`), and how the block matched the one this server expected from the mempool (`matchRate`, `expectedFees`; null without an audit). `stale` is always false: a block outside the best chain is not found.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-v1)*")
            .json_response::<BlockInfoV1>().not_modified().not_found(),
    )).api_route("/api/v1/block/{hash}/summary", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_block(
                &headers, state.chain(), path.hash, BlockForm::SUMMARY, None,
                |q, block| Content::json(&block.anchor_summary(q)?),
            ).await
        },
        |op| op.id("get_block_summary").tag(tags::BLOCKS).summary("Block summary")
            .description(SUMMARY)
            .json_response::<Vec<BlockTxSummary>>().not_modified().not_found(),
    )).api_route("/api/v1/block/{hash}/tx/{txid}/summary", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockTxidParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_block(
                &headers, state.chain(), path.hash, BlockForm::SUMMARY, None,
                move |q, block| Content::json(&block.anchor_tx_summary(q, &path.txid)?),
            ).await
        },
        |op| op.id("get_block_tx_summary").tag(tags::BLOCKS).summary("Block summary of one transaction")
            .description("One transaction of a block, as `GET /api/v1/block/{hash}/summary` shows it. 404 when the block doesn't hold it.")
            .json_response::<BlockTxSummary>().not_modified().not_found(),
    )).api_route("/api/block/{hash}/sent", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_block(
                &headers, state.chain(), path.hash, BlockForm::SENT, None,
                |q, block| Content::json(&block.anchor_sent(q)?),
            ).await
        },
        |op| op.id("get_block_sent").tag(tags::BLOCKS).summary("What a block's transactions sent")
            .description("Every transaction of a block but the coinbase in one answer, a list for each fact about them: how much \
                it sent, who got it (others, only itself, or nobody), its fee, its size, how many outputs it spent, whether it \
                has an `OP_RETURN` output (one that only holds data), and which of them have the same address on their first input. No address is named.\n\n\
                What is sent is an upper limit, as in `GET /api/txs/day/{date}`: all that didn't go back to an address the \
                transaction spent from, `OP_RETURN` outputs left out. Change to a new address counts too, as the chain doesn't \
                tell it from a payment.")
            .json_response::<BlockSent>().not_modified().not_found(),
    )).api_route("/api/block/{hash}/notes", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_block(
                &headers, state.chain(), path.hash, BlockForm::NOTES, None,
                |q, block| Content::json(&block.anchor_notes(q)?),
            ).await
        },
        |op| op.id("get_block_notes").tag(tags::BLOCKS).summary("A block's notes by kind")
            .description("How many of a block's transactions carry a note, what an `OP_RETURN` output holds (an output that only \
                carries data), and how many of each kind: minting a token (Runes, a way of putting tokens on Bitcoin), other \
                Runes notes, words, other text, and the rest. Counts only: what a note says isn't given, nor which transaction carries it. The coinbase is left \
                out.\n\n\
                Each kind is told by a rule on the bytes, not by a guess of what they are for: an order to an exchange, or \
                a note of another token protocol, is among the words, the text or the rest. The formats of single protocols \
                are counted by block in the `op_return_*` series.")
            .json_response::<BlockNotes>().not_modified().not_found(),
    )).api_route("/api/block/{hash}/header", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_block(
                &headers, state.chain(), path.hash, BlockForm::HEADER, None,
                |q, block| Ok(Content::text(block.anchor_header_hex(q)?)),
            ).await
        },
        |op| op.id("get_block_header").tag(tags::BLOCKS).summary("Block header")
            .description("The block's 80-byte header, in hex.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-header)*")
            .text_response::<Hex>().not_modified().not_found(),
    )).api_route("/api/block-height/{height}", get_with(
        async |headers: HeaderMap, Path(path): Path<HeightParam>, _: Empty, RequestState(state): RequestState| {
            // The hash is the whole representation.
            state.respond(&headers, state.chain(), move |q| {
                let (hash, settled) = q.resolve_block_hash(path.height)?;
                let tag = format!("block-height-{hash}");
                let content = Content::text(hash.to_string());
                Ok(Answer::ready(tag, content).settled(settled))
            }).await
        },
        |op| op.id("get_block_hash_by_height").tag(tags::BLOCKS).summary("Block hash by height")
            .description("The hash of the block at a height, as plain text.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-height)*")
            .text_response::<BlockHash>().not_modified().not_found(),
    )).api_route("/api/v1/mining/blocks/timestamp/{timestamp}", get_with(
        async |headers: HeaderMap, Path(path): Path<TimestampParam>, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.chain(), move |q| {
                let block = q.resolve_block_by_timestamp(path.timestamp)?;
                let settled = block.is_settled();
                let tag = format!("block-timestamp-{}", block.hash());
                Ok(Answer::json(tag, move |_| Ok(block.into_value())).settled(settled))
            }).await
        },
        |op| op.id("get_block_by_timestamp").tag(tags::BLOCKS).summary("Block by timestamp")
            .description("The block whose timestamp is the closest at or before the given UNIX time. Of several with that timestamp, the lowest.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-timestamp)*")
            .json_response::<BlockTimestamp>().not_modified().not_found(),
    )).api_route("/api/block/{hash}/raw", get_with(
        async |method: Method, headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_block_raw(&headers, path.hash, method == Method::HEAD).await
        },
        |op| op.id("get_block_raw").tag(tags::BLOCKS).summary("Raw block")
            .description("The whole block, in its raw binary form.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-raw)*")
            .binary_response().not_modified().not_found(),
    )).api_route("/api/block/{hash}/status", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            state.respond(&headers, state.chain(), move |q| {
                let (status, settled) = q.block_status(&path.hash)?;
                Ok(Answer::built(Content::json(&status)?).settled(settled))
            }).await
        },
        |op| op.id("get_block_status").tag(tags::BLOCKS).summary("Block status")
            .description("Whether the block is in the best chain and, if so, its height and the hash of the next block. A block outside the best chain (orphaned or unknown) reports `in_best_chain: false`.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-status)*")
            .json_response::<BlockStatus>().not_modified(),
    )).api_route("/api/blocks/tip/height", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_block_tip(&headers, false)
        },
        |op| op.id("get_block_tip_height").tag(tags::BLOCKS).summary("Block tip height")
            .description("Height of the latest block.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-tip-height)*")
            .text_response::<Height>().not_modified(),
    )).api_route("/api/blocks/tip/hash", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_block_tip(&headers, true)
        },
        |op| op.id("get_block_tip_hash").tag(tags::BLOCKS).summary("Block tip hash")
            .description("Hash of the latest block.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-tip-hash)*")
            .text_response::<BlockHash>().not_modified(),
    )).api_route("/api/block/{hash}/txid/{index}", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashTxIndex>, _: Empty, RequestState(state): RequestState| {
            state.respond_block(
                &headers,
                state.chain(),
                path.hash,
                BlockForm::TXID,
                Some(BlockTxSelection::Index(path.index)),
                move |q, block| {
                    Ok(Content::text(block.anchor_txid(q, path.index)?.to_string()))
                },
            ).await
        },
        |op| op.id("get_block_txid").tag(tags::BLOCKS).summary("Transaction ID at index")
            .description("The ID of the transaction at a position in the block (0 is the first), as plain text.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transaction-id)*")
            .text_response::<Txid>().not_modified().not_found(),
    )).api_route("/api/block/{hash}/txids", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_block(
                &headers, state.chain(), path.hash, BlockForm::TXIDS, None,
                |q, block| Content::json(&block.anchor_txids(q)?),
            ).await
        },
        |op| op.id("get_block_txids").tag(tags::BLOCKS).summary("Block transaction IDs")
            .description("The IDs of the block's transactions, in block order.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transaction-ids)*")
            .json_response::<Vec<Txid>>().not_modified().not_found(),
    )).api_route("/api/block/{hash}/txs", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_block_txs(&headers, path.hash, BlockTxIndex::default()).await
        },
        |op| op.id("get_block_txs").tag(tags::BLOCKS).summary("Block transactions")
            .description(&format!("The block's first transactions, up to {}. The next ones are at `GET /api/block/{{hash}}/txs/{{start_index}}`.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transactions)*", BLOCK_TXS_PAGE_SIZE))
            .json_response::<Vec<Transaction>>().not_modified().not_found(),
    )).api_route("/api/block/{hash}/txs/{start_index}", get_with(
        async |headers: HeaderMap, Path(path): Path<BlockHashStartIndex>, _: Empty, RequestState(state): RequestState| {
            state.respond_block_txs(&headers, path.hash, path.start_index).await
        },
        |op| op.id("get_block_txs_from_index").tag(tags::BLOCKS).summary("Block transactions (paginated)")
            .description(&format!("Up to {} of the block's transactions, from position `start_index` on, a multiple of {}.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transactions)*", BLOCK_TXS_PAGE_SIZE, BLOCK_TXS_PAGE_SIZE))
            .json_response::<Vec<Transaction>>().not_modified().not_found(),
    )).api_route("/api/blocks", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_blocks(&headers, None).await
        },
        |op| op.id("get_blocks").tag(tags::BLOCKS).summary("Recent blocks")
            .description("The last 10 blocks.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks)*")
            .json_response::<Vec<BlockInfo>>().not_modified(),
    )).api_route("/api/blocks/{height}", get_with(
        async |headers: HeaderMap, Path(path): Path<HeightParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_blocks(&headers, Some(path.height)).await
        },
        |op| op.id("get_blocks_from_height").tag(tags::BLOCKS).summary("Blocks from height")
            .description("Up to 10 blocks, from the given height down. For example, height=100 returns blocks 100, 99, 98, ..., 91. Height=0 returns only block 0. A height past the tip is not found.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks)*")
            .json_response::<Vec<BlockInfo>>().not_modified().not_found(),
    )).api_route("/api/v1/blocks", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_blocks_v1(&headers, None).await
        },
        |op| op.id("get_blocks_v1").tag(tags::BLOCKS).summary("Recent blocks with extras")
            .description("The last 15 blocks, each with its fees, its reward and the mining pool that found it. Each row is as `GET /api/v1/block/{hash}` answers it.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks-v1)*")
            .json_response::<Vec<BlockInfoV1>>().not_modified(),
    )).api_route("/api/v1/blocks/{height}", get_with(
        async |headers: HeaderMap, Path(path): Path<HeightParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_blocks_v1(&headers, Some(path.height)).await
        },
        |op| op.id("get_blocks_v1_from_height").tag(tags::BLOCKS).summary("Blocks from height with extras")
            .description("Up to 15 blocks, from the given height down, each with its fees, its reward and the mining pool that found it. Each row is as `GET /api/v1/block/{hash}` answers it. They are the published blocks among the 15 heights ending at the given one, so fewer (or none) past the tip.\n\n*[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks-v1)*")
            .json_response::<Vec<BlockInfoV1>>().not_modified(),
    )).api_route("/api/v1/chain-tips", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, Query::chain_tips_json)
        },
        |op| op.id("get_chain_tips").tag(tags::BLOCKS).summary("Chain tips")
            .description("The last block of every chain the server's node knows: the best chain and each fork off it. They are listed as the node lists them (bitcoind's `getchaintips`, read at each new block). Only what this node saw: a resynced one knows few forks. 503 until the node's first answer is read.")
            .json_response::<Vec<ChainTip>>().not_modified(),
    )).api_route("/api/v1/stale-tips", get_with(
        async |headers: HeaderMap, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.stale_tips_json(None))
        },
        |op| op.id("get_stale_tips").tag(tags::BLOCKS).summary("Stale tips")
            .description("The latest stale blocks, mined but left out of the best chain, highest first: the last block of each of the 25 highest forks. They are the forks the server's node holds as valid (`valid-fork` or `valid-headers` in `getchaintips`); every fork at the last height listed comes along, so a page ends between heights. Each fork's other blocks are listed in `extras.orphans` of the block rows at their heights. mempool.space's `stale`, `canonical`, `resolvedBy` and `txOverlap` are left out: the stale block's own details aren't indexed, and the canonical blocks at the tip's height and the next are rows of `/api/v1/blocks/{height}`. 503 until the node's first answer is read.")
            .json_response::<Vec<ChainTip>>().not_modified(),
    )).api_route("/api/v1/stale-tips/{height}", get_with(
        async |headers: HeaderMap, Path(path): Path<HeightParam>, _: Empty, RequestState(state): RequestState| {
            state.respond_built_now(&headers, |q| q.stale_tips_json(Some(path.height)))
        },
        |op| op.id("get_stale_tips_below").tag(tags::BLOCKS).summary("Stale tips below a height")
            .description("Stale blocks below a height, highest first: the next page of `GET /api/v1/stale-tips`. It lists the last blocks of 25 forks and of every other at the last height listed; empty past the last.")
            .json_response::<Vec<ChainTip>>().not_modified(),
    ))
}
