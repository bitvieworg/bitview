//! The tools `tools/list` names: `search` and `fetch`, in the shape ChatGPT cites from (it links a source only from
//! the `url` these two return), and one tool per kind of question, each answered in one envelope that carries its
//! `cite`. All are read from this server's own API by operation id, through the routes the manifest names, but the
//! sentence saying one value, which no route answers; a call's reads share one deadline and one byte budget, and those
//! that don't wait on each other run at once.

use std::{
    iter, mem,
    ops::Deref,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

use axum::http::StatusCode;
use bitview_primitives::{Date, Height, Index};
use bitview_query::{ADDRESS_HISTORY_ROWS, Figure, Formula, grouped, row_key, row_key_name};
use bitview_api::{Match, RangeIndex, SearchLatest, UnfinishedRow};
use bitview_primitives::{Timestamp, chain};
use futures_util::future::try_join_all;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{
    Map, Value, from_str, json,
    value::{RawValue, to_raw_value},
};
use tokio::time::timeout;

use super::{
    AppState, Got, MAX_ANSWER_BYTES, MAX_CITED_VALUE_BYTES,
    catalog::ManifestOperation,
    cite::{self, chart_url, scalar},
    invalid_json,
    size::{MAX_CHARACTERS, Page},
    tools::{self, encode_component},
};
use crate::REQUEST_TIMEOUT;

pub struct Tool {
    pub name: &'static str,
    pub title: &'static str,
    description: &'static str,
    /// In groups, so tools share one.
    arguments: &'static [&'static [Argument]],
    /// A call that works, closing every error the caller can fix.
    example: &'static str,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Search,
    Fetch,
    Series,
    Block,
    Transaction,
    Address,
    Mempool,
    Mining,
    Distribution,
    Coins,
    Compute,
    Api,
}

#[derive(Clone, Copy)]
struct Argument {
    name: &'static str,
    shape: Shape,
    required: bool,
    /// Empty for none.
    description: &'static str,
    /// What an absent text argument reads as.
    default: Option<&'static str>,
    /// The API parameters the tool passes it on as, to those of its reads that take them.
    parameters: &'static [&'static str],
}

const fn optional(name: &'static str, shape: Shape, description: &'static str) -> Argument {
    Argument { name, shape, required: false, description, default: None, parameters: &[] }
}

impl Argument {
    const fn required(self) -> Self {
        Self { required: true, ..self }
    }

    const fn with_default(self, value: &'static str) -> Self {
        Self { default: Some(value), ..self }
    }

    const fn passed_as(self, parameters: &'static [&'static str]) -> Self {
        Self { parameters, ..self }
    }
}

#[derive(Clone, Copy)]
enum Shape {
    Text,
    /// 64 lowercase hex digits.
    Txid,
    Integer,
    /// An integer from `.0`, up to `.1` if any.
    Count(i64, Option<i64>),
    /// A block height, or a date or time.
    Point,
    /// A series id, several comma-separated, or a list.
    Ids,
    /// Names of parts to read, from these tables.
    Include(&'static [&'static [Part]]),
    Choice(&'static [&'static str]),
    /// A string, under the schema the generated tool `.0` gives its argument `.1`.
    Like(&'static str, &'static str),
    /// An operation id from the manifest.
    Operation,
    /// A JSON object.
    Object,
}

/// One read a tool can make: its name in `include`, and the operation it calls.
struct Part {
    name: &'static str,
    operation: &'static str,
    read: Read,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Read {
    Always,
    /// When `include` names none.
    ByDefault,
    Asked,
}

macro_rules! point {
    () => {
        "An integer is a block height, from 0 (on a period or an epoch, the row holding that block; on an entity index \
         such as `tx_index`, that row number); or a date `YYYY-MM-DD` or UTC timestamp `YYYY-MM-DDTHH:MM:SSZ`."
    };
}

/// What an integer or a date in `at`, `start` and `end` reads as.
pub(super) const POINT: &str = point!();

macro_rules! index {
    () => {
        "The rows: `height` (one per block), a period (`day1`, `week1`, `month1`, `year1`, ...), an epoch, or an entity \
         index. Must be one the series lists."
    };
}

/// The rows: `at` one, `start`/`end` a range, or the `last` N, up to `last_max` if any.
const fn range(last_max: Option<i64>) -> [Argument; 4] {
    [
        optional("at", Shape::Point, concat!("The one row at this point. ", point!())),
        optional("start", Shape::Point, concat!("Inclusive start of a range. ", point!())),
        optional(
            "end",
            Shape::Point,
            "Exclusive end of a range, as `start`: one block is start 900000, end 900001 (on a period, the row \
             holding it); one day start 2025-01-01, end 2025-01-02.",
        ),
        optional("last", Shape::Count(1, last_max), "The newest N rows."),
    ]
}

/// The next rows of an answer too long for one.
const SKIP: [Argument; 1] =
    [optional("skip", Shape::Count(0, None), "Only as an answer's `more` gives it: the rows already read.")];

/// `get_series` answers every row it reads.
const SERIES_RANGE: [Argument; 4] = range(Some(MAX_ROWS as i64));
/// A reduction reads more rows than an answer holds.
const COMPUTE_RANGE: [Argument; 4] = range(None);

const BLOCK: [Part; 5] = [
    Part { name: "block", operation: "get_block_v1", read: Read::Always },
    Part { name: "txs", operation: "get_block_txs_from_index", read: Read::Asked },
    Part { name: "header", operation: "get_block_header", read: Read::Asked },
    Part { name: "status", operation: "get_block_status", read: Read::Asked },
    Part { name: "audit", operation: "get_block_audit", read: Read::Asked },
];

const TX: [Part; 9] = [
    Part { name: "tx", operation: "get_tx", read: Read::Always },
    Part { name: "status", operation: "get_tx_status", read: Read::Asked },
    Part { name: "outspends", operation: "get_tx_outspends", read: Read::Asked },
    Part { name: "rbf", operation: "get_tx_rbf", read: Read::Asked },
    Part { name: "cpfp", operation: "get_cpfp", read: Read::Asked },
    Part { name: "hex", operation: "get_tx_hex", read: Read::Asked },
    Part { name: "proof", operation: "get_tx_merkle_proof", read: Read::Asked },
    Part { name: "first_seen", operation: "get_transaction_times", read: Read::Asked },
    Part { name: "progress", operation: "get_transaction_progress", read: Read::Asked },
];

const ADDRESS: [Part; 6] = [
    Part { name: "address", operation: "get_address", read: Read::Always },
    Part { name: "history", operation: "get_address_history", read: Read::Asked },
    Part { name: "txs", operation: "get_address_txs", read: Read::Asked },
    Part { name: "utxos", operation: "get_address_utxos", read: Read::Asked },
    Part { name: "mempool", operation: "get_address_mempool_txs", read: Read::Asked },
    Part { name: "exposed", operation: "get_address_exposed", read: Read::Asked },
];

const MEMPOOL: [Part; 7] = [
    Part { name: "fees", operation: "get_precise_fees", read: Read::ByDefault },
    Part { name: "blocks", operation: "get_mempool_blocks", read: Read::Asked },
    Part { name: "backlog", operation: "get_mempool", read: Read::ByDefault },
    Part { name: "recent", operation: "get_mempool_recent", read: Read::Asked },
    Part { name: "replacements", operation: "get_replacements", read: Read::Asked },
    Part { name: "fees_now", operation: "get_fees_now", read: Read::Asked },
    Part { name: "usual_fees", operation: "get_usual_fees", read: Read::Asked },
];

const MINING: [Part; 11] = [
    Part { name: "ranking", operation: "get_pool_ranking", read: Read::ByDefault },
    Part { name: "hashrate", operation: "get_hashrate_by_period", read: Read::Asked },
    Part { name: "pools_hashrate", operation: "get_pools_hashrate_by_period", read: Read::Asked },
    Part { name: "difficulty", operation: "get_difficulty_adjustment", read: Read::Asked },
    Part { name: "adjustments", operation: "get_difficulty_adjustments_by_period", read: Read::Asked },
    Part { name: "rewards", operation: "get_block_rewards", read: Read::Asked },
    Part { name: "fees", operation: "get_block_fees", read: Read::Asked },
    Part { name: "fee_rates", operation: "get_block_fee_rates_precise", read: Read::Asked },
    Part { name: "sizes", operation: "get_block_sizes_weights", read: Read::Asked },
    Part { name: "audit", operation: "get_audit_predictions", read: Read::Asked },
    Part { name: "forks", operation: "get_stale_tips", read: Read::Asked },
];

/// `get_mining`'s parts with `pool`.
const POOL: [Part; 3] = [
    Part { name: "pool", operation: "get_pool", read: Read::ByDefault },
    Part { name: "hashrate", operation: "get_pool_hashrate", read: Read::Asked },
    Part { name: "blocks", operation: "get_pool_blocks", read: Read::Asked },
];

/// As `tools/list` sends them.
pub static TOOLS: [Tool; 12] = [
    Tool {
        name: "search",
        title: "Search Bitview",
        description: "Bitcoin: Find on-chain metrics by plain words (MVRV, realized price, supply held by long-term \
                      holders, hashrate, fees), or a block, transaction, address or mining pool by its height, hash, \
                      txid, address or name. Each result has an id, a title (a series' id and meaning) and \
                      a bitview.space `url` to cite; a series also has its latest `value` with its `unit`, as of the \
                      block at `height`, and says in `match` whether its name or one sentence about it says every \
                      word asked (`full`) or it is only the `closest` there is. Pass a series id to `get_series`, or any id to `fetch`.",
        arguments: &[&[
            optional(
                "query",
                Shape::Text,
                "Plain words (`realized price`), a block height or hash, a txid, an address or a pool name",
            )
            .required(),
            optional(
                "limit",
                Shape::Count(1, Some(MAX_SERIES_RESULTS as i64)),
                "How many series a word search returns: more to list a whole family (every age band, every pool).",
            ),
        ]],
        example: r#"{"query": "realized price"}"#,
        kind: Kind::Search,
    },
    Tool {
        name: "fetch",
        title: "Fetch a search result",
        description: "Bitcoin: Read one result `search` returned, by its id: a series' meaning, unit, indexes and \
                      latest value with the block it is as of, or a block, transaction, address or pool. Each result \
                      has a bitview.space `url` to cite. For a series at other rows, use `get_series`. The latest \
                      `price` follows payments on the chain and can trail the exchanges after a sudden jump.",
        arguments: &[&[optional(
            "id",
            Shape::Text,
            "An id from `search`: `series:<id>`, `block:<height or hash>`, `tx:<txid>`, `address:<address>` or \
             `pool:<slug>`",
        )
        .required()]],
        example: r#"{"id": "series:mvrv"}"#,
        kind: Kind::Fetch,
    },
    Tool {
        name: "get_series",
        title: "Get series values",
        description: "Bitcoin: Values of one or more on-chain metrics by their ids from `search`, on one index: the \
                      row `at` a block or date, a `start`/`end` range, the `last` N rows, or the latest row when none \
                      is given. Returns columns and rows, one row per block, period or epoch, keyed by its date or \
                      height, with what each series measures, the last row when it isn't over yet (`unfinished`), the block \
                      the values are as of and a chart link. The latest \
                      `price` follows payments on the chain and can trail the exchanges after a sudden jump.",
        arguments: &[
            &[
                optional(
                    "series",
                    Shape::Ids,
                    "A series id from `search` (`mvrv`), or several as a list or comma-separated.",
                )
                .required(),
                optional("index", Shape::Like("get_series_bulk", "index"), index!()).required(),
            ],
            &SERIES_RANGE,
            &SKIP,
        ],
        example: r#"{"series": "mvrv", "index": "day1", "start": "2024-01-01", "end": "2024-02-01"}"#,
        kind: Kind::Series,
    },
    Tool {
        name: "get_block",
        title: "Get a block",
        description: "Bitcoin: One block by height, hash, `tip`, or a date or time (the last block at or before it; a \
                      date is its midnight UTC, so 1 May's last block is at `2024-05-02`): its summary with size, \
                      weight, transaction count, fees, fee rates, reward and miner. `include` \
                      adds its transactions (25 from `txs_start`), header, status in the best chain, or audit against \
                      the expected template (the transactions it left out, added or saw conflict; null for a block \
                      not audited).",
        arguments: &[&[
            optional(
                "block",
                Shape::Point,
                "A height (`840000`), a block hash, `tip`, or a date `YYYY-MM-DD` (as the day begins, UTC) or UTC time.",
            )
            .required(),
            optional("include", Shape::Include(&[&BLOCK]), ""),
            optional(
                "txs_start",
                Shape::Count(0, None),
                "With `txs`: the first transaction's index in the block, a multiple of 25.",
            )
            .passed_as(&["start_index"]),
        ], &SKIP],
        example: r#"{"block": 840000, "include": ["txs"]}"#,
        kind: Kind::Block,
    },
    Tool {
        name: "get_transaction",
        title: "Get a transaction",
        description: "Bitcoin: One transaction by txid, with its inputs, outputs, fee and confirmation; `include` \
                      adds which outputs are spent and by what, RBF replacements, CPFP links, raw hex, a merkle \
                      proof, when this node first saw it unconfirmed (`first_seen`, a UNIX time; 0 unless it is \
                      in the mempool or left it recently), or where a waiting one stands (`progress`: its place in \
                      line, the minutes it may take, what a new version would have to pay). Or, by `kind` (`p2pk`, `inscription`, `coinjoin`, ...), the confirmed transactions of \
                      that kind, 25 at most, numbered from the oldest.",
        arguments: &[&[
            optional("txid", Shape::Txid, ""),
            optional("include", Shape::Include(&[&TX]), "With `txid`: what to add."),
            optional("kind", Shape::Text, "Instead of `txid`: a kind of transaction."),
            optional("start", Shape::Integer, "With `kind`: first, from 0 (negative counts from the newest).")
                .passed_as(&["start"]),
            optional("end", Shape::Integer, "With `kind`: exclusive end.").passed_as(&["end"]),
        ], &SKIP],
        example: r#"{"txid": "f4184fc596403b9d638783cf57adfe4c75c605f6356fbc91338530e9831e9e16"}"#,
        kind: Kind::Transaction,
    },
    Tool {
        name: "get_address",
        title: "Get an address",
        description: "Bitcoin: One address (or a P2PK output's hex public key): its funded and spent totals and \
                      counts, confirmed and in the mempool. `include` adds its `history` (a row per payment, newest \
                      first: when, the change, the balance after it, dollars by Bitview's own estimate), which says what \
                      each payment did and is small (when it was first paid: `order` `oldest`, `limit` 1); `txs`, its \
                      whole transactions newest first (50, then from \
                      `after_txid`), long, for their other inputs and outputs only; its unspent outputs (`utxos`); \
                      its `mempool` transactions; or whether and why its public key is `exposed` (when it isn't, \
                      `unchecked` names where it could still be on show).",
        arguments: &[&[
            optional("address", Shape::Text, "").required(),
            optional("include", Shape::Include(&[&ADDRESS]), ""),
            optional(
                "order",
                Shape::Choice(&["newest", "oldest"]),
                "With `history`: `newest` first (default), or `oldest`, from its first payment ever on. `txs` are always \
                 newest first: with `oldest`, page the two in calls of their own.",
            )
            .passed_as(&["order"]),
            optional("after_txid", Shape::Txid, "With `history` or `txs`: continue after this transaction.")
                .passed_as(&["after_txid"]),
            optional("start", Shape::Point, "With `history`: from this block on, a height or a date `YYYY-MM-DD`.")
                .passed_as(&["start"]),
            optional("end", Shape::Point, "With `history`: up to this block or date, not included.").passed_as(&["end"]),
            optional(
                "limit",
                Shape::Count(1, Some(ADDRESS_HISTORY_ROWS as i64)),
                "How many: rows of `history` (100 unless given, beside payments not in a block yet), or transactions of \
                 `txs` or `mempool` (50 unless given, and at most).",
            )
            .passed_as(&["limit", "max_txs"]),
        ], &SKIP],
        example: r#"{"address": "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh"}"#,
        kind: Kind::Address,
    },
    Tool {
        name: "get_mempool",
        title: "Get the mempool",
        description: "Bitcoin: The mempool now: recommended fee rates by confirmation target (sat/vB) and the backlog \
                      (count, virtual size, total fee, fee histogram) by default; `include` picks among those, the \
                      projected next blocks, the latest transactions, recent RBF replacements, what to pay to be in a \
                      block within the hour or a day and how soon each fee rate would get into one (`fees_now`), or \
                      the hours and days when fees are usually lower (`usual_fees`).",
        arguments: &[&[optional("include", Shape::Include(&[&MEMPOOL]), "")], &SKIP],
        example: r#"{"include": ["fees"]}"#,
        kind: Kind::Mempool,
    },
    Tool {
        name: "get_mining",
        title: "Get mining data",
        description: "Bitcoin: Mining over a lookback `period`: the pool ranking by blocks found by default; \
                      `include` picks among it, network hashrate and difficulty, each pool's hashrate, the next \
                      difficulty adjustment (`estimatedRetargetDate`, `remainingTime`, `timeAvg` and `adjustedTimeAvg` \
                      in milliseconds, `previousTime` in seconds), past adjustments, block rewards, fees, fee rates, sizes \
                      and weights, block audits or the stale blocks this node saw (`forks`). With `pool` (a slug from `search`), \
                      that pool: its stats by default, its hashrate or its recent blocks.",
        arguments: &[&[
            optional("pool", Shape::Text, "A pool slug (`foundryusa`)."),
            optional(
                "period",
                Shape::Like("get_pool_ranking", "time_period"),
                "Without `pool`: how far back the ranking and the network's figures look.",
            )
            .with_default("1w")
            .passed_as(&["time_period"]),
            optional("include", Shape::Include(&[&MINING, &POOL]), ""),
        ], &SKIP],
        example: r#"{"include": ["ranking", "hashrate"], "period": "1m"}"#,
        kind: Kind::Mining,
    },
    Tool {
        name: "get_distribution",
        title: "Get a coin distribution",
        description: "Bitcoin: How coins are spread, at the latest block or `at` one: `urpd` (supply by the price it \
                      last moved at, for an age `cohort`, in price buckets), `utxo_diff` (what a block or day changed \
                      in the UTXO set, by creation height), `balances` (how many addresses hold 1 BTC or more, or any \
                      power of ten, and their share of the supply; an address isn't a person), `address_breakdown` \
                      (funded addresses, their BTC and unspent outputs by type, exposure and year last signed; each \
                      group's table by balance is `read_api`'s `get_address_breakdown`) or `exposed` (BTC at addresses \
                      whose public key the chain shows, by balance).",
        arguments: &[&[
            optional("kind", Shape::Choice(&["urpd", "utxo_diff", "balances", "address_breakdown", "exposed"]), "")
                .required(),
            optional(
                "at",
                Shape::Point,
                "With `urpd`, `utxo_diff` or `balances`: a block height or a date `YYYY-MM-DD` (the day's last block).",
            )
            .passed_as(&["point"]),
            optional("cohort", Shape::Like("get_urpd", "cohort"), "With `urpd`: the age cohort.")
                .with_default("all")
                .passed_as(&["cohort"]),
            optional(
                "agg",
                Shape::Like("get_urpd", "agg"),
                "With `urpd`: price buckets, `log100` 100 per decade; `raw` is every price, about 40 answers long.",
            )
            .with_default("log100")
            .passed_as(&["agg"]),
            optional("weight", Shape::Like("get_urpd", "weight"), "With `urpd`: how each coin's supply is weighted.")
                .passed_as(&["weight"]),
        ], &SKIP],
        example: r#"{"kind": "urpd", "cohort": "lth", "agg": "log100"}"#,
        kind: Kind::Distribution,
    },
    Tool {
        name: "coins",
        title: "Add up the coins that match a rule",
        description: "Bitcoin: Add up all bitcoin unspent `at` a block or at the end of a UTC day that match a rule you \
                      write, over when each coin last moved and the market price then. The rule's fields: `age` (days \
                      since the coin last moved; Bitview's own series count ten years as 3,650, six months as \
                      180), `paid` (dollar price when it last moved), `price` (dollar price `at` the moment asked \
                      about) and `block` (the height it last moved at). Join comparisons with `and`, \
                      `or` and parentheses; + - * / work on fields. In profit is `paid < price`, in loss `paid > \
                      price`, every coin `age >= 0`. `paid` is 0 for coins that last moved before the first price, \
                      16 August 2010. Returns the matching bitcoin, its share of all bitcoin, the \
                      average price paid, and its cost, worth and profit in dollars. Any age or price bound works, so \
                      use it whenever a question's group isn't a ready-made series. For a share of a group, ask twice \
                      and divide. For how much of a group has moved since a date, ask for the same `block` bound at \
                      both dates: what is missing at the later one has moved. That is neither the most nor the least \
                      that was sold: owners move coins between their own wallets, and a sale inside an exchange moves \
                      none. \
                      Bitcoin that hasn't moved isn't proven lost; the coins thought to be Satoshi's are the series \
                      `patoshi_supply`.",
        arguments: &[&[
            optional("where", Shape::Text, "The rule, e.g. `age >= 210 and paid > 2 * price`.")
                .required()
                .passed_as(&["where"]),
            optional(
                "at",
                Shape::Point,
                "A block height, or a date `YYYY-MM-DD` (the day's last block). The latest block when absent.",
            )
            .passed_as(&["at"]),
        ]],
        example: r#"{"where": "age >= 210 and paid > 2 * price", "at": "2022-06-18"}"#,
        kind: Kind::Coins,
    },
    Tool {
        name: "compute",
        title: "Compute a formula over series",
        description: "Bitcoin: Evaluate a formula over series ids from `search`, on the server, on one index and \
                      range (as `get_series` selects rows; with no range, a row-by-row formula answers the latest row \
                      and a reduction reads the whole series). Row by row: numbers, + - * / ^, comparisons < > <= >= == \
                      != (true or false; arithmetic reads true as 1) joined by `and` and `or`, abs, log, log10, sqrt, exp, \
                      min(a, b), max(a, b), mod(a, b) (what is left of a divided by b, never negative), sma(x, n), lag(x, n), change(x, n) (n rows back; earlier rows are read for them), cumsum(x) \
                      (from the range's start), cummax(x) and cummin(x) (the highest or lowest since the series \
                      began). Or reduce the range to one value: sum, mean, median, max, min, first, last, count (rows \
                      present and not false, so `count(x > 3)` counts the rows where it holds), argmax or argmin (the \
                      highest or lowest value, its `row`, a block's height on `height`, and on a calendar index its \
                      `date` or `time`, which is what `at` takes there, never the `row`; over every block ever, ask \
                      `read_api`'s `get_series_ranking`, one call where a formula needs several). The last row where a \
                      condition held: `argmax(cumsum(x > 3))`; its value is how many rows did, 0 for none. Reductions read the whole \
                      range: a year of `height` is fine; past a bound the error names it and, where the latest rows fit, \
                      the `start` and `end` to send. Examples: \
                      `market_cap / realized_cap` at a date; `argmax(fees)` over a year of `height`; \
                      `count(price_close < realized_price)` over 2024 on `day1`; `argmax(sma(tx_count, 7))`; \
                      `sum(tx_count * (price_close > lag(cummax(price_close), 1))) / count(price_close > \
                      lag(cummax(price_close), 1))` (the mean on days at a new high); \
                      `mean(tx_count / (mod(timestamp - 172800, 604800) < 172800))` on `day1` (Saturdays and Sundays \
                      alone: a division by false is null); `(5896.5 - 7037.9) / 7037.9 * \
                      100` (numbers only, no index). Nulls stay null and are skipped by reductions.",
        arguments: &[
            &[
                optional(
                    "formula",
                    Shape::Text,
                    "The formula, over series ids, e.g. `count(price_close < realized_price)`.",
                )
                .required(),
                optional(
                    "index",
                    Shape::Like("get_series_bulk", "index"),
                    concat!(index!(), " Needed when the formula names a series."),
                ),
            ],
            &COMPUTE_RANGE,
            &SKIP,
        ],
        example: r#"{"formula": "count(price_close < realized_price)", "index": "day1", "start": "2024-01-01", "end": "2025-01-01"}"#,
        kind: Kind::Compute,
    },
    Tool {
        name: "read_api",
        title: "Read any Bitview API operation",
        description: "Bitcoin: Any read of Bitview's API, by its operation id and the operation's own arguments, for \
                      what the other tools don't cover: a series' highest or lowest rows ever, a record fee or size \
                      with its transaction, and the rank of any row (`get_series_ranking`); when a series was last \
                      this high or this low (`get_series_last_time`); from which types of address to which the coins \
                      of a block or a day went (`get_utxo_set_flows`); all bitcoin by the year, month or day it last \
                      moved (`get_utxo_set_latest` with an `index`); the old coins that moved lately \
                      (`get_old_coins_latest`); a day's largest transactions (`get_day_txs`); chain tips, soft-fork deployments, stale blocks below a \
                      height, a series' version or length, the series count or a plain-text list of ids, BIP37 \
                      merkleblock proofs, address hash-prefix matches, sync status, a transaction's audit, a block's \
                      txids, transactions as hex, the on-chain price oracle (which can trail the \
                      exchanges after a sudden jump), silent-payment (BlindBit) data, and more. Use the other tools \
                      first: they answer most questions in fewer calls. A call missing an argument names the \
                      operation's arguments and closes with a call that works.",
        arguments: &[&[
            optional("operation", Shape::Operation, "The operation id.").required(),
            optional("arguments", Shape::Object, "The operation's arguments by name; none for an operation that takes none."),
        ], &SKIP],
        example: r#"{"operation": "get_chain_tips"}"#,
        kind: Kind::Api,
    },
];

/// What the numbers of a block, a transaction, an address, the mempool or a pool are in: their fields' names, the API's
/// own, rarely say it.
const UNITS: &str = "Amounts are in satoshis (100,000,000 to 1 BTC), times in UNIX seconds and fee rates in sat/vB, \
                     unless said otherwise.";

/// The most rows `get_series` and a row-by-row `compute` answer with.
const MAX_ROWS: usize = 2000;
/// The kinds of id `search` returns, and the argument naming what each names: it takes the id too, its kind cut.
const SEARCH_IDS: [(&str, &str); 5] =
    [("series", "series"), ("block", "block"), ("tx", "txid"), ("address", "address"), ("pool", "pool")];
/// The series a word search returns, unless `limit` says otherwise.
const SERIES_RESULTS: usize = 8;
/// The most series a word search returns: `search_series_latest`'s own top, as each result is a read.
const MAX_SERIES_RESULTS: usize = 50;
/// The most of a caller's value an error repeats.
const MAX_ECHO_CHARS: usize = 160;

pub fn find(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.name == name)
}

/// The one tool of `kind`.
pub(super) fn of(kind: Kind) -> &'static Tool {
    TOOLS.iter().find(|tool| tool.kind == kind).expect("every kind has its tool")
}

/// The operations the tools' parts read.
pub fn part_operations() -> impl Iterator<Item = &'static str> {
    TOOLS
        .iter()
        .flat_map(Tool::arguments)
        .flat_map(|argument| match argument.shape {
            Shape::Include(tables) => tables,
            _ => &[],
        })
        .flat_map(|table| table.iter())
        .map(|part| part.operation)
}

impl Tool {
    fn arguments(&'static self) -> impl Iterator<Item = &'static Argument> {
        self.arguments.iter().copied().flatten()
    }

    fn argument(&'static self, name: &str) -> Option<&'static Argument> {
        self.arguments().find(|argument| argument.name == name)
    }

    /// Whether the tool takes a call with these arguments.
    pub(super) fn takes_call(&'static self, arguments: &Map<String, Value>) -> bool {
        self.check(arguments).is_ok()
    }

    /// The tool as `tools/list` lists it; `like` gives a generated tool's argument schema.
    pub fn json(&'static self, like: impl Fn(&str, &str) -> Value, operations: &[&str]) -> Value {
        debug_assert!(
            from_str::<Map<String, Value>>(self.example).is_ok_and(|example| self.check(&example).is_ok()),
            "{}'s example is a call it takes",
            self.name
        );
        let mut properties = Map::new();
        for argument in self.arguments() {
            let mut schema = argument.shape.schema(&like, operations);
            if !argument.description.is_empty() {
                schema["description"] = argument.description.into();
            }
            if let Some(default) = argument.default {
                let described = format!("{} Default: `{default}`.", schema["description"].as_str().unwrap_or(""));
                schema["description"] = described.trim_start().into();
                schema["default"] = default.into();
            }
            properties.insert(argument.name.to_owned(), schema);
        }
        let required = self
            .arguments()
            .filter(|argument| argument.required)
            .map(|argument| argument.name)
            .collect::<Vec<_>>();
        json!({
            "name": self.name,
            "title": self.title,
            "description": self.description(),
            "inputSchema": {
                "type": "object",
                "properties": properties,
                "additionalProperties": false,
                "required": required,
            },
            // With it the spec gives the destructive and idempotent hints no meaning, and the open-world one is true.
            "annotations": { "readOnlyHint": true },
        })
    }

    /// The description, closed by the bounds the server holds the tool's answers to.
    fn description(&self) -> String {
        match self.kind {
            Kind::Search => format!(
                "{} A word search returns {SERIES_RESULTS} series, or `limit`, up to {MAX_SERIES_RESULTS}.",
                self.description
            ),
            Kind::Series => format!("{} At most {MAX_ROWS} rows a call.", self.description),
            Kind::Compute => format!(
                "{} A row-by-row answer has at most {MAX_ROWS} rows. Bounds: {}.",
                self.description,
                Formula::bounds()
            ),
            Kind::Block | Kind::Transaction | Kind::Address | Kind::Mempool | Kind::Mining => {
                format!("{} {UNITS}", self.description)
            }
            Kind::Fetch | Kind::Distribution | Kind::Coins | Kind::Api => self.description.to_owned(),
        }
    }

    /// `` `get_series` Get series values: `series`*, `index`*, ... ``, as the skill lists it.
    pub fn outline(&'static self) -> String {
        let arguments = self
            .arguments()
            .map(|argument| format!("`{}`{}", argument.name, if argument.required { "*" } else { "" }))
            .collect::<Vec<_>>();
        format!("`{}` {}: {}", self.name, self.title, arguments.join(", "))
    }

    /// The JSON text this call answers with, or what failed; an error the caller can fix closes with an example. Its
    /// reads take at most [`MAX_ANSWER_BYTES`] together, within [`REQUEST_TIMEOUT`].
    pub async fn call(&'static self, state: &AppState, arguments: &Map<String, Value>) -> Result<String, String> {
        let call = Call { state, tool: self, arguments, budget: AtomicUsize::new(MAX_ANSWER_BYTES) };
        let answer = match self.check(arguments) {
            Ok(args) => timeout(REQUEST_TIMEOUT, self.run(&call, &args)).await.unwrap_or_else(|_| {
                Err(fix(format!(
                    "{} ran past {} s, the most a call runs: ask for less, with fewer parts or a shorter range",
                    self.name,
                    REQUEST_TIMEOUT.as_secs()
                )))
            }),
            Err(failure) => Err(failure),
        };
        answer.map_err(|Failure { message, fix, example }| {
            if !fix {
                return message;
            }
            let stop = if message.ends_with('.') { "" } else { "." };
            format!("{message}{stop} Example: {}", example.as_deref().unwrap_or(self.example))
        })
    }

    fn check(&'static self, values: &Map<String, Value>) -> Result<Args, Failure> {
        let name = self.name;
        if let Some(unknown) = values.keys().find(|key| self.argument(key).is_none()) {
            let names = self.arguments().map(|argument| argument.name).collect::<Vec<_>>();
            return Err(fix(match names.as_slice() {
                [one] => format!("{name} has no argument `{unknown}`: its one argument is `{one}`"),
                _ => format!("{name} has no argument `{unknown}`: its arguments are {}", quoted(&names)),
            }));
        }
        let values = self
            .arguments()
            .filter_map(|argument| Some((argument.name.to_owned(), argument.cleaned(values.get(argument.name)?))))
            .collect::<Map<_, _>>();
        for argument in self.arguments() {
            match values.get(argument.name).filter(|value| !absent(value)) {
                None if argument.required => return Err(self.missing(argument.name)),
                Some(value) if !argument.shape.takes(value) => {
                    return Err(fix(format!(
                        "{name}'s `{}` takes {}, not {}",
                        argument.name,
                        argument.shape.expects(),
                        clipped(&value.to_string())
                    )));
                }
                _ => {}
            }
        }
        Ok(Args { tool: self, values })
    }

    /// What to ask in place of a call whose reads are over [`MAX_ANSWER_BYTES`]: something that answers whatever the
    /// block, transaction or address.
    fn instead(&self) -> &'static str {
        match self.kind {
            Kind::Search | Kind::Fetch | Kind::Transaction => {
                "`read_api`'s `get_transaction_progress` says whether a transaction of any size is in a block, which and \
                 when, and `get_transaction`'s `start` and `end` narrow a `kind` down to one"
            }
            Kind::Block => {
                "without `txs` the block's summary answers, `read_api`'s `get_block_txids` lists its transactions, and \
                 `get_transaction` reads one"
            }
            Kind::Address => {
                "`history` says what each payment did, in a row each, and `limit` takes fewer `txs`, down to 1"
            }
            Kind::Series | Kind::Compute => "ask for fewer series, or fewer rows with `last`",
            Kind::Mempool => "`include` one part at a time",
            Kind::Mining => "`include` one part at a time, or take a shorter `period`",
            Kind::Distribution => "take `agg` `log100`, or `at` one block in place of a day",
            Kind::Coins | Kind::Api => "narrow its arguments, where it has any that do",
        }
    }

    fn missing(&'static self, name: &str) -> Failure {
        let about = self.argument(name).map_or_else(String::new, |argument| {
            if argument.description.is_empty() {
                argument.shape.expects()
            } else {
                argument.description.to_owned()
            }
        });
        fix(format!("{} needs `{name}`: {about}", self.name))
    }

    async fn run(&'static self, state: &Call<'_>, args: &Args) -> Result<String, Failure> {
        match self.kind {
            Kind::Search => {
                let limit = args.integer("limit").map_or(SERIES_RESULTS, |limit| limit as usize);
                search(state, args.need("query")?, limit).await
            }
            Kind::Fetch => fetch(state, args.need("id")?).await,
            Kind::Series => get_series(state, args).await,
            Kind::Block => get_block(state, args).await,
            Kind::Transaction => get_transaction(state, args).await,
            Kind::Address => get_address(state, args).await,
            Kind::Mempool => get_mempool(state, args).await,
            Kind::Mining => get_mining(state, args).await,
            Kind::Distribution => get_distribution(state, args).await,
            Kind::Coins => coins(state, args).await,
            Kind::Compute => compute(state, args).await,
            Kind::Api => read_api(state, args).await,
        }
    }
}

impl Shape {
    fn schema(self, like: &impl Fn(&str, &str) -> Value, operations: &[&str]) -> Value {
        match self {
            Shape::Text => json!({ "type": "string" }),
            // No pattern: `txid` also takes a `tx:` id from `search`.
            Shape::Txid => json!({ "type": "string" }),
            Shape::Integer => json!({ "type": "integer" }),
            Shape::Count(minimum, maximum) => {
                let mut schema = json!({ "type": "integer", "minimum": minimum });
                if let Some(maximum) = maximum {
                    schema["maximum"] = maximum.into();
                }
                schema
            }
            Shape::Point => json!({ "type": ["integer", "string"], "minimum": 0 }),
            Shape::Ids => json!({ "anyOf": [{ "type": "string" }, { "type": "array", "items": { "type": "string" } }] }),
            Shape::Include(tables) => {
                json!({ "type": "array", "items": { "type": "string", "enum": include_names(tables) } })
            }
            Shape::Choice(choices) => json!({ "type": "string", "enum": choices }),
            Shape::Like(tool, argument) => like(tool, argument),
            Shape::Operation => json!({ "type": "string", "enum": operations }),
            Shape::Object => json!({ "type": "object" }),
        }
    }

    fn takes(self, value: &Value) -> bool {
        let strings = || value.is_string() || value.as_array().is_some_and(|items| items.iter().all(Value::is_string));
        match self {
            Shape::Text | Shape::Like(..) | Shape::Operation => value.is_string(),
            Shape::Object => value.is_object(),
            Shape::Txid => value.as_str().is_some_and(is_hash),
            Shape::Integer => value.is_i64(),
            Shape::Count(minimum, maximum) => value
                .as_i64()
                .is_some_and(|number| number >= minimum && maximum.is_none_or(|maximum| number <= maximum)),
            // A row from the end is `last`'s.
            Shape::Point => value.is_u64() || value.as_str().is_some_and(|text| !text.starts_with('-')),
            Shape::Ids | Shape::Include(_) => strings(),
            Shape::Choice(choices) => value.as_str().is_some_and(|text| choices.contains(&text)),
        }
    }

    fn expects(self) -> String {
        match self {
            Shape::Text | Shape::Like(..) => "a string".to_owned(),
            Shape::Operation => "an operation id".to_owned(),
            Shape::Object => "an object of arguments by name".to_owned(),
            Shape::Txid => "a txid, 64 lowercase hex digits".to_owned(),
            Shape::Integer => "an integer".to_owned(),
            Shape::Count(minimum, None) => format!("an integer from {minimum}"),
            Shape::Count(minimum, Some(maximum)) => format!("an integer from {minimum} to {maximum}"),
            Shape::Point => "a block height (from 0), or a date or time".to_owned(),
            Shape::Ids => "a series id, or a list of them".to_owned(),
            Shape::Include(tables) => format!("a list of {}", quoted(&include_names(tables))),
            Shape::Choice(choices) => format!("one of {}", quoted(choices)),
        }
    }
}

impl Argument {
    /// `value` trimmed, a comma-separated list of ids or parts split, and a search id's kind cut from an argument
    /// naming what the id names.
    fn cleaned(&self, value: &Value) -> Value {
        let kind = SEARCH_IDS
            .iter()
            .find(|(_, argument)| *argument == self.name)
            .map(|(kind, _)| *kind);
        let text = |text: &str| -> Value {
            let text = text.trim();
            kind.and_then(|kind| text.strip_prefix(kind)?.strip_prefix(':'))
                .unwrap_or(text)
                .into()
        };
        match (value, self.shape) {
            (Value::String(list), Shape::Ids | Shape::Include(_)) => {
                list.split(',').filter(|entry| !entry.trim().is_empty()).map(text).collect()
            }
            (Value::String(string), _) => text(string),
            (Value::Array(items), _) => items
                .iter()
                .map(|item| item.as_str().map_or_else(|| item.clone(), text))
                .collect(),
            (other, _) => other.clone(),
        }
    }
}

/// The parts `include` may name in `tables`, each once.
fn include_names(tables: &[&[Part]]) -> Vec<&'static str> {
    let mut names = Vec::new();
    for part in tables.iter().copied().flatten().filter(|part| part.read != Read::Always) {
        if !names.contains(&part.name) {
            names.push(part.name);
        }
    }
    names
}

/// Not given: null, a blank string or an empty list.
fn absent(value: &Value) -> bool {
    value.is_null()
        || value.as_str().is_some_and(|text| text.trim().is_empty())
        || value.as_array().is_some_and(Vec::is_empty)
}

/// What failed, and whether the caller fixes it by changing the call.
struct Failure {
    message: String,
    fix: bool,
    /// The call that works it closes with, when not the tool's own example.
    example: Option<String>,
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self { message, fix: false, example: None }
    }
}

fn fix(message: impl Into<String>) -> Failure {
    Failure { message: message.into(), fix: true, example: None }
}

/// A call's arguments, checked against its tool and [cleaned](Argument::cleaned).
struct Args {
    tool: &'static Tool,
    values: Map<String, Value>,
}

impl Args {
    fn get(&self, name: &str) -> Option<&Value> {
        self.values.get(name).filter(|value| !absent(value))
    }

    fn text(&self, name: &str) -> Option<&str> {
        self.get(name)
            .and_then(Value::as_str)
            .or_else(|| self.tool.argument(name)?.default)
    }

    fn need(&self, name: &str) -> Result<&str, Failure> {
        self.text(name).ok_or_else(|| self.tool.missing(name))
    }

    fn integer(&self, name: &str) -> Option<i64> {
        self.get(name)?.as_i64()
    }

    fn point(&self, name: &str) -> Option<Point<'_>> {
        let value = self.get(name)?;
        value.as_i64().map(Point::Number).or_else(|| value.as_str().map(Point::Text))
    }

    /// A list's entries: a string's comma-separated ones are a list already.
    fn list(&self, name: &str) -> Vec<&str> {
        match self.get(name) {
            Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).filter(|entry| !entry.is_empty()).collect(),
            _ => Vec::new(),
        }
    }

    fn index(&self) -> Result<Option<Index>, Failure> {
        self.text("index")
            .map(|name| Index::try_from(name).map_err(|error| fix(error.to_string())))
            .transpose()
    }

    /// The arguments the tool passes on, under the API parameters they fill: each given one, or its default.
    fn parameters(&self) -> Map<String, Value> {
        self.tool
            .arguments()
            .filter_map(|argument| {
                let value = self.get(argument.name).cloned().or_else(|| argument.default.map(Value::from))?;
                Some(argument.parameters.iter().map(move |parameter| ((*parameter).to_owned(), value.clone())))
            })
            .flatten()
            .collect()
    }

    /// Refuses a given argument this call reads nowhere, which would drop it silently: one passed on that none of
    /// `operations` takes, or `include` when the call reads no parts (`parts` false).
    fn read_by(&self, state: &Call<'_>, operations: &[&str], parts: bool) -> Result<(), Failure> {
        let unread = self
            .tool
            .arguments()
            .filter(|argument| self.get(argument.name).is_some())
            .find(|argument| match (argument.parameters, argument.shape) {
                ([], Shape::Include(_)) => !parts,
                ([], _) => false,
                (parameters, _) => !operations
                    .iter()
                    .any(|operation| parameters.iter().any(|parameter| state.takes(operation, parameter))),
            });
        let Some(argument) = unread else {
            return Ok(());
        };
        let applies = match argument.description {
            "" => String::new(),
            description => format!(": {description}"),
        };
        Err(fix(format!("{}'s `{}` doesn't apply to this call{applies}", self.tool.name, argument.name)))
    }
}

/// Where rows start or end: a block height, or what the API reads (a date, a time, a row from the end).
#[derive(Clone, Copy)]
enum Point<'a> {
    Number(i64),
    Text(&'a str),
}

impl Point<'_> {
    fn height(self) -> Option<u32> {
        match self {
            Point::Number(number) => u32::try_from(number).ok(),
            Point::Text(text) if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) => text.parse().ok(),
            Point::Text(_) => None,
        }
    }

    fn value(self) -> Value {
        match self {
            Point::Number(number) => number.into(),
            Point::Text(text) => text.into(),
        }
    }
}

/// A designed data tool's answer, and what it is cited by. The answer is the API's JSON as it answered, unparsed so
/// every number stays exact (a BTC amount past 2^53 sats has more digits than an f64), or what a tool composes of it
/// (a table, a bundle).
struct Answer<A = Box<RawValue>> {
    answer: A,
    /// What each column of a table holds, by its name.
    unit: Option<Map<String, Value>>,
    /// The rows `compute` read, in words.
    range: Option<String>,
    /// What a reader would get wrong from the answer alone.
    note: Option<String>,
    /// The block the answer is as of; the tip when `None`.
    height: Option<u32>,
    /// The reads it was made from.
    source: Vec<String>,
    /// The page showing it, when its subject names none.
    page: Option<&'static str>,
    /// What it reads, named as `cite::line` takes it: `series` and `index`, or a `hash`, `txid`, `address` or `slug`.
    subject: Map<String, Value>,
    /// The read the cite links.
    data: String,
    /// The answer, when it is one value of a series.
    figure: Option<Figure>,
    /// The answer, when it is one value of anything else.
    value: Option<String>,
}

impl<A: Serialize> Answer<A> {
    fn new(answer: A) -> Self {
        Self {
            answer,
            unit: None,
            range: None,
            note: None,
            height: None,
            source: Vec::new(),
            page: None,
            subject: Map::new(),
            data: String::new(),
            figure: None,
            value: None,
        }
    }

    /// `{more?, answer, unit?, range?, note?, as_of: {height}, source, cite}`, `more` on an answer [`Page`] cuts.
    async fn render(self, state: &Call<'_>) -> Result<String, Failure> {
        let height = match self.height {
            Some(height) => height,
            None => state.tip()?.1,
        };
        let series = self.subject.contains_key("series");
        let cite = match &self.figure {
            Some(figure) => cite::figure(state, figure, &self.data),
            None => {
                // As the generated tools' cite does, only a series read names its block: the API dates nothing else.
                let cited = series.then_some(height);
                cite::line(state, &self.subject, &self.data, self.page, cited, self.value.as_deref()).await
            }
        };
        let mut envelope = Envelope {
            more: None,
            answer: to_raw_value(&self.answer).expect("an answer serializes"),
            unit: self.unit,
            range: self.range,
            note: self.note,
            as_of: json!({ "height": height }),
            source: self.source,
            cite,
        };
        let text = envelope.text();
        let skip = state.arguments.get("skip").and_then(Value::as_u64).unwrap_or(0) as usize;
        if skip == 0 && text.len() < MAX_CHARACTERS {
            return Ok(text);
        }
        // A series' sources are ids, read together at `data`.
        let uncut = if series {
            format!("{}{}", state.site_url, self.data)
        } else {
            envelope.source.iter().map(|path| format!("{}{path}", state.site_url)).collect::<Vec<_>>().join(" ")
        };
        let page = Page {
            tool: state.tool.name,
            arguments: state.arguments,
            skip,
            // Their rows all run up, by time, height, price or balance, and don't say so: they are columns or dates.
            from_end: matches!(state.tool.kind, Kind::Series | Kind::Compute | Kind::Distribution),
            uncut: &uncut,
        };
        let answer = envelope.answer.get();
        let (more, answer) = page.of(answer, MAX_CHARACTERS.saturating_sub(text.len() - answer.len()))?;
        envelope.more = Some(more);
        envelope.answer = RawValue::from_string(answer).map_err(invalid_json)?;
        Ok(envelope.text())
    }
}

#[derive(Serialize)]
struct Envelope {
    #[serde(skip_serializing_if = "Option::is_none")]
    more: Option<String>,
    answer: Box<RawValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unit: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    range: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    as_of: Value,
    source: Vec<String>,
    cite: String,
}

impl Envelope {
    fn text(&self) -> String {
        serde_json::to_string(self).expect("an envelope serializes")
    }
}

/// A bundle's parts, `{part: answer, ...}` in their order, each as the API answered it.
struct Parts(Vec<(&'static str, Box<RawValue>)>);

impl Parts {
    fn get(&self, name: &str) -> Option<&RawValue> {
        self.0.iter().find(|(part, _)| *part == name).map(|(_, value)| &**value)
    }

    /// Rewrites part `name`, when read, through its parsed value.
    fn edit(&mut self, name: &str, edit: impl FnOnce(Value) -> Value) -> Result<(), Failure> {
        if let Some((_, part)) = self.0.iter_mut().find(|(part, _)| *part == name) {
            *part = to_raw_value(&edit(from_str(part.get()).map_err(invalid_json)?)).expect("JSON serializes");
        }
        Ok(())
    }
}

impl Serialize for Parts {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(name, value)| (name, value)))
    }
}

/// A value as a cite repeats it: a string's text, anything else as written; `None` for `null`.
fn cited(value: &RawValue) -> Option<String> {
    match value.get() {
        "null" => None,
        text if text.starts_with('"') => from_str(text).ok(),
        text => Some(text.to_owned()),
    }
}

/// The block an answer is as of, when it names one: its `height`, else its `last`.
#[derive(Deserialize)]
struct AsOf {
    height: Option<u32>,
    last: Option<u32>,
}

impl AsOf {
    fn read(answer: &RawValue) -> Option<u32> {
        let as_of = from_str::<Self>(answer.get()).ok()?;
        as_of.height.or(as_of.last)
    }
}

/// `{results: [{id, title, url}]}`, a series' with its value: the block, transaction, address or pool `query` names, else the series its words
/// find.
async fn search(state: &Call<'_>, query: &str, limit: usize) -> Result<String, Failure> {
    if let Some(result) = on_chain(state, query).await? {
        return Ok(json!({ "results": [result] }).to_string());
    }
    let (_, got) = state
        .reply("search_series_latest", &object([("q", query.into()), ("limit", limit.into())]))
        .await?;
    // As written, so every digit stays.
    let found = serde_json::from_slice::<SearchLatest<&RawValue>>(&got.body).map_err(invalid_json)?;
    let results = found
        .series
        .iter()
        .map(|series| Found {
            id: format!("series:{}", series.id),
            title: series_title(&series.id, series.summary.as_deref().unwrap_or("")),
            matched: series.matched,
            met: series.met,
            url: chart_url(&state.site_url, &[series.id.to_string()]),
            value: series.value,
            unit: series.unit.as_deref(),
            index: series.index,
            row: &series.row,
            unfinished: series.unfinished.as_ref(),
        })
        .collect();
    let searched_for = found.searched_for.as_deref();
    let note = found.series.is_empty().then_some(NOTHING_FOUND);
    let answer = FoundSeries { results, note, searched_for, height: found.height, time: &found.time };
    Ok(serde_json::to_string(&answer).expect("JSON serializes"))
}

/// How to ask again, on a search without a result.
const NOTHING_FOUND: &str = "Nothing here goes by these words. Name one thing measured, in two or three plain words and \
                             without the question around it (`block interval`, `transaction size`, `realized \
                             profit`): records, averages and counts over a range are worked out by `compute` \
                             from what is found. A transaction, block or address by its id is one the node doesn't see.";

/// The series `search` finds, every value as of the block at `height`.
#[derive(Serialize)]
struct FoundSeries<'a> {
    results: Vec<Found<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    searched_for: Option<&'a str>,
    height: Height,
    time: &'a str,
}

#[derive(Serialize)]
struct Found<'a> {
    id: String,
    title: String,
    #[serde(rename = "match")]
    matched: Match,
    met: f32,
    url: String,
    value: &'a RawValue,
    unit: Option<&'a str>,
    index: Index,
    row: &'a Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    unfinished: Option<&'a UnfinishedRow>,
}

/// The search result for the block (by height or hash), transaction, mining pool (by slug or name) or address
/// `query` is, if it is one.
async fn on_chain(state: &Call<'_>, query: &str) -> Result<Option<Value>, Failure> {
    let site = &state.site_url;
    let block = |hash: &str, height: u32| {
        json!({
            "id": format!("block:{hash}"),
            "title": format!("Block {}", grouped(height)),
            "url": format!("{site}/explorer/block/{hash}"),
        })
    };
    if let Some(height) = Point::Text(query).height() {
        let hash = state
            .found("get_block_hash_by_height", &object([("height", height.into())]))
            .await?;
        return Ok(hash.as_ref().and_then(Value::as_str).map(|hash| block(hash, height)));
    }
    let hash = query.to_ascii_lowercase();
    if is_hash(&hash) {
        let status = state.found("get_block_status", &object([("hash", hash.as_str().into())])).await?;
        if let Some(status) = status
            && status["in_best_chain"] == true
            && let Some(height) = status["height"].as_u64().and_then(|height| u32::try_from(height).ok())
        {
            return Ok(Some(block(&hash, height)));
        }
        // (A few fields for any size, where the transaction itself can be over what a call reads.)
        let (_, tx) = state.read("get_transaction_progress", &object([("txid", hash.as_str().into())])).await?;
        return Ok(["waiting", "mined"].contains(&tx["state"].as_str().unwrap_or_default()).then(|| {
            json!({
                "id": format!("tx:{hash}"),
                "title": format!("Transaction {hash}"),
                "url": format!("{site}/explorer/tx/{hash}"),
            })
        }));
    }
    let words = normalized(query);
    let (_, pools) = state.read("get_pools", &Map::new()).await?;
    let named = |of: &Value| of["name"].as_str().is_some_and(|name| normalized(name) == words);
    if let Some(pool) = pools.as_array().into_iter().flatten().find(|pool| {
        pool["slug"] == words.as_str() || named(pool) || pool["former_names"].as_array().into_iter().flatten().any(named)
    }) {
        let slug = pool["slug"].as_str().unwrap_or_default();
        let name = pool["name"].as_str().unwrap_or(slug);
        return Ok(Some(json!({
            "id": format!("pool:{slug}"),
            "title": format!("Mining pool {name}"),
            "url": format!("{site}/miners/{}/", encode_component(slug)),
        })));
    }
    if query.contains(char::is_whitespace) {
        return Ok(None);
    }
    // Only an address `fetch` can read: a word of another form (a series id like `tx_count`) is a 400, so series
    // search, and so is an address of a type with no use yet.
    let address = state.found("get_address", &object([("address", query.into())])).await?;
    Ok(address.map(|_| {
        json!({
            "id": format!("address:{query}"),
            "title": format!("Address {query}"),
            "url": format!("{site}/explorer/address/{}", encode_component(query)),
        })
    }))
}

/// `{id, title, text, url, metadata, cite}` for an id `search` returned.
async fn fetch(state: &Call<'_>, id: &str) -> Result<String, Failure> {
    let site = &state.site_url;
    let (kind, key) = id
        .split_once(':')
        .filter(|(_, key)| !key.is_empty())
        .ok_or_else(|| wrong_id(id))?;
    let encoded = encode_component(key).to_string();
    let (title, text, url, metadata, cite) = match kind {
        "series" => {
            let (_, info) = state.read("get_series_info", &object([("series", key.into())])).await?;
            let indexes = info["indexes"].as_array().map(Vec::as_slice).unwrap_or_default();
            let index = indexes
                .iter()
                .filter_map(Value::as_str)
                .find(|&index| index == "height")
                .or_else(|| indexes.first()?.as_str())
                .ok_or_else(|| format!("Series {key} lists no index"))?;
            let kind = info["type"].as_str().unwrap_or("");
            let unit = info["unit"].as_str().unwrap_or("");
            let description = info["description"].as_str().unwrap_or("");
            let subject = object([("series", key.into()), ("index", index.into())]);
            let path = state.route("get_series_latest", &subject)?;
            let accumulation = info["accumulation"].as_str().unwrap_or("");
            let mut metadata = json!({
                "type": kind,
                "unit": unit,
                "indexes": indexes,
                "nullable": info["nullable"],
                "accumulation": accumulation,
            });
            let latest = match Index::try_from(index) {
                Ok(index) => state.figure(key, index, RangeIndex::Int(-1)).await,
                Err(error) => Err(error.to_string()),
            };
            let (text, cite) = match &latest {
                Ok(figure) => {
                    metadata["height"] = (*figure.height).into();
                    metadata["value"] = figure.value.as_str().into();
                    metadata["index"] = index.into();
                    metadata["data"] = format!("{site}{path}").into();
                    // The sentence says the value's unit and the description's first paragraph.
                    let rest = description.split_once("\n\n").map_or("", |(_, rest)| rest);
                    (format!("{figure}\n\n{rest}"), cite::figure(state, figure, &path))
                }
                Err(error) => (
                    format!("{description}\n\nNo latest value: {error}\n\nUnit: {unit}"),
                    cite::line(state, &subject, &path, None, None, None).await,
                ),
            };
            let text = format!("{}\n\nAccumulation: {accumulation}", text.trim_end());
            let title = series_title(key, description.split("\n\n").next().unwrap_or(""));
            (title, text, chart_url(site, &[key.to_owned()]), metadata, cite)
        }
        "block" => {
            let hash = match Point::Text(key).height() {
                Some(height) => {
                    state
                        .text("get_block_hash_by_height", &object([("height", height.into())]))
                        .await?
                }
                None => key.to_ascii_lowercase(),
            };
            let (text, cite) = described(state, "get_block_v1", "hash", &hash).await?;
            let height = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|block| block["height"].as_u64())
                .and_then(|height| u32::try_from(height).ok());
            let title = height.map_or_else(|| format!("Block {hash}"), |height| format!("Block {}", grouped(height)));
            let url = format!("{site}/explorer/block/{hash}");
            (title, text, url, json!({ "hash": hash, "height": height }), cite)
        }
        "tx" => {
            let (mut text, cite) = described(state, "get_tx", "txid", key).await?;
            // The one kind that can be long, here in a field, where a quote takes two characters. Its other pages are
            // `get_transaction`'s.
            let room = MAX_CHARACTERS - 2_000;
            if Value::from(text.as_str()).to_string().len() > room {
                let page = Page {
                    tool: of(Kind::Transaction).name,
                    arguments: &object([("txid", key.into())]),
                    skip: 0,
                    from_end: false,
                    uncut: &format!("{site}/api/tx/{encoded}"),
                };
                let (more, page) = page.of(&text, room / 2)?;
                text = format!("{more}\n\n{page}");
            }
            let url = format!("{site}/explorer/tx/{encoded}");
            (format!("Transaction {key}"), text, url, json!({ "txid": key }), cite)
        }
        "address" => {
            let (text, cite) = described(state, "get_address", "address", key).await?;
            let url = format!("{site}/explorer/address/{encoded}");
            (format!("Address {key}"), text, url, json!({ "address": key }), cite)
        }
        "pool" => {
            let (text, cite) = described(state, "get_pool", "slug", key).await?;
            let url = format!("{site}/miners/{encoded}/");
            (format!("Mining pool {key}"), text, url, json!({ "slug": key }), cite)
        }
        _ => return Err(wrong_id(id)),
    };
    Ok(json!({ "id": id, "title": title, "text": text, "url": url, "metadata": metadata, "cite": cite }).to_string())
}

/// `operation`'s answer about what its argument `argument` names, as text, and its cite.
async fn described(
    state: &Call<'_>,
    operation: &str,
    argument: &str,
    key: &str,
) -> Result<(String, String), Failure> {
    let subject = object([(argument, key.into())]);
    let (path, got) = state.reply(operation, &subject).await?;
    let text = got.text()?;
    Ok((text, cite::line(state, &subject, &path, None, None, None).await))
}

fn wrong_id(id: &str) -> Failure {
    fix(format!(
        "fetch takes an id from `search`: `series:<id>`, `block:<height or hash>`, `tx:<txid>`, `address:<address>` \
         or `pool:<slug>`, not `{id}`"
    ))
}

async fn get_series(state: &Call<'_>, args: &Args) -> Result<String, Failure> {
    let ids = args.list("series").into_iter().map(str::to_owned).collect::<Vec<_>>();
    let index = args.index()?.ok_or_else(|| args.tool.missing("index"))?;
    let mut query = selection(state, args, index, Some(MAX_ROWS)).await?;
    query.insert("series".to_owned(), ids.join(",").into());
    query.insert("index".to_owned(), index.name().into());
    let (path, got) = state.reply("get_series_table", &query).await?;
    let height = got.as_of;
    let data = got.canonical.clone().unwrap_or(path);
    let mut table = serde_json::from_slice::<Table>(&got.body).map_err(invalid_json)?;
    capped(args.tool, index, table.rows.len())?;
    let figure = match (ids.as_slice(), table.rows.as_slice()) {
        // The call itself answered, so a failed read only leaves the cite without the value's sentence.
        ([id], [row]) => match first_cell(row) {
            Some(at) => state.figure(id, index, at).await.ok(),
            None => None,
        },
        _ => None,
    };
    let unit = mem::take(&mut table.unit);
    Answer {
        answer: table,
        unit: Some(unit),
        range: None,
        note: None,
        height,
        source: ids.iter().map(|id| format!("series:{id}")).collect(),
        page: None,
        subject: object([("series", ids.clone().into()), ("index", index.name().into())]),
        data,
        figure,
        value: None,
    }
    .render(state)
    .await
}

/// `compute_series`, its answer keyed as `get_series` keys rows. The route evaluates and bounds the formula; it is
/// parsed here too, for the series its cite names and whether its answer is row by row, and fails as the route would.
async fn compute(state: &Call<'_>, args: &Args) -> Result<String, Failure> {
    let text = args.need("formula")?;
    let formula = Formula::parse(text).map_err(|error| fix(without_example(&error.to_string())))?;
    let ids = formula.series().iter().map(ToString::to_string).collect::<Vec<_>>();
    let index = args.index()?;
    // A row-by-row answer is capped as `get_series` rows are, so the route reads no row past it; a reduction reads
    // its whole range.
    let cap = formula.is_column().then_some(MAX_ROWS);
    let mut query = match index {
        Some(index) => selection(state, args, index, cap).await?,
        None if ["at", "start", "end", "last"].iter().any(|name| args.get(name).is_some()) => {
            return Err(fix("compute needs `index` to select rows by `at`, `start`, `end` or `last`"));
        }
        None => Map::new(),
    };
    query.insert("formula".to_owned(), text.into());
    query.insert("index".to_owned(), index.map(|index| index.name()).into());
    let (path, got) = state.reply("compute_series", &query).await?;
    let height = got.as_of;
    let data = got.canonical.clone().unwrap_or(path);
    let (answer, value) = match index.filter(|_| formula.is_column()) {
        Some(index) => {
            let column = serde_json::from_slice::<Column>(&got.body).map_err(invalid_json)?;
            capped(args.tool, index, column.data.len())?;
            let rows = (column.start..).map(|row| row_key(index, row)).zip(column.data).collect();
            (Computed::Column { columns: [row_key_name(index), "value"], rows, note: column.note }, None)
        }
        None => {
            let answer = got.json()?;
            let value = from_str::<Single>(answer.get()).ok().and_then(|single| cited(single.value));
            (Computed::Whole(answer), value)
        }
    };
    // Numbers alone read no series: the request is all there is to cite.
    let (source, subject) = if ids.is_empty() {
        (vec![data.clone()], Map::new())
    } else {
        let subject = object([("series", ids.clone().into()), ("index", index.map(|index| index.name()).into())]);
        (ids.iter().map(|id| format!("series:{id}")).collect(), subject)
    };
    let unasked = if formula.is_column() { "the latest row" } else { "the whole series" };
    let range = (!ids.is_empty()).then(|| rows_asked(args, unasked));
    Answer { range, height, source, subject, data, value, ..Answer::new(answer) }
        .render(state)
        .await
}

/// The rows a request selects, in words; `unasked` when it names none.
fn rows_asked(args: &Args, unasked: &str) -> String {
    let asked = |name| {
        let point = args.get(name)?;
        Some(point.as_str().map_or_else(|| point.to_string(), str::to_owned))
    };
    if let Some(at) = asked("at") {
        return format!("the one row at {at}");
    }
    match (args.integer("last"), asked("start"), asked("end")) {
        (Some(1), ..) => "the latest row".to_owned(),
        (Some(last), ..) => format!("the last {last} rows"),
        (_, Some(start), Some(end)) => format!("from {start} up to {end}, not included"),
        (_, Some(start), None) => format!("from {start} to the latest row"),
        (_, None, Some(end)) => format!("from the first row up to {end}, not included"),
        (_, None, None) => unasked.to_owned(),
    }
}

/// The table the API answers, passed on but for its `unit`, which the envelope carries.
#[derive(Deserialize, Serialize)]
struct Table<'a> {
    #[serde(borrow)]
    columns: &'a RawValue,
    rows: Vec<&'a RawValue>,
    #[serde(skip_serializing)]
    unit: Map<String, Value>,
    unfinished: &'a RawValue,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

/// The point a table's row is named by.
fn first_cell(row: &RawValue) -> Option<RangeIndex> {
    let cells = from_str::<Vec<&RawValue>>(row.get()).ok()?;
    let name = cells.first()?.get().trim_matches('"');
    serde_json::from_value(name.into()).ok()
}

/// A row-by-row formula's answer, `{index, start, end, data, note?}`.
#[derive(Deserialize)]
struct Column<'a> {
    start: usize,
    #[serde(borrow)]
    data: Vec<&'a RawValue>,
    #[serde(default)]
    note: Option<String>,
}

/// `{value}`, a reduction's answer.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Single<'a> {
    #[serde(borrow)]
    value: &'a RawValue,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Computed<'a> {
    Column {
        columns: [&'static str; 2],
        rows: Vec<(Value, &'a RawValue)>,
        #[serde(skip_serializing_if = "Option::is_none")]
        note: Option<String>,
    },
    Whole(Box<RawValue>),
}

/// Refuses more than [`MAX_ROWS`] rows, which a capped [`selection`] shows by reading one more.
fn capped(tool: &Tool, index: Index, rows: usize) -> Result<(), Failure> {
    if rows <= MAX_ROWS {
        return Ok(());
    }
    let reduce = if matches!(tool.kind, Kind::Compute) { "reduce it (count, max, mean, last, ...), " } else { "" };
    Err(fix(format!(
        "That range holds more than {MAX_ROWS} rows of {index}, the most one call returns: {reduce}narrow it, use \
         `last`, or use a coarser index"
    )))
}

/// The `start`, `end` and `limit` selecting the rows `args` asks for: `at` one row, `last` the newest N, `start` and
/// `end` a range. With a `cap`, a range reads one row more, which shows it is over the cap, and no range is the latest
/// row; without one (a reduction), no range is the whole series.
async fn selection(
    state: &Call<'_>,
    args: &Args,
    index: Index,
    cap: Option<usize>,
) -> Result<Map<String, Value>, Failure> {
    let (at, last, start, end) = (args.point("at"), args.integer("last"), args.point("start"), args.point("end"));
    let range = start.is_some() || end.is_some();
    if usize::from(at.is_some()) + usize::from(last.is_some()) + usize::from(range) > 1 {
        return Err(fix(format!("{} takes one of `at`, `last` or `start`/`end`", args.tool.name)));
    }
    let limit = Value::from(cap.map(|cap| cap + 1));
    Ok(if let Some(at) = at {
        object([("start", state.point(index, at, false).await?), ("limit", 1.into())])
    } else if let Some(last) = last {
        object([("start", (-last).into()), ("limit", limit)])
    } else if range {
        let start = match start {
            Some(start) => state.point(index, start, false).await?,
            None => Value::Null,
        };
        let end = match end {
            Some(end) => state.point(index, end, true).await?,
            None => Value::Null,
        };
        object([("start", start), ("end", end), ("limit", limit)])
    } else if cap.is_some() {
        object([("start", (-1).into())])
    } else {
        Map::new()
    })
}

async fn get_block(state: &Call<'_>, args: &Args) -> Result<String, Failure> {
    let (hash, note) = block_hash(state, args).await?;
    let mut arguments = args.parameters();
    arguments.insert("hash".to_owned(), hash.as_str().into());
    // Without `txs_start`, the block's first transactions.
    arguments.entry("start_index").or_insert(0.into());
    let answer = bundle(state, args, &BLOCK, &arguments).await?;
    let height = answer.answer.get("block").and_then(AsOf::read);
    Answer {
        note,
        height,
        subject: object([("hash", hash.into())]),
        ..answer
    }
    .render(state)
    .await
}

/// The hash of the block `block` names: a height, a hash, `tip`, or a date or time (the last block at or before it);
/// and what to say of a time to come.
async fn block_hash(state: &Call<'_>, args: &Args) -> Result<(String, Option<String>), Failure> {
    let block = args.point("block").ok_or_else(|| args.tool.missing("block"))?;
    if let Some(height) = block.height() {
        let hash = state.text("get_block_hash_by_height", &object([("height", height.into())])).await?;
        return Ok((hash, None));
    }
    let text = match block {
        Point::Text("tip") => return Ok((state.text("get_block_tip_hash", &Map::new()).await?, None)),
        Point::Text(text) => text,
        Point::Number(_) => "",
    };
    let hash = text.to_ascii_lowercase();
    if is_hash(&hash) {
        return Ok((hash, None));
    }
    let time = text
        .parse::<Date>()
        .map(Timestamp::from)
        .ok()
        .or_else(|| text.parse::<jiff::Timestamp>().ok().map(Timestamp::from))
        .ok_or_else(|| {
            fix(format!(
                "get_block's `block` takes a height, a hash, `tip`, or a date or time, not `{}`",
                scalar(&block.value())
            ))
        })?;
    let (_, found) = state
        .read("get_block_by_timestamp", &object([("timestamp", (*time).into())]))
        .await?;
    let hash = found["hash"]
        .as_str()
        .ok_or_else(|| Failure::from("Bitview API's block by timestamp has no `hash`".to_owned()))?;
    let note = (time > Timestamp::now()).then(|| format!("{text} is still to come: this is the latest block."));
    Ok((hash.to_owned(), note))
}

async fn get_transaction(state: &Call<'_>, args: &Args) -> Result<String, Failure> {
    let mut arguments = args.parameters();
    if let Some(kind) = args.text("kind") {
        if args.get("txid").is_some() {
            return Err(fix("get_transaction takes `txid` or `kind`, not both"));
        }
        args.read_by(state, &["get_kind_txs"], false)?;
        arguments.insert("kind".to_owned(), kind.into());
        let ((path, answer), height) = state.at_one_tip(|| state.read_raw("get_kind_txs", &arguments), |_| None).await?;
        return Answer {
            height: Some(height),
            page: Some("/explorer/"),
            source: vec![path.clone()],
            data: path,
            ..Answer::new(answer)
        }
        .render(state)
        .await;
    }
    let txid = args.text("txid").ok_or_else(|| fix("get_transaction needs `txid`, or `kind`"))?;
    arguments.insert("txid".to_owned(), txid.into());
    arguments.insert("txids".to_owned(), json!([txid]));
    let mut answer = bundle(state, args, &TX, &arguments).await?;
    // One txid asked, one time answered.
    answer.answer.edit("first_seen", |first_seen| match first_seen {
        Value::Array(mut times) => times.pop().unwrap_or_default(),
        other => other,
    })?;
    // Spends come in output order; each names its output, so none is read by position.
    answer.answer.edit("outspends", |mut outspends| {
        if let Value::Array(spends) = &mut outspends {
            for (vout, spend) in spends.iter_mut().enumerate() {
                if let Value::Object(fields) = spend {
                    *fields = iter::once(("vout".to_owned(), Value::from(vout)))
                        .chain(mem::take(fields))
                        .collect();
                }
            }
        }
        outspends
    })?;
    Answer { subject: object([("txid", txid.into())]), ..answer }
        .render(state)
        .await
}

async fn get_address(state: &Call<'_>, args: &Args) -> Result<String, Failure> {
    let address = args.need("address")?;
    let mut arguments = args.parameters();
    arguments.insert("address".to_owned(), address.into());
    // Without `limit`, the most rows of a history: its route refuses a longer one that names none.
    arguments.entry("limit").or_insert(ADDRESS_HISTORY_ROWS.into());
    let answer = bundle(state, args, &ADDRESS, &arguments).await?;
    Answer { subject: object([("address", address.into())]), ..answer }
        .render(state)
        .await
}

async fn get_mempool(state: &Call<'_>, args: &Args) -> Result<String, Failure> {
    let answer = bundle(state, args, &MEMPOOL, &Map::new()).await?;
    Answer { page: Some("/explorer/"), ..answer }
        .render(state)
        .await
}

/// What a list of forks is not.
const FORKS_SEEN: &str = "`forks` are the latest 25 or so that this server's own node saw since it was set up: no record of \
                          all there have been, and earlier ones have been longer.";

async fn get_mining(state: &Call<'_>, args: &Args) -> Result<String, Failure> {
    let pool = args.text("pool");
    let mut arguments = args.parameters();
    arguments.insert("slug".to_owned(), pool.into());
    let answer = match pool {
        Some(slug) => Answer {
            subject: object([("slug", slug.into())]),
            ..bundle(state, args, &POOL, &arguments).await?
        },
        None => {
            let answer = bundle(state, args, &MINING, &arguments).await?;
            let note = answer.answer.get("forks").map(|_| FORKS_SEEN.to_owned());
            Answer { note, page: Some("/miners/"), ..answer }
        }
    };
    answer.render(state).await
}

async fn get_distribution(state: &Call<'_>, args: &Args) -> Result<String, Failure> {
    let at = args.get("at").is_some();
    let (operation, page) = match args.need("kind")? {
        "urpd" if at => ("get_urpd", "/studio/"),
        "urpd" => ("get_urpd_latest", "/studio/"),
        "utxo_diff" if at => ("get_utxo_set_diff", "/studio/"),
        "utxo_diff" => {
            return Err(Failure {
                example: Some(r#"{"kind": "utxo_diff", "at": 840000}"#.to_owned()),
                ..fix("get_distribution's `utxo_diff` needs `at`, a block height or a date")
            });
        }
        "balances" if at => ("get_address_balances", "/studio/"),
        "balances" => ("get_address_balances_latest", "/studio/"),
        "address_breakdown" => ("get_address_breakdown", "/exposed/"),
        // `exposed`, the one kind left: `check` takes only these five.
        _ => ("get_exposed_balances", "/exposed/"),
    };
    args.read_by(state, &[operation], false)?;
    let (path, mut answer) = state.read_raw(operation, &args.parameters()).await?;
    let height = AsOf::read(&answer);
    if operation == "get_address_breakdown" {
        answer = without_tables(&answer)?;
    }
    Answer {
        height,
        page: Some(page),
        source: vec![path.clone()],
        data: path,
        ..Answer::new(answer)
    }
    .render(state)
    .await
}

async fn coins(state: &Call<'_>, args: &Args) -> Result<String, Failure> {
    let (data, answer) = state.read_raw("get_coins", &args.parameters()).await?;
    Answer {
        height: AsOf::read(&answer),
        source: vec![data.clone()],
        data,
        ..Answer::new(answer)
    }
    .render(state)
    .await
}

/// The address breakdown with its groups' totals alone: their tables by balance (`bins`, at the balances in `edges`)
/// are 96 % of it.
fn without_tables(breakdown: &RawValue) -> Result<Box<RawValue>, Failure> {
    type Fields = IndexMap<String, Box<RawValue>>;
    let mut breakdown = from_str::<Fields>(breakdown.get()).map_err(invalid_json)?;
    breakdown.shift_remove("edges");
    if let Some(groups) = breakdown.get_mut("groups") {
        let mut totals = from_str::<Vec<Fields>>(groups.get()).map_err(invalid_json)?;
        for group in &mut totals {
            group.shift_remove("bins");
        }
        *groups = to_raw_value(&totals).expect("JSON serializes");
    }
    Ok(to_raw_value(&breakdown).expect("JSON serializes"))
}

/// Any operation of the API by its id (all are GET reads), through its route, in the designed envelope; a binary
/// answer as hex. An error the caller can fix names the operation's arguments and closes with a call of it that works.
async fn read_api(state: &Call<'_>, args: &Args) -> Result<String, Failure> {
    let id = args.need("operation")?;
    let operation = state.catalog.operation(id).ok_or_else(|| match state.catalog.out(id) {
        Some(reason) => fix(format!("read_api doesn't read `{id}`. {reason}")),
        None => fix(format!("read_api has no operation `{id}`: `operation` takes one of the ids its schema lists")),
    })?;
    let arguments = args.get("arguments").and_then(Value::as_object).cloned().unwrap_or_default();
    let explained = |message: String| Failure {
        message: format!("{message}. {}", api_usage(id, operation)),
        fix: true,
        example: Some(api_example(id, operation)),
    };
    let path = tools::api_path(id, &operation.http, &arguments).map_err(explained)?;
    let (got, height) = state.at_one_tip(|| state.got(&path), |got| got.as_of).await?;
    if !got.status.is_success() {
        let failure = refused(got);
        return Err(if failure.fix { explained(failure.message) } else { failure });
    }
    // A series asked by an earlier id cites its current path.
    let data = got.canonical.clone().unwrap_or(path);
    let answer = got.json()?;
    // Only a scalar: an object or list says nothing in a sentence.
    let value = cited(&answer)
        .filter(|value| value.len() <= MAX_CITED_VALUE_BYTES && !answer.get().starts_with(['{', '[']));
    Answer {
        height: Some(height),
        source: vec![data.clone()],
        data,
        subject: arguments,
        value,
        ..Answer::new(answer)
    }
    .render(state)
    .await
}

/// `` `get_stale_tips_below` takes `height`* (integer): A block height... ``, from its generated tool's schema.
fn api_usage(id: &str, operation: &ManifestOperation) -> String {
    let schema = &operation.tool["inputSchema"];
    let required = schema["required"].as_array().map(Vec::as_slice).unwrap_or_default();
    let arguments = schema["properties"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, property)| {
            let star = if required.iter().any(|known| known == name) { "*" } else { "" };
            let kind = property["type"].as_str().unwrap_or("a value");
            match property["description"].as_str() {
                Some(description) => format!("`{name}`{star} ({kind}): {}", first_sentence(description)),
                None => format!("`{name}`{star} ({kind})"),
            }
        })
        .collect::<Vec<_>>();
    if arguments.is_empty() {
        format!("`{id}` takes no arguments")
    } else {
        format!("`{id}` takes {}", arguments.join("; "))
    }
}

/// A `read_api` call of `id` that works: each required argument at its schema's first example or choice (an `enum`,
/// or a `oneOf` of `const`s, which describes each choice). Panics for one that has neither, so the manifest can't
/// make an error close with a call that fails.
pub fn api_example(id: &str, operation: &ManifestOperation) -> String {
    let schema = &operation.tool["inputSchema"];
    let arguments = schema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|name| {
            let property = &schema["properties"][name];
            let value = [&property["examples"][0], &property["enum"][0], &property["oneOf"][0]["const"]]
                .into_iter()
                .find(|value| !value.is_null())
                .cloned()
                .unwrap_or_else(|| panic!("{id}'s `{name}` has no example: give its type one, then `cargo bindgen`"));
            (name.to_owned(), value)
        })
        .collect::<Map<_, _>>();
    let call = if arguments.is_empty() {
        json!({ "operation": id })
    } else {
        json!({ "operation": id, "arguments": arguments })
    };
    call.to_string()
}

/// Reads `table`'s parts for this call, in its order: those always read, then those `include` names or, when it
/// names none, those read by default. `arguments` fill each part's route.
async fn bundle(
    state: &Call<'_>,
    args: &Args,
    table: &[Part],
    arguments: &Map<String, Value>,
) -> Result<Answer<Parts>, Failure> {
    let asked = args.list("include");
    let named = table
        .iter()
        .filter(|part| part.read != Read::Always)
        .map(|part| part.name)
        .collect::<Vec<_>>();
    if let Some(wrong) = asked.iter().find(|name| !named.contains(name)) {
        return Err(fix(format!("{}'s `include` takes {}, not `{wrong}`", args.tool.name, quoted(&named))));
    }
    let parts = table
        .iter()
        .filter(|part| match part.read {
            Read::Always => true,
            Read::ByDefault => asked.is_empty() || asked.contains(&part.name),
            Read::Asked => asked.contains(&part.name),
        })
        .collect::<Vec<_>>();
    let operations = parts.iter().map(|part| part.operation).collect::<Vec<_>>();
    args.read_by(state, &operations, true)?;
    let (reads, height) = state
        .at_one_tip(|| try_join_all(parts.iter().map(|part| state.read_raw(part.operation, arguments))), |_| None)
        .await?;
    let (source, answers) = reads.into_iter().unzip::<_, _, Vec<String>, Vec<_>>();
    Ok(Answer {
        height: Some(height),
        data: source.first().cloned().unwrap_or_default(),
        source,
        ..Answer::new(Parts(parts.iter().map(|part| part.name).zip(answers).collect()))
    })
}

/// The failure an error answer is, in the API's own words: a 4xx is the caller's to fix.
fn refused(got: Got) -> Failure {
    let fix = got.status.is_client_error();
    let problem = serde_json::from_slice::<Value>(&got.body).ok();
    let message = match problem.as_ref().and_then(|problem| problem["error"]["message"].as_str()) {
        Some(message) => format!("Bitview API returned HTTP {}: {}", got.status.as_u16(), without_example(message)),
        None => got.success().err().unwrap_or_default(),
    };
    let code = problem.as_ref().and_then(|problem| problem["error"]["code"].as_str());
    // The API sends to its own routes, or nowhere: here, the tool that leads on. Nothing in the call is wrong, or no
    // example would mend it.
    let next = match code {
        Some("too_many_utxos") => {
            "`get_address` still answers with the address's totals, and with `history` a row per payment"
        }
        Some("unknown_txid") => {
            "`read_api`'s `get_transaction_progress` says whether it was replaced or dropped, as far as this server \
             remembers"
        }
        Some("unknown_pool") => "`read_api`'s `get_pools` lists every pool's name and slug",
        Some("series_not_found") => "`search` finds series by plain words, and only the ids it returns exist",
        _ => return Failure { message, fix, example: None },
    };
    let stop = if message.ends_with(['.', '?']) { "" } else { "." };
    Failure::from(format!("{message}{stop} {next}"))
}

/// An API message without the example it may close with: a query string, where the tool closes with a call.
fn without_example(message: &str) -> &str {
    message.split_once(". Example: ").map_or(message, |(message, _)| message)
}

fn object<const N: usize>(pairs: [(&str, Value); N]) -> Map<String, Value> {
    pairs.into_iter().map(|(name, value)| (name.to_owned(), value)).collect()
}

/// 64 lowercase hex digits: a block hash or a txid as the API takes them.
fn is_hash(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Lowercase letters and digits only: `Foundry USA` as `foundryusa`.
fn normalized(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|letter| letter.to_ascii_lowercase())
        .collect()
}

fn quoted(names: &[&str]) -> String {
    names.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")
}

/// A description's opening sentence: what the series is.
fn first_sentence(text: &str) -> &str {
    let end = text
        .find(". ")
        .map_or(text.find('\n').unwrap_or(text.len()), |end| end + 1);
    text[..end].lines().next().unwrap_or("")
}

fn clipped(value: &str) -> String {
    match value.char_indices().nth(MAX_ECHO_CHARS) {
        Some((end, _)) => format!("{}…", &value[..end]),
        None => value.to_owned(),
    }
}

/// A series' id and its description's first paragraph: what the number is, then whose
/// (a group of coins, a pool), which one sentence alone can leave out.
fn series_title(id: &str, summary: &str) -> String {
    format!("{id}: {summary}")
}

/// How often an answer's reads are made again for blocks that came in between: with one every ten minutes, the second time
/// is as good as always the last.
const ROUNDS: usize = 5;

/// One designed call: the API reads it makes take their bytes from one budget.
struct Call<'a> {
    state: &'a AppState,
    tool: &'static Tool,
    /// As the caller gave them.
    arguments: &'a Map<String, Value>,
    /// The bytes its reads may still take.
    budget: AtomicUsize,
}

impl Deref for Call<'_> {
    type Target = AppState;

    fn deref(&self) -> &AppState {
        self.state
    }
}

impl Call<'_> {
    /// The path `operation` reads for `arguments`, of which it takes those it has parameters for. An error names the
    /// tool called, and the call closes with its example.
    fn route(&self, operation: &str, arguments: &Map<String, Value>) -> Result<String, Failure> {
        let http = &self
            .catalog
            .operation(operation)
            .ok_or_else(|| format!("The MCP manifest has no operation `{operation}`: run `cargo bindgen`"))?
            .http;
        let arguments = arguments
            .iter()
            .filter(|(name, _)| http.parameters.iter().any(|parameter| parameter.argument == **name))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect::<Map<_, _>>();
        tools::api_path(self.tool.name, http, &arguments).map_err(fix)
    }

    /// Whether `operation` has the parameter `parameter`.
    fn takes(&self, operation: &str, parameter: &str) -> bool {
        self.catalog
            .operation(operation)
            .is_some_and(|known| known.http.parameters.iter().any(|known| known.argument == parameter))
    }

    /// `path`'s answer whatever its status, its bytes taken from the budget.
    async fn got(&self, path: &str) -> Result<Got, Failure> {
        let fits = |got: &Got| {
            self.budget
                .try_update(Relaxed, Relaxed, |left| left.checked_sub(got.body.len()))
                .is_ok()
        };
        let got = self.answer(path, self.budget.load(Relaxed)).await?;
        got.filter(fits).ok_or_else(|| {
            Failure::from(format!(
                "This is over {} MiB, the most a call reads: {}. The read that went over, whole: {}{path}",
                MAX_ANSWER_BYTES / (1024 * 1024),
                self.tool.instead(),
                self.site_url
            ))
        })
    }

    /// `path`'s answer, or the failure it is.
    async fn answered(&self, path: &str) -> Result<Got, Failure> {
        let got = self.got(path).await?;
        if got.status.is_success() { Ok(got) } else { Err(refused(got)) }
    }

    async fn reply(&self, operation: &str, arguments: &Map<String, Value>) -> Result<(String, Got), Failure> {
        let path = self.route(operation, arguments)?;
        let got = self.answered(&path).await?;
        Ok((path, got))
    }

    /// `operation`'s answer parsed, for reading its fields.
    async fn read(&self, operation: &str, arguments: &Map<String, Value>) -> Result<(String, Value), Failure> {
        let (path, got) = self.reply(operation, arguments).await?;
        Ok((path, got.value()?))
    }

    /// `operation`'s answer as the API wrote it, to pass on.
    async fn read_raw(
        &self,
        operation: &str,
        arguments: &Map<String, Value>,
    ) -> Result<(String, Box<RawValue>), Failure> {
        let (path, got) = self.reply(operation, arguments).await?;
        Ok((path, got.json()?))
    }

    async fn text(&self, operation: &str, arguments: &Map<String, Value>) -> Result<String, Failure> {
        let (_, got) = self.reply(operation, arguments).await?;
        Ok(got.text()?)
    }

    /// `operation`'s answer, `None` for one naming nothing: 404, or 400 for an id of the wrong form.
    async fn found(&self, operation: &str, arguments: &Map<String, Value>) -> Result<Option<Value>, Failure> {
        let got = self.got(&self.route(operation, arguments)?).await?;
        if matches!(got.status, StatusCode::NOT_FOUND | StatusCode::BAD_REQUEST) {
            return Ok(None);
        }
        if !got.status.is_success() {
            return Err(refused(got));
        }
        Ok(Some(got.value()?))
    }

    /// What `reads` answers, and the height of the one published chain it was read from: the one the answer names (`own`),
    /// or else read again when a block came in between, or a reorg took one back.
    async fn at_one_tip<T, F>(&self, reads: impl Fn() -> F, own: impl Fn(&T) -> Option<u32>) -> Result<(T, u32), Failure>
    where
        F: Future<Output = Result<T, Failure>>,
    {
        let budget = self.budget.load(Relaxed);
        let mut tip = self.tip()?;
        for _ in 0..ROUNDS {
            let answer = reads().await;
            if let Some(height) = answer.as_ref().ok().and_then(&own) {
                return Ok((answer?, height));
            }
            let (revision, height) = mem::replace(&mut tip, self.tip()?);
            if revision == tip.0 {
                return Ok((answer?, height));
            }
            self.budget.store(budget, Relaxed);
        }
        Err(Failure::from(
            "Blocks are coming in faster than this answer can be read, as when the server catches up with the chain: ask again \
             in a moment"
                .to_owned(),
        ))
    }

    /// The published chain's revision and height, from memory (the first call after a block reads one row).
    fn tip(&self) -> Result<(u64, u32), Failure> {
        let tip = self.server.query.sync(|query| query.pin_tip().map(|tip| (tip.revision(), *tip.height())));
        tip.map_err(|error| Failure::from(error.to_string()))
    }

    /// A row point as the API takes it. An integer is a block height: the row holding that block, and as an
    /// exclusive `end` the row after the one holding the block before it, so a range keeps each row its blocks are
    /// in. Anything else is the API's to read.
    async fn point(&self, index: Index, point: Point<'_>, end: bool) -> Result<Value, Failure> {
        let Some(height) = point.height() else {
            return Ok(point.value());
        };
        let row = match (end, height.checked_sub(1)) {
            (false, _) => self.row(index, height).await?,
            (true, Some(last)) => self.row(index, last).await? + 1,
            (true, None) => 0,
        };
        Ok(row.into())
    }

    /// The row of `index` holding block `height`: on an epoch its epoch, on a calendar index the period holding the
    /// block's time; on `height`, and on an entity index, the number itself.
    async fn row(&self, index: Index, height: u32) -> Result<usize, Failure> {
        Ok(match index {
            Index::HalvingEpoch => (height / chain().halving_interval) as usize,
            Index::DifficultyEpoch => (height / chain().difficulty_interval) as usize,
            _ if index.is_date_based() => {
                let time = self.block_time(height).await?;
                index.timestamp_to_index(time).ok_or_else(|| {
                    Failure::from(format!("Block {height}'s time is before the first row of {}", index.name()))
                })?
            }
            _ => height as usize,
        })
    }

    /// Block `height`'s time.
    async fn block_time(&self, height: u32) -> Result<Timestamp, Failure> {
        let arguments = object([
            ("series", "timestamp".into()),
            ("index", "height".into()),
            ("start", height.into()),
            ("limit", 1.into()),
        ]);
        let (_, times) = self.read("get_series", &arguments).await?;
        let time = times["data"][0]
            .as_u64()
            .and_then(|time| u32::try_from(time).ok())
            .ok_or_else(|| fix(format!("Block {height} is past the tip")))?;
        Ok(Timestamp::new(time))
    }
}

impl AppState {
    /// The id `id` answers as now (an earlier id names its current one) and its value type (`Dollars`, `Multiple`).
    pub(super) async fn series_cited(&self, id: &str) -> Result<(String, Option<String>), String> {
        let got = self.get(&format!("/api/series/{}", encode_component(id))).await?;
        let current = got
            .canonical
            .as_deref()
            .and_then(|link| link.strip_prefix("/api/series/"))
            .unwrap_or(id);
        let info: Value = serde_json::from_slice(&got.body).map_err(invalid_json)?;
        Ok((current.to_owned(), info["type"].as_str().map(str::to_owned)))
    }
}
