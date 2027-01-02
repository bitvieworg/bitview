# Auto-generated Bitview Python client
# Do not edit manually

from __future__ import annotations
from dataclasses import dataclass, fields
from functools import cached_property
from importlib import import_module
from typing import TypeVar, Generic, Any, Callable, Dict, Optional, List, Iterator, Literal, TypedDict, Union, Protocol, Tuple, TYPE_CHECKING
from http.client import HTTPException, HTTPSConnection, HTTPConnection
from urllib.parse import quote, urlencode, urlparse
from time import monotonic
from datetime import date, datetime, timedelta, timezone
import gzip
import json
import re
import warnings

if TYPE_CHECKING:
    import pandas as pd  # type: ignore[import-not-found]
    import polars as pl  # type: ignore[import-not-found]

T = TypeVar('T')

# Index of a decade.
Year10 = int
# Index of a year.
Year1 = int
# Proof of work, in the hashes expected to find it.
Work = float
# A mean weight in weight units.
WeightFract = float
# Weight in weight units (WU): non-witness bytes count four and witness bytes one. A block holds
# at most 4,000,000 WU; sums over many blocks use the full 64 bits.
Weight = int
# Index of a week.
Week1 = int
# Index of the output being spent in the previous transaction (coinbase inputs: 4294967295)
Vout = int
# Input index in the spending transaction
Vin = int
# What a block sets in its version to signal for a deployment.
VersionSignal = Union[dict, dict]
# Schema or computation version of a stored vector: when it changes, the data is reset and
# recomputed.
Version = int
# Virtual size in vbytes (weight / 4, rounded up). Max block vsize is ~1,000,000 vB.
VSize = int
# The weight applied to a URPD's age bands: `none` (every satoshi counts once), or an estimate of how
# much each band takes part in the economy at the time: `wakefulness` (Cointime's, the share of the
# band's coin days already consumed; the distribution behind the `*_awake_*` series) or `mobility`
# (Coinflow's, estimated from how often coins of the band's age have been spent; behind `*_mobile_*`).
UrpdWeight = Literal["none", "wakefulness", "mobility"]
# A URPD cohort, by its series' prefix: an age aggregate (`all`, `sth`, `lth`, `age_under_4m`, ...) or an age band (`age_under_1h`, `age_1h_to_1d`, ...).
UrpdCohort = Literal["all", "sth", "lth", "age_under_4m", "age_under_6m", "age_over_4m", "age_over_6m", "age_under_1h", "age_1h_to_1d", "age_1d_to_1w", "age_1w_to_1m", "age_1m_to_2m", "age_2m_to_3m", "age_3m_to_4m", "age_4m_to_5m", "age_5m_to_6m", "age_6m_to_9m", "age_9m_to_1y", "age_1y_to_18m", "age_18m_to_2y", "age_2y_to_3y", "age_3y_to_4y", "age_4y_to_5y", "age_5y_to_6y", "age_6y_to_7y", "age_7y_to_8y", "age_8y_to_10y", "age_10y_to_12y", "age_12y_to_15y", "age_over_15y"]
# Aggregation strategy for URPD buckets.
# Options: raw (no aggregation), lin200/lin500/lin1000 (linear $200/$500/$1000),
# log10/log50/log100/log200/log500/log1000/log2000 (logarithmic, that many buckets per decade).
UrpdAggregation = Literal["raw", "lin200", "lin500", "lin1000", "log10", "log50", "log100", "log200", "log500", "log1000", "log2000"]
# A place an address's public key could be on show that Bitview doesn't look in.
Unchecked = Union[Literal["addresses"], Literal["outputs"], Literal["scripts"], Literal["taproot"], Literal["mempool"], Literal["offchain"]]
# An index within its type (0 for the first P2WPKH address).
TypeIndex = int
# Index of an output with an unrecognized script.
UnknownScriptOutputIndex = TypeIndex
# Index of a P2WSH address.
P2WSHAddressIndex = TypeIndex
# Index of a P2WPKH address.
P2WPKHAddressIndex = TypeIndex
# Index of a P2TR (taproot) address.
P2TRAddressIndex = TypeIndex
# Index of a P2SH address.
P2SHAddressIndex = TypeIndex
# Index of a P2PKH address.
P2PKHAddressIndex = TypeIndex
# Index of a P2PK address with an uncompressed (65-byte) public key.
P2PK65AddressIndex = TypeIndex
# Index of a P2PK address with a compressed (33-byte) public key.
P2PK33AddressIndex = TypeIndex
# Index of a P2MS (bare multisig) output.
P2MSOutputIndex = TypeIndex
# Index of a P2A (pay-to-anchor) address.
P2AAddressIndex = TypeIndex
# Index of an OP_RETURN output.
OpReturnOutputIndex = TypeIndex
# Index of an output with an empty script.
EmptyScriptOutputIndex = TypeIndex
# A transaction ID: its hash.
Txid = str
# A payment of the queue, by its number there or its transaction ID.
NumberOrTxid = Union[int, Txid]
# Raw transaction version: the protocol's 32 bits read unsigned, as Esplora reports them.
# Unlike TxVersion (u8, indexed), this preserves non-standard values
# used in coinbase txs for miner signaling/branding.
TxVersionRaw = int
# Compact indexed transaction-version category. Values 1, 2, and 3 preserve
# those exact signed 32-bit Bitcoin transaction versions; 255 represents every
# other version.
TxVersion = int
# `waiting`: in the mempool. `mined`: in a block of the chain. `replaced`: another payment spent
# the same coins, or those of a payment this one spent from, and took its place in the mempool;
# until that one is in a block, this one can still be mined instead. `dropped`: this server saw it
# leave the mempool with neither a replacement nor a block; it may still wait on other nodes.
# `unknown`: not seen here yet, or no longer remembered.
TxState = Literal["waiting", "mined", "replaced", "dropped", "unknown"]
# Index of a transaction output.
TxOutIndex = int
# Chain-wide transaction index (0 = the genesis coinbase).
TxIndex = int
# Index of a transaction input.
TxInIndex = int
# A BIP352 silent payments tweak, `input_hash·A`: the compressed point a wallet multiplies by
# its scan key for the secret it shares with the transaction.
Tweak = str
# A Unix timestamp, in seconds.
Timestamp = int
# Lookback window for mining statistics.
TimePeriod = Literal["24h", "3d", "1w", "1m", "3m", "6m", "1y", "2y", "3y", "4y", "all"]
# A spend of a Taproot output as BlindBit's light clients test for it: the first 8 bytes of
# `sha256(txid ‖ vout ‖ block hash)`, the txid and the spending block's hash in internal
# byte order, the vout little-endian.
SpentOutputHash = str
# BIP-141 signature-operation cost: legacy and P2SH-redeem sigops count four and witness sigops
# one. Sums over many transactions or blocks use the full 64 bits.
SigOps = int
# The server's version: a release's, `v` and its SemVer (`v0.12.2`; a pre-release,
# `v0.13.0-beta.1`); built from a commit of the repository (`cargo install --git`, next's), that
# commit, short (`a1b2c3d`).
ServerVersion = str
# A series' id, such as `price_close`; `GET /api/series/search` finds them.
SeriesName = str
# Comma-separated list of series names
#
# Deserialization permits at most `bulk_series` names, each exact, and `bulk_name_bytes`
# decoded input string bytes (both in `x-limits` of `/openapi.json`). Array members must all
# be strings and share the byte budget.
SeriesList = str
# Who got what a transaction sent, sats burned in an `OP_RETURN` output aside. `others`: some of it went to an address it
# didn't spend from, which can be its sender's own new one. `itself`: all went back to addresses it spent from. `nobody`:
# there was nothing but the fee
SentTo = Literal["others", "itself", "nobody"]
# A mean duration in seconds.
SecondsFract = float
# A duration in seconds (at most about 136 years).
Seconds = int
# A signed model score; undefined (null) where the model has no calibration yet.
Score = int
# A signed amount in satoshis.
SatsSigned = int
# A mean amount in sats.
SatsFract = float
# An amount in satoshis (100,000,000 to a bitcoin).
Sats = int
# Consecutive transactions kept from the prior block, `[start, count]`: its positions
# `start..start + count`, in order.
RetainedRun = List[int]
# One stretch of the new block in a `MempoolBlockDiff`.
#
# Untagged on the wire so JSON type disambiguates the variants:
# - `Retained(run)` serializes as `[start, count]`: the prior block's transactions
#   `start..start + count` (which the client cached at `since`), kept in order.
# - `New(tx)` serializes as a transaction in its light shape: one that was new or changed since
#   the prior block and takes this position.
MempoolBlockDiffEntry = Union[RetainedRun, "MempoolTxSummary"]
# Transaction locktime. Values below 500,000,000 are interpreted as block heights; values at or above are Unix timestamps.
RawLockTime = int
# A dimensionless ratio: a quotient or share, read as a plain number.
Ratio = float
# Which end of a series' values comes first.
RankingOrder = Literal["highest", "lowest"]
# A range bound: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset).
RangeIndex = Union[int, str, str]
# A mining pool's slug, as written in URLs: `GET /api/v1/mining/pools` lists them.
PoolSlug = Literal["unknown", "blockfills", "ultimuspool", "terrapool", "luxor", "1thash", "cloverpool", "bitfarms", "huobipool", "wayicn", "canoepool", "btctop", "bitcoincom", "175btc", "gbminers", "axbt", "asicminer", "bitminter", "bitcoinrussia", "btcserv", "simplecoinus", "btcguild", "eligius", "ozcoin", "eclipsemc", "maxbtc", "triplemining", "coinlab", "50btc", "ghashio", "stminingcorp", "bitparking", "mmpool", "polmine", "kncminer", "bitalo", "f2pool", "hhtt", "megabigpower", "mtred", "nmcbit", "yourbtcnet", "givemecoins", "braiinspool", "antpool", "multicoinco", "bcpoolio", "cointerra", "kanopool", "solock", "ckpool", "nicehash", "bitclub", "bitcoinaffiliatenetwork", "btcc", "bwpool", "exxbw", "bitsolo", "bitfury", "21inc", "digitalbtc", "8baochi", "mybtccoinpool", "tbdice", "hashpool", "nexious", "bravomining", "hotpool", "okexpool", "bcmonster", "1hash", "bixin", "tatmaspool", "viabtc", "connectbtc", "batpool", "waterhole", "dcexploration", "dcex", "btpool", "58coin", "bitcoinindia", "shawnp0wers", "phashio", "rigpool", "haozhuzhu", "7pool", "miningkings", "hashbx", "dpool", "rawpool", "haominer", "helix", "bitcoinukraine", "poolin", "secretsuperstar", "tigerpoolnet", "sigmapoolcom", "okpooltop", "hummerpool", "tangpool", "bytepool", "spiderpool", "novablock", "miningcity", "binancepool", "minerium", "lubiancom", "okkong", "aaopool", "emcdpool", "foundryusa", "sbicrypto", "arkpool", "purebtccom", "marapool", "kucoinpool", "entrustcharitypool", "okminer", "titan", "pegapool", "btcnuggets", "cloudhashing", "digitalxmintsy", "telco214", "btcpoolparty", "multipool", "transactioncoinmining", "btcdig", "trickysbtcpool", "btcmp", "eobot", "unomp", "patels", "gogreenlight", "bitcoinindiapool", "ekanembtc", "canoe", "tiger", "1m1x", "zulupool", "secpool", "ocean", "whitepool", "wiz", "wk057", "futurebitapollosolo", "carbonnegative", "portlandhodl", "phoenix", "neopool", "maxipool", "bitfufupool", "gdpool", "miningdutch", "publicpool", "miningsquared", "innopolistech", "btclab", "parasite", "redrockpool", "est3lar", "braiinssolo", "solopoolcom", "noderunners", "dmnd", "trustpool", "2miners"]
# A step of Stack's smart plan: 0 waiting, 1 on the floors, 2 all in, 3 keep buying; undefined
# (null) before the plan has its inputs.
PlanStep = int
# A percentage: a ratio times 100.
Percent = float
# Events per second.
PerSecond = float
# A fraction per day.
PerDay = float
# The 32-byte script hash of a P2WSH output.
P2WSHBytes = str
# The 20-byte public key hash of a P2WPKH output.
P2WPKHBytes = str
# The 32-byte output key of a P2TR output.
P2TRBytes = str
# The 20-byte script hash of a P2SH output.
P2SHBytes = str
# The 20-byte public key hash of a P2PKH output.
P2PKHBytes = str
# An uncompressed (65-byte) public key.
P2PK65Bytes = str
# A compressed (33-byte) public key.
P2PK33Bytes = str
# The 2-byte witness program of a P2A (pay-to-anchor) output.
P2ABytes = str
# Output type names used by Esplora and mempool.space.
OutputTypeNormalized = Literal["p2pk", "p2pkh", "multisig", "p2sh", "op_return", "v0_p2wpkh", "v0_p2wsh", "v1_p2tr", "anchor", "empty", "unknown"]
# An output's script type (P2PKH, P2WPKH, P2SH, P2TR…).
OutputType = Literal["p2pk65", "p2pk33", "p2pkh", "p2ms", "p2sh", "op_return", "p2wpkh", "p2wsh", "p2tr", "p2a", "empty_script", "unknown_script"]
# Protocol or format detected in an OP_RETURN output.
OpReturnKind = Literal["runes", "witness_commitment", "veriblock", "omni", "stacks", "blockstack", "colu", "open_assets", "komodo", "coinspark", "poet", "docproof", "factom", "eternity_wall", "bitproof", "ascribe", "stampery", "bip47", "bare_hash", "text", "empty", "unknown"]
# A number of things that fits 31 bits; undefined (null) where it doesn't apply yet, such as
# a count over a history that hasn't started.
NullableCount = int
# A multiple: one value over another of its kind, 1 at parity (MVRV, SOPR, a price over its
# average).
Multiple = float
# A Pendulum mood: 0 Optimism, 1 Calm, 2 Anxiety, 3 Hope, 4 Doubt, 5 Worry, 6 Relief, 7 Apathy,
# 8 Fear; undefined (null) before the Pendulum has its inputs.
Mood = int
# Index of a half-year (6 months).
Month6 = int
# Index of a quarter (3 months).
Month3 = int
# Index of a month.
Month1 = int
# Index of a 30-minute period.
Minute30 = int
# Index of a 10-minute period.
Minute10 = int
# A merkle tree node: a double-SHA256 hash, hex-encoded in Bitcoin's display byte order.
MerkleNode = str
# Who changed, and to what: two rows of the same length. The first has their numbers, each as the step from the one
# before, the second what is now true of each.
MempoolQueueChanges = List[List[int]]
# A projected mempool block's position, as `/api/v1/fees/mempool-blocks` lists them: 0 is the
# next block.
MempoolBlockIndex = int
# Content hash of a projected mempool block, including its statistics and complete
# transaction bodies. Opaque token, distinct from HTTP ETag formatting: pass back to
# `GET /api/mempool-blocks/{index}/diff/{since}` to follow changes.
# A decimal string, since JavaScript numbers can't hold every 64-bit value.
MempoolBlockHash = str
# Whether a series is what was asked for.
Match = Union[Literal["full"], Literal["closest"]]
LogLevel = Literal["error", "warn", "info", "debug", "trace"]
# Maximum number of results to return; each parameter states what omitting it means.
Limit = int
# A JSON Schema type: what a series' values are on the wire.
JsonType = Literal["null", "boolean", "integer", "number", "string", "array", "object"]
# Aggregation dimension for querying series. Includes time-based (date, week, month, year), block-based (height, tx_index), and address/output type indexes.
Index = Literal["minute10", "minute30", "hour1", "hour4", "hour12", "day1", "day3", "week1", "month1", "month3", "month6", "year1", "year10", "halving_epoch", "difficulty_epoch", "height", "tx_index", "txin_index", "txout_index", "empty_script_output_index", "op_return_output_index", "p2a_address_index", "p2ms_output_index", "p2pk33_address_index", "p2pk65_address_index", "p2pkh_address_index", "p2sh_address_index", "p2tr_address_index", "p2wpkh_address_index", "p2wsh_address_index", "unknown_script_output_index"]
# Index of a 4-hour period.
Hour4 = int
# Index of a 12-hour period.
Hour12 = int
# Index of an hour.
Hour1 = int
# Which of an address's payments come first.
HistoryOrder = Literal["newest", "oldest"]
# Bytes as lowercase hexadecimal text, two characters a byte.
Hex = str
# A block height: how many blocks came before it.
Height = int
# A block found: its height; 1 if it took more than half of block 1, else 0; and how many payments it took that never
# waited here.
MempoolQueueFound = List[Union[Height, int]]
# A difficulty adjustment, written as an array (as mempool.space does): `[timestamp, height, difficulty, adjustment]`.
DifficultyAdjustmentEntry = List[Union[Timestamp, Height, float]]
# The server's health: `healthy` whenever it answers.
HealthStatus = Literal["healthy"]
# Hashes per second.
Hashrate = float
# Satoshis per PH/s of hash rate per day.
HashValue = float
# US dollars per PH/s of hash rate per day.
HashPrice = float
# Index of a subsidy halving epoch on the active chain.
HalvingEpoch = int
# How the answer is written: `json` (the default) or `csv`.
Format = Literal["json", "csv"]
# A floating-point value without a specific unit.
Float = float
# Yes or no: 1 yes, 0 no; undefined (null) where the question doesn't apply yet.
Flag = int
# A fee rate in satoshis per virtual byte (sat/vB).
FeeRate = float
# Fee rates in sat/vB by the number of blocks a payment can wait: 1 to 25, 144, 504 and 1008 (`/api/fee-estimates`)
FeeEstimates = dict[str, FeeRate]
# Why an address's public key is on show, in the order the reasons are tried.
ExposedBy = Union[Literal["type"], Literal["spent"], Literal["pending"], Literal["sibling"]]
# A number of things expected from chance: a sum of probabilities.
ExpectedCount = float
# Always empty: prices are quoted in USD only.
ExchangeRates = dict
# Error category, following the HTTP status: `invalid_request` (4xx other than 404),
# `not_found` (404), `unavailable` (503; `Retry-After` when transient), `timeout` (504), `internal`
# (other 5xx).
ErrorType = Literal["invalid_request", "not_found", "unavailable", "timeout", "internal"]
ErrorCode = Literal["not_found", "invalid_address", "invalid_network", "unsupported_type", "no_series", "series_unsupported_index", "weight_exceeded", "too_many_utxos", "limit_exceeded", "unknown_after_txid", "unknown_address", "unknown_txid", "unknown_pool", "out_of_range", "unindexable_date", "no_data", "series_not_found", "series_retired", "mempool_not_available", "state_updating", "internal_error", "bad_request", "overloaded", "timeout", "method_not_allowed"]
# An amount in US dollars.
Dollars = float
# Open, high, low and close prices in US dollars per bitcoin: [open, high, low, close].
OHLCDollars = List[Dollars]
# US dollars multiplied by days, per bitcoin: coin days valued at the spot price, per
# bitcoin of supply.
DollarDaysPerCoin = float
# US dollars multiplied by blocks: coinblocks valued at the spot price.
DollarBlocks = float
# Index of a difficulty epoch on the active chain.
DifficultyEpoch = int
# Proof-of-work difficulty.
Difficulty = float
# A duration in days.
Days = float
# Which of a day's values are compared.
DayValue = Union[Literal["first_block"], Literal["last_block"], Literal["high"], Literal["low"], Literal["total"], Literal["whole_day"], Literal["high_and_low"]]
# What a transaction is, the first of these that fits. `token`: one of its `OP_RETURN` outputs is
# Runes, Omni, Open Assets, Colu or CoinSpark. `inscription`: it carries an Ordinals inscription.
# `op_return`: it has an `OP_RETURN` output of another protocol. `plain`: none of these, as
# `plain_tx_count` counts them.
# Planned for January 2027: `inscription` splits into `inscription_token` (an inscription that is
# text with the keys `p` and `tick`, as BRC-20's are) and `inscription_other`, and `inscription`
# goes away.
DayTxKind = Literal["token", "inscription", "op_return", "plain"]
# Index of a 3-day period.
Day3 = int
# Index of a day.
Day1 = int
# Calendar date in YYYY-MM-DD format.
Date = str
# One series' answer among several, in the order asked: the last time, or why there is none.
LastTimeItem = Union["SeriesLastTime", "SeriesItemError"]
# A confirmed point of the chain: a block height (`840000`) or a UTC calendar day (`YYYY-MM-DD`).
HeightOrDate = Union[Height, Date]
# A quote currency prices are served in: USD only.
Currency = Literal["USD"]
# Position of a transaction inside a `CpfpCluster.txs` array. Cluster-local,
# has no meaning outside the enclosing cluster.
CpfpClusterTxIndex = int
# A transaction's CPFP (Child Pays For Parent) answer, in mempool.space's shapes, told apart by
# their fields (untagged on the wire): a mempool transaction's package, a confirmed transaction's
# package among its block's transactions, or `{"ancestors":[]}` for an unknown transaction or a
# confirmed one without relatives in its block.
Cpfp = Union["CpfpInfo", "ConfirmedCpfp", "EmptyCpfp"]
# A change in a number of things.
CountSigned = int
# A mean number of things.
CountFract = float
# A number of things that fits 32 bits, such as outputs per block.
Count32 = int
# A number of things.
Count = int
# Up to the first 100 bytes of a coinbase transaction's first-input
# `scriptSig`. Bytes are preserved for storage and exposed as a string by
# mapping each byte to the same-valued Unicode code point. Pool attribution
# may search this raw value, but the value itself is not a normalized pool
# label.
#
# Stored as a fixed 101-byte record (1 byte length + 100 bytes data).
# Uses `[u8; 101]` internally so that `size_of::<CoinbaseTag>()` matches
# the serialized `Bytes::Array` size (vecdb requires this for alignment).
#
# Bitcoin consensus limits coinbase scriptSig to 2-100 bytes.
CoinbaseTag = str
# Bitcoin multiplied by the days it was held.
CoinDays = float
# Bitcoin multiplied by the blocks it was held.
CoinBlocks = float
# How far the node got with a chain (bitcoind's `getchaintips` statuses).
ChainTipStatus = Union[Literal["invalid"], Literal["headers-only"], Literal["valid-headers"], Literal["valid-fork"], Literal["active"], Literal["unknown"]]
# A mean size in bytes.
BytesFract = float
# A size in bytes.
Bytes = int
# Yes or no.
Boolean = bool
# Position of a transaction within a single block (0 = coinbase).
# Distinct from `TxIndex`, which is the chain-wide global tx index.
BlockTxIndex = int
# How far the node validated a fork (bitcoind's `getchaintips` statuses for the forks it holds
# as valid).
BlockOrphanStatus = Union[Literal["valid-headers"], Literal["valid-fork"]]
# Double-SHA256 block-header hash, serialized in Bitcoin's conventional
# hexadecimal byte order.
BlockHash = str
# Mempool v1 uses the JSON string `"null"` for an absent score.
AuditScoreResponse = Union["AuditScore", str]
# Which of a block's two filters.
BlindbitFilterKind = Union[Literal["new-utxos"], Literal["spent"]]
# An amount in bitcoin, as a decimal number (1 BTC = 100,000,000 satoshis).
Bitcoin = float
# An address type: P2PK counts its 33- and 65-byte keys together.
AddressTypeId = Literal["p2pk", "p2pkh", "p2sh", "p2wpkh", "p2wsh", "p2tr"]
# The output type of an address: any output type but `p2ms`, `op_return`, `empty_script` and `unknown_script`.
AddressOutputType = Literal["p2pk65", "p2pk33", "p2pkh", "p2sh", "p2wpkh", "p2wsh", "p2tr", "p2a"]
# Bitcoin address, or the hex public key of a P2PK output.
Address = str
# How a series' values combine over time.
Accumulation = Union[Literal["flow"], Literal["level"], Literal["cumulative"]]
TreeNode = Union[dict[str, "TreeNode"], "SeriesLeafWithSchema"]
class Deployment(TypedDict):
    """
    A soft-fork deployment that miners signalled for in block versions, with the parameters its
    deployment published.

    Attributes:
        id: Its deployment name: Bitcoin Core's where Core deployed it, else its BIP's.
        name: What it changed, with its BIPs.
        signal: What a block sets in its version to signal for it.
        window: The blocks a count covers: for a version number, the `window` blocks before each block; for a bit, each run of `window` blocks from a height that is a multiple of `window`.
        threshold: The signalling blocks in a window that lock it in (for a version number: that activate it by rejecting blocks of a lower version).
        start_time: Median time past, in Unix seconds, from which signalling counts; null for a version number.
        timeout: Median time past, in Unix seconds, after which it fails if not locked in; null when it has none.
        activation_height: The first height its rules applied at, as its deployment or Bitcoin Core publishes it; null where none does.
        source: Where each value comes from.
    """
    id: str
    name: str
    signal: VersionSignal
    window: int
    threshold: int
    start_time: Optional[int]
    timeout: Optional[int]
    activation_height: Optional[int]
    source: str

class MempoolPosition(TypedDict):
    """
    Where a waiting transaction stands in the mempool's line, the order the projected blocks take
    it in: exact in the projected blocks, by rank only past them. Transactions that pay for one
    another (CPFP) and are mined together hold one place: what is ahead of one is ahead of them all.

    Attributes:
        block: Its projected block, 0 the next one, as `/api/v1/fees/mempool-blocks` lists them. That list's last entry can hold more than a block: the count goes on through it, one more for each block's worth of room ahead there, so it is an estimate from that entry on.
        vsize_ahead: Room taken ahead of it, from the front of the line (vbytes)
        count_ahead: Number of transactions ahead of it
    """
    block: int
    vsize_ahead: VSize
    count_ahead: int

class RankedRow(TypedDict):
    """
    A row and its place among those ranked.

    Attributes:
        rank: 1 for the first. Rows of the same value share the rank of the first of them.
        row: Which row: a block's height, a period's first day, or its number.
        time: A block's time, or an epoch's first block's, UTC, as its miner wrote it; `null` where `row` is a date or a time, or a transaction.
        txid: The transaction behind the row: the row itself where rows are transactions, or, for a block's highest or lowest of something each transaction has (`tx_fee_max` of `tx_fee`), the block's first with that value, the coinbase only if no other has it. `null` for any other row, and for a fee of 0 in a block that has its coinbase alone.
    """
    rank: int
    row: Any
    time: Optional[str]
    value: float
    txid: Optional[Txid]

class MempoolQueuePayment(TypedDict):
    """
    A payment of a version of the queue: its number and its ID. Returned by `GET /api/mempool/queue/{version}/{payment}`.
    """
    number: int
    txid: Txid

class TxReplacement(TypedDict):
    """
    What took a payment's place, and where that one stands.
    """
    txid: Txid
    state: TxState

class OutPoint(TypedDict):
    """
    The output a transaction input spends: its transaction index and output position, written as
    `{"tx_index": N, "vout": M}` (coinbase inputs: `{"tx_index": 4294967295, "vout": 4294967295}`).
    """
    tx_index: TxIndex
    vout: Vout

class TxAudit(TypedDict):
    seen: bool
    expected: bool
    added: bool
    prioritized: bool
    conflict: bool
    accelerated: bool

class PoolHashrateEntry(TypedDict):
    """
    Attributes:
        timestamp: Unix timestamp
        avgHashrate: Average hashrate (H/s)
        share: Pool's share of total network hashrate (0.0 - 1.0)
    """
    timestamp: Timestamp
    avgHashrate: int
    share: float
    poolName: str

class HashrateEntry(TypedDict):
    """
    Attributes:
        timestamp: End of the day the hashrate covers (Unix timestamp), as mempool.space stamps it
        avgHashrate: Average hashrate (H/s)
    """
    timestamp: Timestamp
    avgHashrate: int

class Served(TypedDict):
    """
    The answers the server gave since it started, counted in its memory alone. Between two readings with the same
    `started_at`, the difference is what it answered meanwhile.

    Attributes:
        answers: Answers to requests of any kind, pages and errors included. Of an assistant's calls through `/mcp`, the requests they make are counted, not the calls.
        failed: Those of them that failed, with a status of 500 or more
    """
    answers: int
    failed: int

class PaginatedSeries(TypedDict):
    """
    A paginated list of available series names (up to 1,000 per page)

    Attributes:
        current_page: Current page number (0-indexed)
        max_page: Maximum valid page index (0-indexed)
    """
    current_page: int
    max_page: int
    total_count: int
    per_page: int
    has_more: bool
    series: List[SeriesName]

class SeriesCount(TypedDict):
    """
    Attributes:
        distinct: Number of series: each current id once, earlier ids (aliases) left out
        total: Total number of series-index combinations across all timeframes
        lazy: Number of lazy (computed on-the-fly) series-index combinations
        stored: Number of series-index combinations with a table of their own on disk; the others are computed when read
    """
    distinct: int
    total: int
    lazy: int
    stored: int

class DetailedSeriesCount(TypedDict):
    """
    How many series there are, in all and by group.

    Attributes:
        distinct: Number of series: each current id once, earlier ids (aliases) left out
        total: Total number of series-index combinations across all timeframes
        lazy: Number of lazy (computed on-the-fly) series-index combinations
        stored: Number of series-index combinations with a table of their own on disk; the others are computed when read
        by_db: The same by group, the catalog's top level. A series several groups list counts as distinct in the first alone, so the groups' `distinct` add up to the total's
    """
    distinct: int
    total: int
    lazy: int
    stored: int
    by_db: dict[str, SeriesCount]

class _TxBumpRequired(TypedDict):
    least: Sats

class TxBump(_TxBumpRequired, total=False):
    """
    What a new version of a waiting payment would have to pay, in all (sats, not a rate), spending
    the same coins and as big as this one, give or take what signing anew changes (2% allowed for it).

    Attributes:
        least: The least this server's node would take it for in place of this one (sats): more than this one and every payment that spends from it pay together, since all of them go. Other nodes can ask for more.
        next_block: What would put it three tenths of a block from the front of the line as the mempool stands now (sats). That is no promise of the next block: of the payments that stood that far forward, about 7 in 10 got it, since dearer ones keep coming until it is found. It pays for parents that wait and pay too little, and is never under `least`. Null when it is that far forward already.
    """
    next_block: Optional[Sats]

class _MempoolTxSummaryRequired(TypedDict):
    txid: Txid
    fee: Sats
    vsize: VSize
    value: Sats

class MempoolTxSummary(_MempoolTxSummaryRequired, total=False):
    """
    An unconfirmed transaction in esplora's light shape, as `/api/mempool/recent` and the projected
    mempool blocks list them: the whole body is at `GET /api/tx/{txid}`.

    Attributes:
        fee: Transaction fee (sats)
        vsize: Virtual size (vbytes)
        value: Total value (sats): of the inputs (outputs plus `fee`) in `/api/mempool/recent`, of the outputs in projected mempool blocks, as mempool.space lists each
        value_returned: The part of `value` (sats) that goes back to an address the transaction was spent from: most likely change, or somebody paying themselves. Change sent to a fresh address can't be told apart and counts as sent. Scripts are compared, so an output without an address counts too. In projected mempool blocks only, and left out while an output the transaction spends isn't known yet
    """
    value_returned: Optional[Sats]

class MempoolQueueBlock(TypedDict, total=False):
    """
    What is new in one of the next blocks: a column a fact, a value a payment. Then the people who signed, one after
    another over all these payments, and a value for each who is new.

    Attributes:
        vsize: Weight over 4, rounded up.
        fee: Sats.
        rate: Sats for 1,000 vB, where the payment is packed by another rate than its own fee over its size, as one that spends from it pays for both. 0 where it isn't.
        more: Behind the seventh block: how many more payments than one are in the pile.
        sent_least: The sats it sends to others at least. What goes back to an address it spends from doesn't count; and where at most a hundredth of all does and several addresses get something, the largest share doesn't either, as it may be change.
        all_to_one_address: 1 where one address gets all that doesn't go back, else 0.
        first_seen: The minute this server's node first saw it (Unix time over 60), each as the step from the one before.
        kind: The kind of address most of its coins come from, by number: 0 `1…`, 1 `3…`, 2 `bc1q…`, 3 a long `bc1q…`, 4 `bc1p…`, 5 none of these, 6 keys without an address.
        tx_kind: What the payment is, by number, the first of these that fits: 5 a token, as one of its `OP_RETURN` outputs is Runes, Omni, Open Assets, Colu or CoinSpark; 6 a token written as an inscription, as BRC-20's are, if any of its inscriptions is one; or else its first inscription, whose sender declares it 7 a picture, 8 text, 9 sound, 10 video, or 11 anything else, a page, a script, an unknown or a broken type; 4 other data in an `OP_RETURN` output; 3 a CoinJoin by its looks; 2 a consolidation, at least five times as many inputs as outputs; 1 a batch payout, the reverse; 0 none of these. An inscription or a CoinJoin isn't seen before the coins it spends are known. The type is what the sender declares, not what the inscription holds, and whether a token's own ledger accepts the payment isn't known here. Once it's in a block, `GET /api/txs/day/{date}` and the series go by the same rules, but neither tells one inscription from another, and the series count an inscription, an `OP_RETURN`, a consolidation or a batch payout whatever else the payment is.
        taproot_key_only: 1 where somebody signed and all did by their address's Taproot key alone, no script told.
        look: The last hex digit of its ID, all in one text.
        signers: How many people signed it.
        who: Each who signed: 0 somebody new, who gets the next number; 1 the same as the one before, in the block before too; else their number and 2. The numbers are those from before this step.
        face: Of each somebody new, the last four hex digits of what their key's own address carries: its hash, or the key itself in a Taproot one. Of the first who signs for a script's address (`3…` or a long `bc1q…`), those of that address's hash instead. All in one text.
        age: How old the oldest address is that they signed for at the payment they stand at: 0 in no block yet, then 1 for the last 6 blocks, 2 for 144, 3 for 4,320, 4 for 52,560, 5 for 262,800, 6 before. 4 for keys without an address. 7 if it can't be read: `coins` may be too few then.
        coins: How many coins those addresses still hold once all that waits is through: 0 none, 1 up to 9, 2 up to 99, 3 more. An address counts for one person: the first who signed for it at the newest payment it pays for, if they stand there.
    """
    vsize: List[VSize]
    fee: List[Sats]
    rate: List[int]
    more: List[int]
    sent_least: List[Sats]
    all_to_one_address: List[int]
    first_seen: List[int]
    kind: List[int]
    tx_kind: List[int]
    taproot_key_only: List[int]
    look: str
    signers: List[int]
    who: List[int]
    face: str
    age: List[int]
    coins: List[int]

class MempoolInfo(TypedDict):
    """
    Mempool statistics with incrementally maintained fee histogram.

    Attributes:
        count: Number of transactions in the mempool
        vsize: Total virtual size of all transactions in the mempool (vbytes), sigop-adjusted as Bitcoin Core's `getmempoolinfo` `bytes` and every fee rate measure it
        total_fee: Total fees of all transactions in the mempool (satoshis)
        fee_histogram: Fee histogram as Esplora bins it: `[[fee_rate, vsize], ...]` by descending fee rate, each entry the vsize of the transactions paying from its fee rate up to the previous entry's, a bin closing at the first fee rate change past 50,000 vB
    """
    count: int
    vsize: VSize
    total_fee: Sats
    fee_histogram: List[List[float]]

class DayTxSpend(TypedDict):
    """
    What a transaction spends of another

    Attributes:
        tx_index: The other's number
        value: Sats spent of its outputs
    """
    tx_index: TxIndex
    value: Sats

class CpfpEntry(TypedDict):
    """
    A transaction in a CPFP relationship.
    """
    txid: Txid
    weight: Weight
    fee: Sats

class EmptyCpfp(TypedDict):
    """
    CPFP of a transaction without known relatives: `{"ancestors":[]}`.

    Attributes:
        ancestors: Always empty.
    """
    ancestors: List[CpfpEntry]

class BlockTxSummary(TypedDict):
    """
    One transaction of a block in mempool.space's block summary shape.

    Attributes:
        fee: Fee in sats, the coinbase 0
        vsize: Weight / 4, unrounded
        value: Sum of its outputs, in sats
        rate: Effective feerate in sat/vB, unrounded: fee * 4 / weight, or that of its chunk when relatives in the block change it
        flags: mempool.space's transaction flag bits (its `TransactionFlags`)
    """
    txid: Txid
    fee: Sats
    vsize: float
    value: Sats
    rate: float
    flags: int

class BlockTemplateTransaction(TypedDict):
    """
    One transaction of a [`BlockTemplate`].

    Attributes:
        data: The transaction serialized with its witness, as hex.
        hash: The witness transaction id.
        depends: The 1-based positions in `transactions` of the ones it spends.
        fee: Its fee (sats).
        sigops: Its signature-operation cost.
    """
    data: str
    txid: Txid
    hash: str
    depends: List[int]
    fee: Sats
    sigops: SigOps
    weight: Weight

class AddressMempoolStats(TypedDict):
    """
    Address statistics in the mempool (unconfirmed transactions only), in mempool.space's format.

    Attributes:
        balance_delta: Net pending (unconfirmed) balance change in satoshis; negative when pending spends exceed receipts
        funded_txo_count: Number of unconfirmed transaction outputs funding this address
        funded_txo_sum: Total amount in satoshis being received in unconfirmed transactions
        spent_txo_count: Number of unconfirmed transaction inputs spending from this address
        spent_txo_sum: Total amount in satoshis being spent in unconfirmed transactions
        tx_count: Number of unconfirmed transactions involving this address
    """
    balance_delta: SatsSigned
    funded_txo_count: int
    funded_txo_sum: Sats
    spent_txo_count: int
    spent_txo_sum: Sats
    tx_count: int

class RecommendedFees(TypedDict):
    """
    Recommended fee rates in whole sat/vB (`/api/v1/fees/recommended`)

    Attributes:
        fastestFee: Fee rate for fastest confirmation (next block)
        halfHourFee: Fee rate for confirmation within ~30 minutes (second projected block)
        hourFee: Worked out from the middle rates of the next three projected blocks, lower when they aren't full: often enough for a block within the hour, no promise of it
        economyFee: Smoothed, fullness-adjusted third-block fee estimate, bounded by `minimumFee` and twice it; `minimumFee` when no third projected block exists
        minimumFee: The node's current mempool minimum fee rate, rounded up to a whole sat/vB (at least 1)
    """
    fastestFee: int
    halfHourFee: int
    hourFee: int
    economyFee: int
    minimumFee: int

class PoolStats(TypedDict):
    """
    Mining pool with block statistics for a time period

    Attributes:
        poolId: One-based pool ID, matching mempool.space's `id`
        link: Pool website URL
        rank: Pool ranking by block count (1 = most blocks)
        emptyBlocks: Number of empty (coinbase-only) blocks mined in the time period
        slug: URL-friendly pool identifier
        avgMatchRate: Mean match rate (percent) of the pool's blocks in the period that this server holds an audit of; null when it holds none. Blocks without one are left out: audits start when the server first ran with them, so a period reaching further back averages only the audited part.
        avgFeeDelta: Mean of `(fees - expectedFees) / expectedFees` over the same audited blocks (those expecting fees), a decimal string as mempool.space writes it; null when there are none.
        auditedBlocks: How many of the pool's blocks in the period this server holds an audit of. Not in mempool.space's answer, nor are the count and the two sums over them.
        auditedBlocksMissingTxs: How many of the audited blocks left out at least one payment expected in them: `missingTxs` in a block's audit. It is what one server saw, as the pool may never have received that payment.
        auditedFees: What the audited blocks held in fees, in sats. Set against `auditedExpectedFees` it says what share of the money was missed; `avgFeeDelta` counts a block with few fees as much as one with many.
        auditedExpectedFees: What this server's node expected the audited blocks to hold in fees when each was found, in sats
        poolUniqueId: Zero-based pool ID, matching mempool.space's `unique_id`
        share: Pool's share of total blocks (0.0 - 1.0)
    """
    poolId: int
    name: str
    link: str
    blockCount: int
    rank: int
    emptyBlocks: int
    slug: PoolSlug
    avgMatchRate: Optional[float]
    avgFeeDelta: Optional[str]
    auditedBlocks: int
    auditedBlocksMissingTxs: int
    auditedFees: Sats
    auditedExpectedFees: Sats
    poolUniqueId: int
    share: float

class PoolsSummary(TypedDict):
    """
    Attributes:
        pools: List of pools sorted by block count descending
        blockCount: Total blocks in the time period
        lastEstimatedHashrate: Estimated network hashrate over the last 24 hours (H/s)
        lastEstimatedHashrate3d: Estimated network hashrate over last 3 days (H/s)
        lastEstimatedHashrate1w: Estimated network hashrate over last 1 week (H/s)
    """
    pools: List[PoolStats]
    blockCount: int
    lastEstimatedHashrate: int
    lastEstimatedHashrate3d: int
    lastEstimatedHashrate1w: int

class BlockPool(TypedDict):
    """
    Attributes:
        id: Zero-based pool ID, matching mempool.space's `unique_id`: no change of name moves it
        name: The name the pool went by on the block's day (mempool.space gives today's): match on `id`
        slug: URL-friendly pool identifier
        blockNumber: This block's ordinal among blocks attributed to this pool
        minerNames: Miner name tags found in coinbase scriptsig
    """
    id: int
    name: str
    slug: PoolSlug
    blockNumber: int
    minerNames: Optional[List[str]]

# Pool's share of total blocks for different time periods
PoolBlockShares = TypedDict("PoolBlockShares", {"all": float, "24h": float, "1w": float})

# Block counts for different time periods
PoolBlockCounts = TypedDict("PoolBlockCounts", {"all": int, "24h": int, "1w": int})

class OracleOutputs(TypedDict):
    """
    A block's outputs as the oracle's filter judged them: each skipped one under the first rule
    that skips it, in the filter's order, and the payments it kept. They add up to the block's
    outputs.

    Attributes:
        coinbase: The coinbase's: new coins, not payments.
        fan_out: Those of transactions with more outputs than the fan-out cap (250; 100 before height 630,000): batch payouts.
        op_return: Those of transactions carrying an OP_RETURN output: data, not payments.
        taproot: Taproot outputs: mostly protocol traffic.
        dust: Under 1,000 sats.
        round_btc: Round amounts in bitcoin (within 0.1% of 1, 2, 3, 5 or 6 times a power of ten sats).
        payments: The rest: the payments it counted.
    """
    coinbase: int
    fan_out: int
    op_return: int
    taproot: int
    dust: int
    round_btc: int
    payments: int

class OracleFit(TypedDict):
    """
    Scores over a run of bins.

    Attributes:
        first_bin: The first bin scored.
        scores: Each bin's score, from `first_bin` on, unitless.
    """
    first_bin: int
    scores: List[float]

class OracleAmount(TypedDict):
    """
    One of the stencil's round-dollar amounts.

    Attributes:
        dollars: The amount, in dollars.
        offset: Its bin minus $100's: `round(log10(dollars / 100) * 200)`.
    """
    dollars: int
    offset: int

class LogLine(TypedDict):
    """
    One line of the server's log.

    Attributes:
        seq: Its place in this process's log, from 0 with no gaps.
        unix_ms: When it was logged, in Unix milliseconds.
        text: What the log files show after the level: a request's status, method, path and duration, or a message and its fields.
    """
    seq: int
    unix_ms: int
    level: LogLevel
    text: str

class Logs(TypedDict):
    """
    The server's last log lines, oldest first.

    Attributes:
        started_unix_ms: When this server process began its log, in Unix milliseconds: another than the last answer's is another process, this server restarted or another server.
        next: Where this answer ends: sent back as `after`, the lines since. `{started_unix_ms}-{seq}`, the process and the `seq` of the next line it will log; to pass back as it is, not to read.
    """
    started_unix_ms: int
    lines: List[LogLine]
    next: str

class LandingMinutes(TypedDict):
    """
    Minutes from now until a waiting payment is in a block.

    Attributes:
        early: The earliest that is likely: 0 when the next block can take it
        late: The latest that is likely: one in ten comes later, or never
        likely: The middle: about as likely sooner as later, but more often later at the lowest rates
    """
    early: int
    late: int
    likely: int

class UnfinishedRow(TypedDict):
    """
    A row whose period isn't over: its values can still change, and a total is not to be compared with a whole period's.

    Attributes:
        row: What names the row.
        until: The time of the last block counted in it, UTC.
        height: The height of that block.
    """
    row: Any
    until: str
    height: Height

class _SeriesTableRequired(TypedDict):
    columns: List[str]
    rows: List[List[Any]]
    unit: dict[str, str]
    unfinished: Optional[UnfinishedRow]

class SeriesTable(_SeriesTableRequired, total=False):
    """
    JSON response of `GET /api/series/{series}/{index}/table`: rows that can be read alone.

    Attributes:
        columns: The name of each cell of a row: what names the row (`date`, `time`, `height`, `epoch`, or the index's own name), its `time` beside a height or an epoch, then each series as it was asked, but for `date`, `timestamp` or the row's own number, which are there already.
        rows: One row per period, epoch, block or entity, oldest first, its cells in the order of `columns`. `null` is no value.
        unit: What each column holds, by its name: how long a row is; what the values measure, over which blocks, and how a period's blocks make one.
        unfinished: The last row, when its period isn't over: its values can still change, and a total is not to be compared with a whole period's. `null` when no row is a period still running.
        note: How far off exchanges' prices the columns made with Bitview's own price can be, and where they have no price yet. Or, with no rows, that the range starts after the latest block. Absent when none applies.
    """
    note: Optional[str]

class SeriesRanking(TypedDict):
    """
    JSON response of `GET /api/series/{series}/{index}/ranking`: a series' highest or lowest rows.

    Attributes:
        unit: What a value measures, and how a period's blocks make one.
        ranked: How many rows were ranked: those with a value.
        rows: The first of them, the earlier first where values are the same.
        at: The row asked for with `at`; `null` without it.
        unfinished: The last row ranked, when its period isn't over: its next block can change its value. `null` when none is.
        note: How far off exchanges' prices a series made with Bitview's own price can be, and where it has no price yet; `null` when neither applies.
    """
    series: SeriesName
    index: Index
    order: RankingOrder
    unit: str
    ranked: int
    rows: List[RankedRow]
    at: Optional[RankedRow]
    unfinished: Optional[UnfinishedRow]
    note: Optional[str]

class LatestValue(TypedDict):
    """
    A series and its newest value.

    Attributes:
        match: `full` when its name, its id or one sentence about it says every word of the question; `closest` when none does, or the question has a date or a "not": it may not be what was meant.
        met: How much of the question the series says, 0 to 1, a rare word counting for more than a common one.
        summary: What the series is, the first paragraph of its description; `null` when it has none.
        value: As `GET /api/series/{series}/{index}/latest` writes it; `null` where the series has no value at that block.
        unit: What the value measures; `null` when undocumented.
        index: The kind of row the value is read at: a block (`height`) where the series has one, else a day (`day1`), else the first index it is served at.
        row: Which row: a block's height, a period's first day, or its number; `null` when that index has no row yet.
        unfinished: The row again when its period isn't over: its value can still change. `null` when only a reorganization can change it.
    """
    id: SeriesName
    match: Match
    met: float
    summary: Optional[str]
    value: Any
    unit: Optional[str]
    index: Index
    row: Any
    unfinished: Optional[UnfinishedRow]

class _SearchLatestRequired(TypedDict):
    height: Height
    time: str
    series: List[LatestValue]

class SearchLatest(_SearchLatestRequired, total=False):
    """
    JSON response of `GET /api/series/search/latest`: the series found, best match first, each with its value at one block.

    Attributes:
        height: The last block every value counts.
        time: That block's time, UTC, as its miner wrote it.
        searched_for: The words searched for, where one that no series says was read as another: a typing error, or a word cut short. `null` when they are those asked.
    """
    searched_for: Optional[str]

class SyncStatus(TypedDict):
    """
    Attributes:
        indexed_height: Height of the last indexed block
        computed_height: Height of the last computed block (series)
        tip_height: Height of the Bitcoin node's chain tip, as the server last saw it
        blocks_behind: Number of blocks behind the tip
        node_silent_since: Since when the Bitcoin node answers none of the server's calls (ISO 8601): the time of the first, once it has waited 5 seconds. Null while it answers. Until it does again, `tip_height` and `blocks_behind` are as it last gave them
        node_alone_since: Since when the Bitcoin node has had no connection to any other node (ISO 8601), so that no block reaches it from the network: when the server first found it so. Until it has one again, blocks may exist that `tip_height` doesn't count. Null while it has one, and if it refuses `getconnectioncount`. A test chain run on a single node is always without one
        last_indexed_at: Human-readable timestamp of the last indexed block (ISO 8601)
        last_indexed_at_unix: Unix timestamp of the last indexed block
    """
    indexed_height: Height
    computed_height: Height
    tip_height: Height
    blocks_behind: Height
    node_silent_since: Optional[str]
    node_alone_since: Optional[str]
    last_indexed_at: str
    last_indexed_at_unix: Timestamp

class RewardStats(TypedDict):
    """
    Block reward statistics over a range of blocks

    Attributes:
        startBlock: First block in the range
        endBlock: Last block in the range
        totalReward: Total coinbase rewards (subsidy + fees) in sats
        totalFee: Total transaction fees in sats
        totalTx: Total transactions, coinbase included
    """
    startBlock: Height
    endBlock: Height
    totalReward: str
    totalFee: str
    totalTx: str

class PatoshiValue(TypedDict):
    """
    What one block mined

    Attributes:
        value: Sats
    """
    height: Height
    value: Sats

class PatoshiMove(TypedDict):
    """
    A block whose coins have moved

    Attributes:
        value: Sats
        moved_height: The block that spent them
        moved_time: That block's header time, in Unix seconds
    """
    height: Height
    value: Sats
    moved_height: Height
    moved_time: Timestamp

class OracleBlockPayments(TypedDict):
    """
    One block's payments read as round dollars, over the oracle's search window for it.

    Attributes:
        first_bucket: The first bucket's index: the window's first bin's lower edge (half a bin under it) over `step`.
        counts: The readings in each bucket from `first_bucket` on: bucket `first_bucket + k` at index `k`.
    """
    height: Height
    first_bucket: int
    counts: List[int]

class OldestCoins(TypedDict):
    """
    The oldest coin that moved on each UTC day, in columns with an entry a day from 1 January 2009
    on, as the series at `day1` have them; null on a day that moved none

    Attributes:
        height: The block it moved in
        last_moved_height: The block it had last moved in, or was mined in
        last_moved_time: That block's header time, in Unix seconds
        value: Sats it held
        mined: Sats of `value` that had never moved since they were mined: all of it or 0
    """
    height: List[Optional[Height]]
    last_moved_height: List[Optional[Height]]
    last_moved_time: List[Optional[Timestamp]]
    value: List[Optional[Sats]]
    mined: List[Optional[Sats]]

class OldCoinsOrigin(TypedDict):
    """
    The coins that had come in with one block, and moved in the blocks read after staying still for
    at least the age asked, in whichever payments

    Attributes:
        last_moved_height: The block they had last moved in, or were mined in
        last_moved_time: That block's header time, in Unix seconds
        value: Sats moved
        coins: How many coins (transaction outputs) that was
        mined: Sats of `value` that had never moved since they were mined: coins straight from that block's coinbase transaction
        worth_then: US dollars they were worth when they had last moved; null before the first price
        worth: US dollars they were worth on moving, each at the price of the block it moved in; null when one moved before the first price
    """
    last_moved_height: Height
    last_moved_time: Timestamp
    value: Sats
    coins: int
    mined: Sats
    worth_then: float
    worth: float

class OldCoins(TypedDict):
    """
    The coins that moved in some blocks after staying still for at least an age, by the block each
    had last moved in

    Attributes:
        first: The first block read
        last: The last block read: for a day not over, the latest
        value: Sats moved, those of every origin
        coins: How many coins (transaction outputs) that was, those of every origin
        origins: How many blocks the coins had come in with: above 100, `longest` leaves some out
        longest: The blocks the coins had come in with, each with those of its coins that moved: oldest first, 100 at most
        largest_by_month: The one that the most bitcoin moved from, of each month there is any from (the older of two equals): oldest month first
    """
    first: Height
    last: Height
    value: Sats
    coins: int
    origins: int
    longest: List[OldCoinsOrigin]
    largest_by_month: List[OldCoinsOrigin]

class MerkleProof(TypedDict):
    """
    Merkle inclusion proof for a transaction

    Attributes:
        merkle: Merkle proof path, from the transaction's sibling up
        pos: Transaction position in the block (0-indexed)
    """
    block_height: Height
    merkle: List[MerkleNode]
    pos: int

# One step of the queue: what happened since the one before to the payments waiting in the next seven blocks, and to
# those who signed them. `GET /api/mempool/queue` answers with one, from nothing; `GET /api/mempool/queue/diff/{since}`
# with all after yours.
#
# Hold two lists: the payments, block by block, and the people, each numbered from 0, in the order the payments first
# name them. A person is a key that signed. The first who signs for a script's address (`3…` or a long `bc1q…`) is that
# address instead: so two keys can be one person, and one key several. Take a step in this order:
# 1. Without `from`, start with both lists empty.
# 2. For each of `found` whose second number is 1, every payment outside block 1 moves up a block. Then `gone` leave and
#    `moved` stand in another block, by the numbers you hold.
# 3. Put the payments of each block in the order of the numbers you hold, those that moved there among them: one from a
#    nearer block stands before those already there. Behind them add the new ones of each of `blocks`, and number both
#    lists again: a person whom no payment names any more is gone.
# 4. Set `rate`, `at`, `age` and `coins`, by the new numbers.
#
# A list with nothing in it is left out, and so is a column of zeros. Pass over names you don't know: more may come.
#
# All who wait behind the seventh block come in steps of the same kind, for whoever asks with `behind` as `since`. There
# each payment of the lists is a pile: all by the same first signer, with the same `vsize`, `fee`, `kind`, `tx_kind` and
# `look`, with how many `more` than one. `more` stands where `rate` does, in `sum` too, and nothing else is told of a
# pile. Its one block is all that is behind the seventh.
MempoolQueueStep = TypedDict("MempoolQueueStep", {"from": Optional[str], "to": str, "found": List[MempoolQueueFound], "undone": List[Height], "gone": MempoolQueueChanges, "moved": MempoolQueueChanges, "rate": MempoolQueueChanges, "more": MempoolQueueChanges, "at": MempoolQueueChanges, "age": MempoolQueueChanges, "coins": MempoolQueueChanges, "rest": List[Union[int, VSize]], "sum": int, "blocks": List[MempoolQueueBlock]}, total=False)

class DifficultyEntry(TypedDict):
    """
    A single difficulty data point in the hashrate summary.

    Attributes:
        time: Unix timestamp of the difficulty adjustment
        adjustment: Adjustment ratio (new/previous, e.g. 1.068 = +6.8%)
    """
    time: Timestamp
    height: Height
    difficulty: float
    adjustment: float

class HashrateSummary(TypedDict):
    """
    Attributes:
        currentHashrate: Current network hashrate over the trailing 7 days (H/s)
    """
    hashrates: List[HashrateEntry]
    difficulty: List[DifficultyEntry]
    currentHashrate: int
    currentDifficulty: float

class DifficultyAdjustment(TypedDict):
    """
    Attributes:
        progressPercent: Progress through current difficulty epoch (0-100%)
        difficultyChange: Estimated difficulty change at next retarget at the `adjustedTimeAvg` pace (%)
        estimatedRetargetDate: Estimated timestamp of next retarget (milliseconds): the tip block's time plus `remainingTime`, so it moves with blocks, not with the clock. It is early by the tip's age, and with a block or two left in the epoch it can be before now: for a date counted from now, as mempool.space gives, add `remainingTime` to your own clock
        remainingBlocks: Blocks remaining until retarget
        remainingTime: Estimated time until retarget at `adjustedTimeAvg` (milliseconds)
        previousRetarget: Previous difficulty adjustment (%)
        previousTime: Timestamp of most recent retarget (seconds)
        timeAvg: Average block time in current epoch (milliseconds)
        adjustedTimeAvg: Block time the projection uses (milliseconds): `timeAvg`, except in an epoch's first 503 blocks, where it spans the last 503 blocks, those before the retarget scaled by it
        timeOffset: Testnet's offset for its 20-minute minimum-difficulty rule (milliseconds): always 0 on mainnet, as mempool.space
        expectedBlocks: Blocks expected at the 10-minute target between the epoch's first block and the tip block
    """
    progressPercent: float
    difficultyChange: float
    estimatedRetargetDate: int
    remainingBlocks: int
    remainingTime: int
    previousRetarget: float
    previousTime: Timestamp
    nextRetargetHeight: Height
    timeAvg: int
    adjustedTimeAvg: int
    timeOffset: int
    expectedBlocks: float

class BlockWeightEntry(TypedDict):
    """
    One time bucket of blocks.

    Attributes:
        avgHeight: Average block height in this bucket
        timestamp: Average block timestamp in this bucket
        avgWeight: Mean block weight in this bucket, rounded half up (weight units)
    """
    avgHeight: Height
    timestamp: Timestamp
    avgWeight: Weight

class BlockSizeEntry(TypedDict):
    """
    One time bucket of blocks.

    Attributes:
        avgHeight: Average block height in this bucket
        timestamp: Average block timestamp in this bucket
        avgSize: Mean block size in this bucket, rounded half up (bytes)
    """
    avgHeight: Height
    timestamp: Timestamp
    avgSize: int

class BlockSizesWeights(TypedDict):
    sizes: List[BlockSizeEntry]
    weights: List[BlockWeightEntry]

class BlockNotes(TypedDict):
    """
    A block's notes by kind: how many of its transactions carry an `OP_RETURN` output, the coinbase left out, and what sort
    of note each is, by the first where it has several. `OP_RETURN` marks an output that only carries data; one followed by
    anything but data is no note. Every note is in one of the five kinds

    Attributes:
        notes: How many transactions carry a note
        rune_mint: Notes that ask to mint a Runes token (Runes is a way of putting tokens on Bitcoin), whether or not the mint succeeded
        rune: Other notes of the Runes protocol: tokens sent or created
        words: Text with a space in it: only printable ASCII characters
        text: Text without a space, as codes, addresses and orders to exchanges are: only printable ASCII characters
        other: All others: bytes for a program, text in other characters, or nothing at all
    """
    height: Height
    notes: int
    rune_mint: int
    rune: int
    words: int
    text: int
    other: int

class BlockFeeRatesEntry(TypedDict):
    """
    One time bucket of blocks. Each `avgFee_*` field is the bucket's mean of its blocks' own
    percentile of their non-coinbase transactions' effective fee rates, weighted by vsize (a block
    without such transactions counts as 0), rounded to a whole sat/vB.

    Attributes:
        avgHeight: Average block height in this bucket
        timestamp: Average block timestamp in this bucket
        avgFee_0: Mean of the blocks' minimum fee rate (sat/vB)
        avgFee_10: Mean of the blocks' 10th percentile fee rate (sat/vB)
        avgFee_25: Mean of the blocks' 25th percentile fee rate (sat/vB)
        avgFee_50: Mean of the blocks' median fee rate (sat/vB)
        avgFee_75: Mean of the blocks' 75th percentile fee rate (sat/vB)
        avgFee_90: Mean of the blocks' 90th percentile fee rate (sat/vB)
        avgFee_100: Mean of the blocks' maximum fee rate (sat/vB)
    """
    avgHeight: Height
    timestamp: Timestamp
    avgFee_0: int
    avgFee_10: int
    avgFee_25: int
    avgFee_50: int
    avgFee_75: int
    avgFee_90: int
    avgFee_100: int

class BlindbitInfo(TypedDict):
    """
    What the server serves.

    Attributes:
        network: Bitcoin Core's chain name: `main`.
        height: The last indexed block.
        tweaks_only: Whether only tweaks are served: `false`, filters and UTXOs are too.
        tweaks_full_basic: Whether the full tweak index is served without dust limits: `false`, transactions whose Taproot outputs all hold less than 600 sats aren't held.
        tweaks_full_with_dust_filter: Whether the full tweak index takes a dust limit: `true`.
        tweaks_cut_through_with_dust_filter: Whether cut-through tweaks (of transactions with an unspent Taproot output) take a dust limit: `true`.
    """
    network: str
    height: Height
    tweaks_only: bool
    tweaks_full_basic: bool
    tweaks_full_with_dust_filter: bool
    tweaks_cut_through_with_dust_filter: bool

class BlindbitBlockHeight(TypedDict):
    """
    The last indexed block's height.
    """
    block_height: Height

class Health(TypedDict):
    """
    Attributes:
        timestamp: Current server time (ISO 8601)
        started_at: Server start time (ISO 8601)
        uptime_seconds: Uptime in seconds
        indexed_height: Height of the last indexed block
        computed_height: Height of the last computed block (series)
        tip_height: Height of the Bitcoin node's chain tip, as the server last saw it
        blocks_behind: Number of blocks behind the tip
        node_silent_since: Since when the Bitcoin node answers none of the server's calls (ISO 8601): the time of the first, once it has waited 5 seconds. Null while it answers. Until it does again, `tip_height` and `blocks_behind` are as it last gave them
        node_alone_since: Since when the Bitcoin node has had no connection to any other node (ISO 8601), so that no block reaches it from the network: when the server first found it so. Until it has one again, blocks may exist that `tip_height` doesn't count. Null while it has one, and if it refuses `getconnectioncount`. A test chain run on a single node is always without one
        last_indexed_at: Human-readable timestamp of the last indexed block (ISO 8601)
        last_indexed_at_unix: Unix timestamp of the last indexed block
    """
    status: HealthStatus
    service: Literal["bitview"]
    version: ServerVersion
    timestamp: str
    started_at: str
    uptime_seconds: int
    served: Served
    indexed_height: Height
    computed_height: Height
    tip_height: Height
    blocks_behind: Height
    node_silent_since: Optional[str]
    node_alone_since: Optional[str]
    last_indexed_at: str
    last_indexed_at_unix: Timestamp

class ForwardTx(TypedDict):
    """
    BlindBit's transaction submission body.

    Attributes:
        data: The raw transaction, hexadecimal.
    """
    data: str

class _RbfTxRequired(TypedDict):
    txid: Txid
    fee: Sats
    vsize: VSize
    value: Sats
    rate: FeeRate
    time: Timestamp
    rbf: bool

class RbfTx(_RbfTxRequired, total=False):
    """
    Transaction summary carried inside an RBF replacement node. Shape
    matches mempool.space's `/api/v1/tx/:txid/rbf` and
    `/api/v1/replacements` responses.

    Attributes:
        value: Sum of output amounts.
        rate: Effective fee rate in sat/vB, rounded up to a thousandth: `GET /api/v1/cpfp/{txid}` gives it unrounded
        rbf: BIP-125 signaling: at least one input has sequence < 0xffffffff-1.
        fullRbf: On a transaction that replaced others: whether one it directly replaced didn't signal (mempool.space's `tx.fullRbf`). Absent on one that replaced none.
        mined: `true` when this transaction is confirmed; absent otherwise.
    """
    fullRbf: Optional[bool]
    mined: Optional[bool]

class _ReplacementNodeRequired(TypedDict):
    tx: RbfTx
    time: Timestamp
    fullRbf: bool
    replaces: List["ReplacementNode"]

class ReplacementNode(_ReplacementNodeRequired, total=False):
    """
    One node in an RBF replacement tree. The node's `tx` replaced each
    entry in `replaces`, recursively.

    Attributes:
        time: First-seen timestamp, duplicated here to match mempool.space's on-the-wire shape.
        fullRbf: Any predecessor in this subtree was non-signaling.
        interval: Seconds between this node's `time` and the successor that replaced it. Omitted on the root of an RBF response.
        mined: On a tree's root: `true` when a transaction anywhere in the tree is confirmed (mempool.space's tree `mined`; the confirmed one is marked in its `tx`); absent otherwise.
        truncated: On a tree's root: `true` when the tree was cut to its bounds (the newest 63 versions, at most 4,096 transactions; its `fullRbf` flags then describe what it holds); absent otherwise. mempool.space serves trees whole.
    """
    interval: Optional[int]
    mined: Optional[bool]
    truncated: Optional[bool]

class RbfResponse(TypedDict):
    """
    Response body for `GET /api/v1/tx/{txid}/rbf`. Both fields are null
    when the tx has no known RBF history within the mempool monitor's
    graveyard retention window.
    """
    replacements: Optional[ReplacementNode]
    replaces: Optional[List[Txid]]

class _RateNowRequired(TypedDict):
    rate: FeeRate
    block: int
    vsize_ahead: VSize
    count_ahead: int

class RateNow(_RateNowRequired, total=False):
    """
    Where a fee rate stands now, behind every payment that pays as much or more.

    Attributes:
        rate: sat/vB
        block: The projected block it would stand in, 0 the next one, counted as `position.block` of `/api/tx/{txid}/progress`
        vsize_ahead: Room taken ahead of it, from the front of the line (vbytes)
        count_ahead: Number of transactions ahead of it
        minutes: When it should be in a block, counted from now, in the next three blocks (`block` 0 to 2). Null further back, and when `early` and `late` would be over 6 hours apart: every cheaper rate's is null then too. Null from the first row on while no time can be told: until this server has followed the mempool for an hour without a gap of 5 minutes.
    """
    minutes: Optional[LandingMinutes]

class PreciseRecommendedFees(TypedDict):
    """
    Recommended fee rates in sat/vB, to the thousandth (`/api/v1/fees/precise`)

    Attributes:
        fastestFee: Fee rate for fastest confirmation (next block)
        halfHourFee: Fee rate for confirmation within ~30 minutes (second projected block)
        hourFee: Worked out from the middle rates of the next three projected blocks, lower when they aren't full: often enough for a block within the hour, no promise of it
        economyFee: Smoothed, fullness-adjusted third-block fee estimate, bounded by `minimumFee` and twice it; `minimumFee` when no third projected block exists
        minimumFee: The node's current mempool minimum fee rate, rounded up to 0.001 sat/vB (at least 0.001)
    """
    fastestFee: FeeRate
    halfHourFee: FeeRate
    hourFee: FeeRate
    economyFee: FeeRate
    minimumFee: FeeRate

class MempoolBlock(TypedDict):
    """
    Block info in a mempool.space like format for fee estimation.

    Attributes:
        blockSize: Sum of the transactions' serialized sizes in bytes (witness + non-witness), without header or coinbase.
        blockVSize: The transactions' weight over 4, unrounded (mempool.space's): the block's virtual size
        nTx: Number of transactions in the projected block
        totalFees: Total fees in satoshis
        medianFee: Median fee rate in sat/vB
        feeRange: Vsize-weighted percentiles of the transactions' CPFP chunk fee rates, in sat/vB: [0, 10, 25, 50, 75, 90, 100] for the first block, [5, 10, 25, 50, 75, 90, 95] for the later projected ones
    """
    blockSize: int
    blockVSize: float
    nTx: int
    totalFees: Sats
    medianFee: FeeRate
    feeRange: List[FeeRate]

class MempoolBlockDiff(TypedDict):
    """
    A projected mempool block's changes since a prior copy identified by `since`. Returned by
    `GET /api/mempool-blocks/{index}/diff/{since}`.
    
    `order` alone is the new block, and a `New` entry replaces what was known of its txid (a
    transaction whose body changed comes back as `New`, not in `removed`). `removed` lists the
    txids that left the block since `since`: evict what was cached for them. When the server
    doesn't hold the copy at `since` (aged out, another server's, or from before a restart), the
    diff is from no copy: `since` is `"0"`, every entry is `New` and `removed` is empty, so replace
    the copy and drop what was cached for txids not in `order`.

    Attributes:
        hash: The block's current hash. Use as `since` on the next diff call.
        since: The prior hash the diff was computed against: the `since` asked for, or `"0"` when the server doesn't hold that copy (then `order` replaces it).
        stats: Stats of the new block; they can change while every transaction is retained.
        order: The new block in order. Each entry is either a run of the prior copy's transactions, `[start, count]`, or a transaction in its light shape.
        removed: Txids that left the projected block since `since` (confirmed, evicted, replaced, or moved to another block).
    """
    hash: MempoolBlockHash
    since: MempoolBlockHash
    stats: MempoolBlock
    order: List[MempoolBlockDiffEntry]
    removed: List[Txid]

class MempoolBlockContent(TypedDict):
    """
    A projected mempool block with its transactions in block order: every block, block 0 the next,
    packed much as Core's block assembler packs, ranked by signed modified fees within Core's default
    budgets, with paid-fee statistics. Returned by `GET /api/mempool-blocks/{index}`.

    Attributes:
        hash: Pass as `since` to `GET /api/mempool-blocks/{index}/diff/{since}` to follow changes.
        transactions: The transactions in block order, each in its light shape: the whole body is at `GET /api/tx/{txid}`.
    """
    hash: MempoolBlockHash
    stats: MempoolBlock
    transactions: List[MempoolTxSummary]

class _FeePriceRequired(TypedDict):
    rate: FeeRate
    minutes_counted: int

class FeePrice(_FeePriceRequired, total=False):
    """
    A price for a place in a block in time, and how often it was enough lately. What a block took is
    the rate its cheapest tenth paid at most (`tx_effective_fee_rate_p10`).

    Attributes:
        rate: sat/vB, rounded up to two digits, and never under the least the server's node takes
        in_time: How often it was enough: of the minutes counted, the share at which a block took as little as this price said then, in time (0.937 is 93.7%, rounded down). Null while `minutes_counted` is under 1,440, a day's worth.
        minutes_counted: Number of minutes counted: those of the last four weeks whose hour, or day, is over. For `within_hour`, only those this server followed the mempool in. Minutes close together share the same blocks: over a single day the share swings by some ten points.
    """
    in_time: Optional[float]

class FeesNow(TypedDict):
    """
    What to pay now, and what a payment of 140 vbytes made now would get at each fee rate. A larger
    one waits a little longer.

    Attributes:
        within_hour: What to pay to be in a block within the hour: just over the rate in the middle of the next block's room, and never under what half of the last 48 blocks took. While less than half a block waits, those 48 alone say it.
        within_day: What to pay when a day is soon enough: just over what one in four of the last 48 blocks took. Never more than `within_hour`.
        rates: A few dozen rates at most, the dearest first, closest together near the front of the queue. Between two, take the cheaper one's row: such a rate gets that or better. The last is the least the server's node takes.
    """
    within_hour: FeePrice
    within_day: FeePrice
    rates: List[RateNow]

class BlockFeeRatesPreciseEntry(TypedDict):
    """
    One time bucket of blocks, as [`BlockFeeRatesEntry`] with each `avgFee_*` field to 3
    decimals.

    Attributes:
        avgHeight: Average block height in this bucket
        timestamp: Average block timestamp in this bucket
        avgFee_0: Mean of the blocks' minimum fee rate (sat/vB)
        avgFee_10: Mean of the blocks' 10th percentile fee rate (sat/vB)
        avgFee_25: Mean of the blocks' 25th percentile fee rate (sat/vB)
        avgFee_50: Mean of the blocks' median fee rate (sat/vB)
        avgFee_75: Mean of the blocks' 75th percentile fee rate (sat/vB)
        avgFee_90: Mean of the blocks' 90th percentile fee rate (sat/vB)
        avgFee_100: Mean of the blocks' maximum fee rate (sat/vB)
    """
    avgHeight: Height
    timestamp: Timestamp
    avgFee_0: FeeRate
    avgFee_10: FeeRate
    avgFee_25: FeeRate
    avgFee_50: FeeRate
    avgFee_75: FeeRate
    avgFee_90: FeeRate
    avgFee_100: FeeRate

class AddressExposed(TypedDict):
    """
    Whether an address's public key is on show, and the first reason it is.

    Attributes:
        exposed: `true` when Bitview finds the key shown on the chain or in the mempool. `false` says only that it isn't in the places Bitview looks: `unchecked` names the others.
        by: The first reason that applies, `null` when not exposed.
        unchecked: Where the key could be on show without this answer knowing. Empty when `exposed` is `true` (nothing left to find) and for a `p2a` address (it has no key).
    """
    exposed: bool
    by: Optional[ExposedBy]
    unchecked: List[Unchecked]

class ItemError(TypedDict):
    """
    The code and message a request for this series alone would have failed with.
    """
    code: ErrorCode
    message: str

class SeriesItemError(TypedDict):
    """
    A series that couldn't be answered while others were.

    Attributes:
        series: The name asked for.
    """
    series: SeriesName
    error: ItemError

class ErrorDetail(TypedDict):
    """
    Attributes:
        type: Error category, following the HTTP status
        code: Machine-readable error code
        message: Human-readable description
        doc_url: Link to API documentation
    """
    type: ErrorType
    code: ErrorCode
    message: str
    doc_url: str

class ErrorBody(TypedDict):
    """
    The JSON body of every API error (`application/problem+json`).
    """
    error: ErrorDetail

class PricePoint(TypedDict):
    """
    A BTC/USD price at a time: the current price (`/api/v1/prices`) or one historical close

    Attributes:
        time: Unix timestamp: a historical close's, or for the current price when it was derived (the mempool publication counted in it, else the tip block's time)
        USD: BTC/USD price
    """
    time: Timestamp
    USD: Optional[Dollars]

class HistoricalPrice(TypedDict):
    """
    Attributes:
        exchangeRates: Exchange rates (currently empty)
    """
    prices: List[PricePoint]
    exchangeRates: ExchangeRates

class BlockSent(TypedDict):
    """
    What each of a block's transactions sent, in columns: each list has an entry for each transaction, in block order. The
    coinbase, the miner's own, has none

    Attributes:
        time: The block's header time, in Unix seconds
        price: USD price at the block, null before the first price (block 74,641, August 2010)
        reward: Sats its miner got: new coins and fees
        first_tx_index: The coinbase's number in the whole chain, as in the series `first_tx_index`: the first entry's is the next one, and `GET /api/tx-index/{index}` gives a number's ID
        fee: Sats paid as fee
        vsize: Virtual size, rounded up
        inputs: How many outputs it spends
        op_return: Whether it has an `OP_RETURN` output, one that only holds data
        to: Who got what it sent
        sent: Sats it sent to others: all its outputs but those to an address it spent from and `OP_RETURN` ones. An upper limit, as change to a new address counts
        sender: The address of its first input, as a number that means something only inside this answer: 0 for the first seen in the block, 1 for the next. Its other inputs aren't compared, so two entries with different numbers can still have spent from the same address. An output without an address has a number of its own
    """
    height: Height
    time: Timestamp
    price: Optional[Dollars]
    reward: Sats
    first_tx_index: TxIndex
    fee: List[Sats]
    vsize: List[VSize]
    inputs: List[int]
    op_return: List[bool]
    to: List[SentTo]
    sent: List[Sats]
    sender: List[int]

class BlockRewardsEntry(TypedDict):
    """
    One time bucket of blocks.

    Attributes:
        avgHeight: Average block height in this bucket
        timestamp: Average block timestamp in this bucket
        avgRewards: Mean coinbase reward (subsidy + fees) per block in this bucket, rounded half up (sats)
        USD: Mean BTC/USD spot price over the bucket's blocks (the price, not the rewards in USD); null before the first price (block 74,641, August 2010)
    """
    avgHeight: Height
    timestamp: Timestamp
    avgRewards: Sats
    USD: Optional[Dollars]

class BlockFeesEntry(TypedDict):
    """
    One time bucket of blocks.

    Attributes:
        avgHeight: Average block height in this bucket
        timestamp: Average block timestamp in this bucket
        avgFees: Mean fees per block in this bucket, rounded half up (sats)
        USD: Mean BTC/USD spot price over the bucket's blocks (the price, not the fees in USD); null before the first price (block 74,641, August 2010)
    """
    avgHeight: Height
    timestamp: Timestamp
    avgFees: Sats
    USD: Optional[Dollars]

class AddressChainStats(TypedDict):
    """
    Address statistics on the blockchain (confirmed transactions only)
    
    Based on mempool.space's format with type_index extension.

    Attributes:
        balance: Current confirmed balance in satoshis
        funded_txo_count: Total number of transaction outputs that funded this address
        funded_txo_sum: Total amount in satoshis received by this address across all funded outputs
        spent_txo_count: Total number of transaction outputs spent from this address
        spent_txo_sum: Total amount in satoshis spent from this address
        tx_count: Total number of confirmed transactions involving this address
        type_index: Index of this address within its type on the blockchain, null for an address without confirmed activity
        realized_price: Realized price (average cost basis) in USD
    """
    balance: Sats
    funded_txo_count: int
    funded_txo_sum: Sats
    spent_txo_count: int
    spent_txo_sum: Sats
    tx_count: int
    type_index: Optional[TypeIndex]
    realized_price: Optional[Dollars]

class DiskUsage(TypedDict):
    """
    Attributes:
        bitview: Human-readable Bitview data size (e.g., "48.8 GiB")
        bitview_bytes: Bitview data size in bytes: the indexer stores' table files plus the allocated bytes of the other files, the server's logs left out
        bitcoin: Human-readable size of the node's block and undo files
        bitcoin_bytes: The node's own estimate of its block and undo files' bytes (`size_on_disk`)
        ratio: Ratio of Bitview bytes to Bitcoin bytes; zero when Bitcoin bytes are zero.
        brk: Deprecated, the same as `bitview`; answered until at least June 2027
        brk_bytes: Deprecated, the same as `bitview_bytes`; answered until at least June 2027
    """
    bitview: str
    bitview_bytes: int
    bitcoin: str
    bitcoin_bytes: int
    ratio: float
    brk: str
    brk_bytes: int

class DaysBefore(TypedDict):
    """
    What the days before were like: of their values in order, the one a tenth of the way up, the middle one and the one a
    tenth from the top. Eight days in ten were between `p10` and `p90`.
    """
    p10: float
    median: float
    p90: float

class DayTxSample(TypedDict):
    """
    Transactions in columns: each list has an entry for each, in the chain's order

    Attributes:
        tx_index: Its number in the whole chain: `GET /api/tx-index/{index}` gives its ID
        time: Its block's header time, in Unix seconds: it can fall in the day before, or be earlier than the entry before it
        sent: Sats it sent at most: change to a new address counts too
        addresses: How many different addresses it sent them to, a new one for its change among them. An output without an address (bare multisig, an unknown script) counts in `sent` and not here, so this can be 0 beside it
    """
    tx_index: List[TxIndex]
    kind: List[DayTxKind]
    time: List[Timestamp]
    sent: List[Sats]
    addresses: List[int]

class DayTxKindTotal(TypedDict):
    """
    A day's transactions of one kind

    Attributes:
        count: How many
        sent: Sats they sent at most: change to a new address counts too
    """
    kind: DayTxKind
    count: int
    sent: Sats

class DayTx(TypedDict):
    """
    One of a day's largest transactions

    Attributes:
        tx_index: Its number in the whole chain: `GET /api/tx-index/{index}` gives its ID
        time: Its block's header time, in Unix seconds: it can fall in the day before
        sent: Sats it sent at most: change to a new address counts too
        sent_least: A careful low figure for the bitcoin this payment sent to other addresses. What went back to an address it came from is left out, and so is anything locked in a message (`OP_RETURN`), which nobody receives. If at most a hundredth of what addresses received came back and two or more others got something, the largest share is left out too, as it may be the sender's change. It isn't a guarantee: the chain doesn't say who owns an address, so some of the rest may be the sender's own. In sats
        all_to_one_address: Whether one address got everything that didn't come back to one it spent from, and at most a hundredth of what addresses received did. `sent_least` is then all of `sent`, and the sender may be moving their own. An output without an address (bare multisig, an unknown script) counts as one here
        addresses: How many different addresses it sent them to, a new one for its change among them. An output without an address (bare multisig, an unknown script) counts in `sent` and not here, so this can be 0 beside it
        input_value: Sats in all it spent: the sum of its inputs
        spends: The others of `largest` it spends outputs of, directly. That can be change the other sent back to itself. Empty for most
    """
    tx_index: TxIndex
    kind: DayTxKind
    time: Timestamp
    sent: Sats
    sent_least: Sats
    all_to_one_address: bool
    addresses: int
    input_value: Sats
    spends: List[DayTxSpend]

class DayTxs(TypedDict):
    """
    A UTC day's transactions: totals, a sample and the largest. The coinbases, the miners' own, are
    in none of it

    Attributes:
        first: The day's first block
        last: Its last block: for a day not over, the latest
        count: How many transactions
        sent: Sats they sent at most: all outputs but those to an address the transaction spent from and `OP_RETURN` ones. Change to a new address counts too, as the chain doesn't tell it from a payment
        kinds: The same by kind: all four, `token` first, adding up to the day
        every: The sample holds one transaction in this many
        sample: The `every`-th transaction of the day in the chain's order, the one `every` further on, and so on. `every` grows with a day that isn't over, so only a closed day keeps its rows
        largest: The 150 whose `sent_least` is largest, largest first, of equals the earlier. Those that sent all to one address are among them: `all_to_one_address` tells them
    """
    first: Height
    last: Height
    count: int
    sent: Sats
    kinds: List[DayTxKindTotal]
    every: int
    sample: DayTxSample
    largest: List[DayTx]

class _UsualFeesRequired(TypedDict):
    first_day: Date
    last_day: Date
    hours: List[Optional[FeeRate]]

class UsualFees(_UsualFeesRequired, total=False):
    """
    When blocks have usually been cheaper to get into, by hour of the day and by day, in UTC. Each
    rate is the median, over the blocks found then, of a block's low estimate
    (`tx_effective_fee_rate_low_estimate`): about the least it took, in sat/vB, which ranks the
    hours but isn't a rate to pay. Null where no block had a payment.

    Attributes:
        first_day: First day counted
        last_day: Last day counted: the day before the tip's
        hours: By hour of the day: entry 0 is 00:00 to 00:59 UTC, entry 23 is 23:00 to 23:59
        sunday: Sunday
        other_days: Monday to Saturday
    """
    sunday: Optional[FeeRate]
    other_days: Optional[FeeRate]

class PoolAnnouncement(TypedDict):
    """
    Where a pool announced its new name.

    Attributes:
        date: The day it did, in UTC
    """
    date: Date
    source: str

class _FormerPoolNameRequired(TypedDict):
    name: str
    last_height: Height

class FormerPoolName(_FormerPoolNameRequired, total=False):
    """
    A name a pool went by, up to a block.

    Attributes:
        last_height: The last block the pool signed as that, or the last before the day it `announced` its next name
        announced: The pool's announcement of its next name, where its blocks' own text doesn't date the change
    """
    announced: Optional[PoolAnnouncement]

class PoolInfo(TypedDict):
    """
    Attributes:
        slug: URL-friendly pool identifier
        unique_id: Zero-based pool ID, matching mempool.space's `unique_id`
        former_names: The names it had before, oldest first: a block up to `last_height` is that name's
    """
    name: str
    slug: PoolSlug
    unique_id: int
    former_names: List[FormerPoolName]

class PatoshiDay(TypedDict):
    """
    One day's blocks

    Attributes:
        date: UTC day, on the running maximum of block times, as the series by day have it
        heights: The day's blocks
    """
    date: Date
    heights: List[Height]

class PatoshiBlocks(TypedDict):
    """
    The blocks `is_patoshi` marks, likely mined by Satoshi, and which of their coins have moved

    Attributes:
        about: What the list claims and what it doesn't, in a sentence
        unmoved: Sats these blocks mined that have never moved: `patoshi_supply` at the latest block
        value: Sats each block mined, except those in `other_values`
        other_values: The blocks that mined another amount: those with fees, and block 0 at 0, whose 50 BTC can never be spent
        days: The blocks by UTC day, oldest first; a day without any is left out
        moved: The blocks whose coins have moved, by height
        unmarked_blocks: The other blocks up to the last marked one, nearly all other miners'
        unmarked_unmoved_blocks: How many of those mined coins that have never moved. About 1,100 of them are likely the pattern's own, which `is_patoshi` leaves out: other miners' are nearer 3,800
    """
    about: str
    unmoved: Sats
    value: Sats
    other_values: List[PatoshiValue]
    days: List[PatoshiDay]
    moved: List[PatoshiMove]
    unmarked_blocks: int
    unmarked_unmoved_blocks: int

class LikeDay(TypedDict):
    """
    A day and its value.
    """
    date: Date
    value: float

class SeriesLastTime(TypedDict):
    """
    The last time a series was as high and as low as on a day, or as a given figure.

    Attributes:
        at: The day looked back from.
        height: The last block that day's value holds data of.
        value: That day's value, or the figure asked for.
        last_as_high: The last day before `at` as high as `value` or higher; `at` itself counts for a figure asked for. `null` is never, since `since`.
        last_as_low: The last day before `at` as low as `value` or lower, in the same way.
        since: The first day with a value other than 0: how far back the search goes.
        days: How many days have a value from `since` to `at`, `at` itself among them.
        days_higher: How many of those days were higher than `value`: with 9, it is the 10th highest.
        days_lower: How many of those days were lower than `value`: with 9, it is the 10th lowest.
        unfinished: The day `at` again when it isn't over: its next block can change its value. `null` when only a reorganization can.
        last_90_days: The 90 days before `at`; `null` when fewer than 45 of them have a value.
        text: The answer in words, then what the series measures and, for one made with Bitview's own price, how far off that can be. It names the last day as high or as low when that is further back than `last_90_days`; else it says how the value stands among those.
    """
    series: SeriesName
    at: Date
    height: Height
    value: float
    compares: DayValue
    last_as_high: Optional[LikeDay]
    last_as_low: Optional[LikeDay]
    since: Date
    days: int
    days_higher: int
    days_lower: int
    unfinished: Optional[UnfinishedRow]
    last_90_days: Optional[DaysBefore]
    text: str

class CpfpClusterTx(TypedDict):
    """
    Attributes:
        parents: In-cluster parents of this tx.
    """
    txid: Txid
    weight: Weight
    fee: Sats
    parents: List[CpfpClusterTxIndex]

class CpfpClusterChunk(TypedDict):
    """
    One linearized chunk inside a `CpfpCluster`. `txs` follows `CpfpCluster.txs` order (topological);
    `feerate` is the chunk's in sat/vB, unrounded: what its transactions pay over their weight / 4.
    """
    txs: List[CpfpClusterTxIndex]
    feerate: float

class CpfpCluster(TypedDict):
    """
    CPFP cluster: the connected component the seed belongs to, plus its
    linearization.

    Attributes:
        txs: All txs in the cluster, in topological order (parents before children).
        chunks: Chunks ordered by descending feerate.
        chunkIndex: Index into `chunks` of the chunk containing the seed tx.
    """
    txs: List[CpfpClusterTx]
    chunks: List[CpfpClusterChunk]
    chunkIndex: int

class _CpfpInfoRequired(TypedDict):
    ancestors: List[CpfpEntry]
    bestDescendant: Optional[CpfpEntry]
    descendants: List[CpfpEntry]
    effectiveFeePerVsize: float
    feeShortfall: Sats
    sigops: SigOps
    fee: Sats
    vsize: VSize
    adjustedVsize: VSize

class CpfpInfo(_CpfpInfoRequired, total=False):
    """
    CPFP (Child Pays For Parent) information for a mempool transaction.

    Attributes:
        bestDescendant: Best (highest fee rate) descendant, if any.
        effectiveFeePerVsize: Effective fee rate considering CPFP relationships (sat/vB), unrounded. This is the seed's chunk feerate after lift-merging, i.e. the rate Core/mempool.space would surface for this tx.
        feeShortfall: What to add for this transaction to pay `fastestFee` of `/api/v1/fees/precise` with its unconfirmed ancestors (sats), 0 when it does: enough for its sender's replacement, which also pays for the descendants it evicts, or on top of its own size's fee for a child spending it. Not in mempool.space's answer.
        sigops: BIP-141 sigop cost for the seed tx (witness sigops count as 1, legacy and P2SH-redeem sigops count as 4), counted from its body: at most a block's sigop budget.
        fee: Transaction fee (sats).
        vsize: Virtual size of the seed tx (vbytes).
        adjustedVsize: Policy-adjusted virtual size: `max(vsize, sigops * 5)`.
        cluster: Cluster the seed belongs to; omitted when the seed has no ancestors and no descendants (matches mempool.space).
    """
    cluster: Optional[CpfpCluster]

class ConfirmedCpfp(TypedDict):
    """
    CPFP of a confirmed transaction with relatives in its block: its package there.

    Attributes:
        effectiveFeePerVsize: Feerate of the chunk holding the transaction when its block's relatives are linearized (sat/vB), unrounded.
        cluster: The transaction's relatives in its block.
    """
    ancestors: List[CpfpEntry]
    descendants: List[CpfpEntry]
    effectiveFeePerVsize: float
    cluster: CpfpCluster

class _CatalogFigureRequired(TypedDict):
    name: str
    description: str
    dated: bool
    series: List[List[Union[str, List[int]]]]

class CatalogFigure(_CatalogFigureRequired, total=False):
    """
    Series that measure the same thing, and differ only by what they are a choice of. Its id is its first series': the
    plainest one, of the whole where there is one.

    Attributes:
        description: What it is, in a sentence
        dated: Whether its first series has values by date
        shared: The words all its series share
        series: Each series' id and the words of its own, the plainest first
    """
    shared: List[int]

class CatalogGroup(TypedDict):
    """
    Figures that stand together under a few words.

    Attributes:
        name: Empty for the figures a sheet begins with
        figures: The ones people ask for most first, as of the release
    """
    name: str
    figures: List[CatalogFigure]

class CatalogCover(TypedDict):
    """
    A sheet as the front shows it, closed.

    Attributes:
        name: Its name; `/api/catalog/{sheet}` takes it in lower case
        count: How many series are on it
        face: The id of the series that stands for it
    """
    name: str
    count: int
    face: str

class Catalog(TypedDict):
    """
    The Catalog's front: every series Bitview has, on a few sheets.

    Attributes:
        count: How many series there are in all
        sheets: In the order they are shown
    """
    count: int
    sheets: List[CatalogCover]

class CatalogChoice(TypedDict):
    """
    One thing to choose, such as over what time or whose coins.
    """
    name: str
    words: List[str]

class CatalogSheet(TypedDict):
    """
    A sheet of the Catalog: its series, gathered into figures.

    Attributes:
        choices: What the series of a figure differ by, one list of words each. Figures and series name a word by its place in all these lists laid end to end, counted from 0
    """
    name: str
    choices: List[CatalogChoice]
    groups: List[CatalogGroup]

class AddressTxSummary(TypedDict):
    """
    A confirmed transaction of an address and what it did to the address's balance

    Attributes:
        height: Height of its block
        value: What the address received less what it spent (sats): negative when it spent more
        time: Time of its block
        tx_position: Its place in its block, 0 for the coinbase
    """
    txid: Txid
    height: Height
    value: int
    time: Timestamp
    tx_position: BlockTxIndex

class _TxStatusRequired(TypedDict):
    confirmed: bool

class TxStatus(_TxStatusRequired, total=False):
    """
    Attributes:
        block_height: Block height (only present if confirmed)
        block_hash: Block hash (only present if confirmed)
        block_time: Block timestamp (only present if confirmed)
    """
    block_height: Optional[Height]
    block_hash: Optional[BlockHash]
    block_time: Optional[Timestamp]

class Utxo(TypedDict):
    """
    Unspent transaction output

    Attributes:
        value: Output value in satoshis
    """
    txid: Txid
    vout: Vout
    status: TxStatus
    value: Sats

class _TxOutspendRequired(TypedDict):
    spent: bool

class TxOutspend(_TxOutspendRequired, total=False):
    """
    Attributes:
        txid: Transaction ID of the spending transaction (only present if spent)
        vin: Input index in the spending transaction (only present if spent)
        status: Status of the spending transaction (only present if spent)
    """
    txid: Optional[Txid]
    vin: Optional[Vin]
    status: Optional[TxStatus]

class TxBlock(TypedDict):
    """
    The block that holds a transaction.

    Attributes:
        time: Its header's time
    """
    height: Height
    hash: BlockHash
    time: Timestamp

class _TxProgressRequired(TypedDict):
    state: TxState

class TxProgress(_TxProgressRequired, total=False):
    """
    Where a payment stands. Every field is always there, null where it says nothing of the state or
    can't be told.

    Attributes:
        first_seen: When this server's node first saw it waiting: null once that is no longer remembered.
        position: Its place in the line, while it waits. Null for the moment between a new block and the mempool following it, and so are `minutes`, `fee`, `vsize` and `bump`.
        minutes: When it should be in a block, counted from now, while it waits in the next three blocks' worth of the line (`position.block` 0 to 2). Null further back, where a time is wrong too often, and when `early` and `late` would be over 6 hours apart: it may take hours or days. Null once ten blocks have passed it over, taking payments as cheap or cheaper since it came (or since the last one it is mined with did): a time told then was wrong more often than right. Null too until this server has followed the mempool for an hour without a gap of 5 minutes, and once its node hasn't answered for that long.
        fee: What it pays now, in all, while it waits (sats, not a rate)
        vsize: Its size as fee rates count it, while it waits (vbytes): an amount in sats over it is a rate in sat/vB. Larger than its weight / 4 where it holds many signature operations
        bump: What a new version of it would have to pay in place of `fee`, while it waits. Only whoever sent it can make one, not whoever is to receive it. Null when that can't be told: the server's operator ranks it, or one it waits with, by other than its fee.
        block: The block that holds it, once mined.
        replaced_by: What took its place, once replaced: the last version, when that one was replaced too.
    """
    first_seen: Optional[Timestamp]
    position: Optional[MempoolPosition]
    minutes: Optional[LandingMinutes]
    fee: Optional[Sats]
    vsize: Optional[VSize]
    bump: Optional[TxBump]
    block: Optional[TxBlock]
    replaced_by: Optional[TxReplacement]

class OraclePayments(TypedDict):
    """
    144 blocks' payments, each read as each of the oracle's 19 round-dollar amounts ($1 to
    $10,000) at its exact amount in sats, counted by the price each reading implies in buckets a
    tenth of the oracle's bins.
    
    A reading of `sats` as `amount` dollars implies $100 lands at bin
    `(log10(sats) + 2 - log10(amount)) * 200`; bucket `b` holds the readings in bins
    `[b * step, (b + 1) * step)`, prices from `10^(10 - (b + 1) * step / 200)` up to
    `10^(10 - b * step / 200)` dollars.

    Attributes:
        hash: The last block's hash: it commits to every block before it.
        step: A bucket's width in oracle bins: 0.1, a price range of 0.115%.
        blocks: Each block's, in order.
    """
    hash: BlockHash
    step: float
    blocks: List[OracleBlockPayments]

class OracleBlock(TypedDict):
    """
    The oracle at one block: what it counted (`histogram`, `outputs`), where it looked (`first_bin`,
    `scores`), what it found (`bin`, `price`) and how well its stencil fits around that (`fit`,
    `stencil`).
    
    Bins are the oracle's log scale of amounts in sats, 200 a decade: amount `sats` is in bin
    `round(log10(sats) * 200)`, bin 0 at 1 sat to bin 2399 just under 10^12. Read as where $100
    lands, a bin is a price: `10^(10 - bin / 200)` dollars, higher bins lower prices.

    Attributes:
        height: The block's height; live with the mempool, the next block's.
        hash: The confirmed block it was read at: this block's hash; live with the mempool, the tip's (block `height - 1`), the one the mempool is blended onto.
        mempool: Whether it's the live reading with the mempool blended in as the next block (`outputs` the mempool's), rather than a confirmed block's.
        price: The price it found, in dollars: `bin` as a price, to the cent.
        bin: The bin it picked, refined between bins by a parabola through its score and its neighbours' when it's their local maximum.
        first_bin: The search window's first candidate bin: 12 below the block before's answer, rounded, 24 candidates in all.
        scores: Each candidate's score, from `first_bin` on, unitless: for each of the 19 round-dollar amounts ($1, 2, 3, 5, 10, 15, 20, 25, 30, 50, 100, 150, 200, 300, 500, 1k, 2k, 5k, 10k), the histogram's count where that amount lands if $100 is at the candidate, over that amount's peak in the window, summed. The pick is the highest of the candidates with counts on at least two amounts; without one, or with all zero (no payments in the window), the oracle kept the block before's answer.
        histogram: The smoothed histogram it scored, 2,400 bins: the block's payments and the 11 blocks' before it (live, the mempool's as the next block's), each block's counts weighted `(2/7) * (5/7)^age`, the newest at age 0.
        outputs: The block's own outputs (live, the mempool's) as the oracle's filter judged them.
        fit: How well the stencil fits around the answer: every bin within 120 of `bin` (rounded), scored as `scores` scores a candidate, with each amount's peak taken over this wider window. It peaks at the price and echoes where other amounts pass for $100, as at double and half.
        stencil: The stencil it scores with: each round-dollar amount and where it lands from $100's bin.
    """
    height: Height
    hash: BlockHash
    mempool: bool
    price: Dollars
    bin: float
    first_bin: int
    scores: List[float]
    histogram: List[float]
    outputs: OracleOutputs
    fit: OracleFit
    stencil: List[OracleAmount]

class ChainTip(TypedDict):
    """
    The last block of a chain the node knows (bitcoind's `getchaintips`): the best chain's tip,
    or a fork's.

    Attributes:
        branchlen: Length of the branch off the best chain, in blocks: 0 for the best chain's tip
    """
    height: Height
    hash: BlockHash
    branchlen: int
    status: ChainTipStatus

class BlockTimestamp(TypedDict):
    """
    Block information returned for timestamp queries

    Attributes:
        timestamp: Block timestamp in ISO 8601 format
    """
    height: Height
    hash: BlockHash
    timestamp: str

class BlockTemplate(TypedDict):
    """
    The next block's template in BIP 22/23 form, as Bitcoin Core's `getblocktemplate` answers
    (`rules: ["segwit"]`): what pools and mining software read. Complete once a miner adds a
    coinbase paying `coinbasevalue` and carrying `default_witness_commitment`. Returned by
    `GET /api/block-template`.

    Attributes:
        version: The block version: BIP 9 version bits, no deployment signaled.
        rules: The rules the template follows: `!` marks one a client must understand.
        vbavailable: BIP 9 deployments the client may signal: none.
        vbrequired: Version bits the client must set: none.
        transactions: The transactions, every parent before its children.
        coinbaseaux: Data to put in the coinbase's script: none.
        coinbasevalue: What the coinbase may pay: the subsidy at `height` plus every transaction's fee (sats).
        target: The proof-of-work target, as 64 hex digits.
        mintime: The earliest valid `curtime`: the median time past plus one second.
        mutable: What the client may change: the time, the transactions, the previous block.
        sigoplimit: Consensus limits for the whole block, coinbase included.
        curtime: The block time to use: now, or `mintime` if later.
        bits: The compact target, as 8 hex digits.
        default_witness_commitment: The coinbase output committing to the transactions' witnesses (BIP 141), as script hex.
    """
    version: int
    rules: List[str]
    vbavailable: dict[str, int]
    vbrequired: int
    previousblockhash: BlockHash
    transactions: List[BlockTemplateTransaction]
    coinbaseaux: dict[str, str]
    coinbasevalue: Sats
    target: str
    mintime: Timestamp
    mutable: List[str]
    noncerange: str
    sigoplimit: int
    sizelimit: int
    weightlimit: int
    curtime: Timestamp
    bits: str
    height: Height
    default_witness_commitment: str

class BlockStatus(TypedDict):
    """
    Attributes:
        height: Block height (null unless in the best chain)
        next_best: Hash of the next block in the best chain (null if tip)
    """
    in_best_chain: bool
    height: Optional[Height]
    next_best: Optional[BlockHash]

class BlockOrphan(TypedDict):
    """
    A stale block at a height of the best chain: a block of a fork the node knows (bitcoind's
    `getchaintips`), as mempool.space lists it.

    Attributes:
        branchlen: Length of the fork's branch, in blocks
        prevhash: Hash of the block the stale block builds on
    """
    height: Height
    hash: BlockHash
    branchlen: int
    status: BlockOrphanStatus
    prevhash: BlockHash

class BlockInfo(TypedDict):
    """
    Block information matching mempool.space /api/block/{hash}

    Attributes:
        id: Block hash
        timestamp: Block timestamp (Unix time)
        bits: Compact target (bits)
        size: Block size in bytes
        weight: Block weight in weight units
        previousblockhash: Hash of the previous block (null for the genesis block)
        mediantime: Median time of the last 11 blocks
    """
    id: BlockHash
    height: Height
    version: int
    timestamp: Timestamp
    bits: int
    nonce: int
    difficulty: float
    merkle_root: MerkleNode
    tx_count: int
    size: int
    weight: Weight
    previousblockhash: Optional[BlockHash]
    mediantime: Timestamp

class BlindbitUtxo(TypedDict):
    """
    A Taproot output of an eligible transaction.

    Attributes:
        scriptpubkey: Its script, `OP_1` and a 32-byte push of the output key.
        timestamp: The block's header time.
        spent: Whether a published block spends it.
    """
    txid: Txid
    vout: Vout
    value: Sats
    scriptpubkey: Hex
    block_height: Height
    block_hash: BlockHash
    timestamp: Timestamp
    spent: bool

class BlindbitSpentIndex(TypedDict):
    """
    A block's spends of Taproot outputs.
    """
    block_hash: BlockHash
    data: List[SpentOutputHash]

class BlindbitFilter(TypedDict):
    """
    A BIP158 Golomb-coded set (the basic filters' parameters, keyed by the block hash).

    Attributes:
        data: The filter: the element count, then the coded deltas.
        filter_type: Always 4, BlindBit's Taproot-only filters.
    """
    block_hash: BlockHash
    block_height: Height
    data: Hex
    filter_type: int

class BlindbitBlockHash(TypedDict):
    """
    A block's hash.
    """
    block_hash: BlockHash

class AuditSummary(TypedDict):
    """
    A block's audit: its health against the block template expected from the mempool.

    Attributes:
        observer: The server whose mempool the block was compared with, by its own URL, or `local`, a server without one: the server answering, or the one its audit of this block was imported from.
    """
    version: int
    height: Height
    id: BlockHash
    timestamp: Timestamp
    matchRate: float
    expectedFees: Sats
    expectedWeight: Weight
    observer: str

class AuditScore(TypedDict):
    hash: BlockHash
    matchRate: float
    expectedFees: Sats
    expectedWeight: Weight

class AuditDetail(TypedDict):
    """
    A block's audit: its health against the block template expected from the mempool.

    Attributes:
        observer: The server whose mempool the block was compared with, by its own URL, or `local`, a server without one: the server answering, or the one its audit of this block was imported from.
    """
    version: int
    height: Height
    id: BlockHash
    timestamp: Timestamp
    matchRate: float
    expectedFees: Sats
    expectedWeight: Weight
    observer: str
    unseenTxs: List[Txid]
    missingTxs: List[Txid]
    addedTxs: List[Txid]
    prioritizedTxs: List[Txid]
    freshTxs: List[Txid]
    sigopTxs: List[Txid]
    fullrbfTxs: List[Txid]
    acceleratedTxs: List[Txid]

class _UtxoOriginsRequired(TypedDict):
    count: List[int]
    supply: List[Bitcoin]

class UtxoOrigins(_UtxoOriginsRequired, total=False):
    """
    Columnar unspent amounts by creation height, or by creation period.

    Attributes:
        date: First day of each creation period, UTC, as the series at that index are dated. Read at an `index` of a day or longer alone: an epoch is its place in the lists, from 0, and so is a block; a shorter period starts its place times its length after 2009-01-01T00:00:00Z.
        count: Number of unspent outputs per creation height or period.
        supply: BTC held by the unspent outputs per creation height or period.
    """
    date: Optional[List[Date]]

class UtxoSet(TypedDict):
    """
    The UTXO set after a block, grouped by the height of the block that created each output, or by
    that block's period when read at an `index`.
    
    The set excludes `OP_RETURN` outputs and the genesis coinbase, which are unspendable, and the
    coinbases of blocks 91812 and 91722 once duplicates at 91842 and 91880 overwrite them; it
    includes zero-value outputs. The set after block `first - 1` plus a diff's `created` minus its
    `spent` gives the set after block `last`; rounding each supply to 8 decimals keeps it exact.

    Attributes:
        date: UTC date of the represented block's monotonic timestamp (the running maximum of block times).
        count: Number of unspent outputs.
        supply: BTC held by the unspent outputs.
        origins: Unspent outputs by creation height: entry `i` is what remains of block `i`'s outputs. Read at an `index`, by creation period: entry `i` is what remains of period `i`'s.
    """
    height: Height
    hash: BlockHash
    date: Date
    count: int
    supply: Bitcoin
    origins: UtxoOrigins

class UtxoChanges(TypedDict):
    """
    Columnar counts and supplies by creation height.

    Attributes:
        height: Creation height of each row.
        count: Number of outputs in each row.
        supply: BTC held by the outputs in each row.
    """
    height: List[Height]
    count: List[int]
    supply: List[Bitcoin]

class UtxoSetDiff(TypedDict):
    """
    What blocks `first` through `last` changed in the UTXO set.

    Attributes:
        first: First block of the diff; it applies to the set after block `first - 1` (the empty set for block 0).
        last: Last block of the diff, described by `hash` and `date`.
        hash: Hash of block `last`.
        date: UTC date of block `last`'s monotonic timestamp.
        created: Outputs created, one row per block, including those spent again within the range (which `spent` lists too).
        spent: Outputs removed, one row per creation height in ascending order: spent outputs, plus the coinbase outputs of blocks 91812 and 91722, which duplicates at 91842 and 91880 overwrote.
    """
    first: Height
    last: Height
    hash: BlockHash
    date: Date
    created: UtxoChanges
    spent: UtxoChanges

class UrpdSide(TypedDict):
    """
    The coins of a URPD on one side of `close`, in profit or in loss. Each coin counts at its exact
    creation price, as in the series: the buckets' prices are rounded, so a split made from them
    puts coins created near `close` on the wrong side.

    Attributes:
        supply: Their supply, in BTC, the weighted one under a `weight`.
        realized_cap: Their realized cap in USD: what they were worth when each last moved.
        unrealized_pnl: Their unrealized P&L in USD at `close`: zero or more in profit, zero or less in loss.
    """
    supply: Bitcoin
    realized_cap: Dollars
    unrealized_pnl: Dollars

class UrpdBuckets(TypedDict):
    """
    Columnar buckets in ascending price order: entry `i` of each column is bucket `i`.

    Attributes:
        price: Each bucket's price, in USD: its lower bound when aggregated, and for `raw` the price its coins' creation prices round to (four significant digits of the price in cents).
        supply: Supply held with a last-move price inside each bucket, in BTC. With a `wakefulness` or `mobility` weight, the weighted supply, floored to whole satoshis at each grid price.
        realized_cap: Realized cap contribution in USD: `price * supply` summed over the coins in each bucket, each coin's creation price taken on the price grid (the `raw` bucket price, within 0.05% of the exact price), rounded to the cent: a bucket worth under half a cent shows 0. The buckets therefore need not sum to the cohort's realized cap series.
        unrealized_pnl: Unrealized P&L in USD at the represented block: `close * supply` minus each bucket's grid capital, rounded to the cent once. Can be negative.
    """
    price: List[Dollars]
    supply: List[Bitcoin]
    realized_cap: List[Dollars]
    unrealized_pnl: List[Dollars]

class Urpd(TypedDict):
    """
    UTXO Realized Price Distribution for a cohort at a specific block.
    
    Supply is grouped by the price at the block in which each UTXO was last moved; each bucket
    holds its supply, realized cap and unrealized P&L. The same block header as `UtxoSet`
    (`height`, `hash`, `date`), then its own fields and its buckets as an object of columns.

    Attributes:
        height: Exact published block represented by this distribution.
        hash: Hash of block `height`.
        date: UTC date of the represented block's monotonic timestamp.
        close: Price at `height`, in USD. Anchor for `unrealized_pnl`.
        supply: Sum of `buckets.supply`, in BTC. Under a `weight`, up to a satoshi less for each rounded price than both sides together, floored there.
        in_profit: The coins created at or below `close`: the same with any `agg`.
        in_loss: The coins created above `close`: the same with any `agg`.
    """
    height: Height
    hash: BlockHash
    date: Date
    cohort: UrpdCohort
    weight: UrpdWeight
    aggregation: UrpdAggregation
    close: Dollars
    supply: Bitcoin
    in_profit: UrpdSide
    in_loss: UrpdSide
    buckets: UrpdBuckets

class PaidByType(TypedDict):
    """
    Bitcoin paid into outputs of each type.

    Attributes:
        p2pk: Uses pay-to-public-key outputs, with a 33- or 65-byte key.
        p2pkh: Uses pay-to-public-key-hash outputs.
        p2ms: Uses bare pay-to-multisig outputs.
        p2sh: Uses pay-to-script-hash outputs.
        p2wpkh: Uses version-0 pay-to-witness-public-key-hash outputs.
        p2wsh: Uses version-0 pay-to-witness-script-hash outputs.
        p2tr: Uses pay-to-Taproot outputs.
        p2a: Uses pay-to-Anchor outputs.
        empty_script: Uses outputs with an empty locking script.
        unknown_script: Uses outputs that do not match another recognized locking-script type.
        op_return: Paid into `OP_RETURN` outputs, which nobody can spend.
    """
    p2pk: Bitcoin
    p2pkh: Bitcoin
    p2ms: Bitcoin
    p2sh: Bitcoin
    p2wpkh: Bitcoin
    p2wsh: Bitcoin
    p2tr: Bitcoin
    p2a: Bitcoin
    empty_script: Bitcoin
    unknown_script: Bitcoin
    op_return: Bitcoin

class TypeFlows(TypedDict):
    """
    Where the coins of one type went: `spent` is `returned`, `fees` and all of `to` together.

    Attributes:
        spent: All that was spent of the type: its `*_transfer_volume`.
        returned: What went back to an address it was spent from, in the same payment. Change to a new address can't be told from a payment, so it is in `to`.
        fees: What was paid to miners as fees.
        to: The rest, by the type it was paid to, the same one included.
    """
    spent: Bitcoin
    returned: Bitcoin
    fees: Bitcoin
    to: PaidByType

class SpendableType(TypedDict):
    """
    Attributes:
        p2pk: Uses pay-to-public-key outputs, with a 33- or 65-byte key.
        p2pkh: Uses pay-to-public-key-hash outputs.
        p2ms: Uses bare pay-to-multisig outputs.
        p2sh: Uses pay-to-script-hash outputs.
        p2wpkh: Uses version-0 pay-to-witness-public-key-hash outputs.
        p2wsh: Uses version-0 pay-to-witness-script-hash outputs.
        p2tr: Uses pay-to-Taproot outputs.
        p2a: Uses pay-to-Anchor outputs.
        empty_script: Uses outputs with an empty locking script.
        unknown_script: Uses outputs that do not match another recognized locking-script type.
    """
    p2pk: TypeFlows
    p2pkh: TypeFlows
    p2ms: TypeFlows
    p2sh: TypeFlows
    p2wpkh: TypeFlows
    p2wsh: TypeFlows
    p2tr: TypeFlows
    p2a: TypeFlows
    empty_script: TypeFlows
    unknown_script: TypeFlows

# Where the coins spent in blocks `first` through `last` went: which types of output they were spent from and which they were paid to, the same type included, in BTC.
#
# A payment of several types of input doesn't say which of them paid which output: what each type gives is shared among
# all that the payment pays, in proportion.
UtxoSetFlows = TypedDict("UtxoSetFlows", {"first": Height, "last": Height, "hash": BlockHash, "date": Date, "from": SpendableType, "coinbase": PaidByType})

class ExposedBalanceBins(TypedDict):
    """
    Columnar balance bins from 1 satoshi to the 21M BTC cap, each 1/64 of a decade wide (3.7%):
    bin edges are 10^(i/64) satoshis rounded, so every power of ten starts a bin.

    Attributes:
        min: The bin's lowest balance, in BTC.
        max: The next bin's lowest balance, which this bin's balances stay under, in BTC.
        count: Number of exposed addresses in the bin.
        supply: BTC they hold.
    """
    min: List[Bitcoin]
    max: List[Bitcoin]
    count: List[int]
    supply: List[Bitcoin]

class ExposedBalances(TypedDict):
    """
    The exposed addresses after a block, by balance: those whose public key the chain shows (a
    pay-to-key or Taproot address, or any address once it spent) and that hold more than zero.

    Attributes:
        date: UTC date of the represented block's monotonic timestamp (the running maximum of block times).
        count: Number of exposed addresses holding more than zero.
        supply: BTC they hold.
        bins: The balance bins holding any of them, from the lowest balances.
    """
    height: Height
    hash: BlockHash
    date: Date
    count: int
    supply: Bitcoin
    bins: ExposedBalanceBins

class _CoinsRequired(TypedDict):
    where: str
    height: Height
    hash: BlockHash
    date: Date
    btc: Bitcoin
    outputs: int
    undecided_btc: Bitcoin

class Coins(_CoinsRequired, total=False):
    """
    The coins unspent after a block that match a rule, added up. Dollar values are null before the
    first price (block 74,641, August 2010) and on a chain without prices.

    Attributes:
        where: The rule, as asked.
        height: The block the rule was asked at.
        date: UTC date of the block's monotonic timestamp (the running maximum of block times).
        price: Dollar price of a bitcoin at the block.
        btc: BTC the matching coins hold.
        share_of_all_bitcoin_pct: Their part of all unspent bitcoin, in percent.
        average_paid: Dollar price when they last moved, averaged by the BTC they hold. Null when none match.
        cost_usd: Their value in dollars when each last moved.
        worth_usd: Their value in dollars at the block.
        profit_usd: `worth_usd - cost_usd`: negative for a loss.
        outputs: Number of matching unspent outputs.
        undecided_btc: BTC the rule has no answer for, such as where it divides by a price of 0: in none of the sums.
    """
    price: Optional[Dollars]
    share_of_all_bitcoin_pct: Optional[float]
    average_paid: Optional[Dollars]
    cost_usd: Optional[Dollars]
    worth_usd: Optional[Dollars]
    profit_usd: Optional[Dollars]

class _AddressHoldingsRequired(TypedDict):
    count: int
    supply: Bitcoin

class AddressHoldings(_AddressHoldingsRequired, total=False):
    """
    Some of the funded addresses, and what they hold together.

    Attributes:
        count: Number of addresses.
        count_share: Their part of all funded addresses, in percent. `null` while there is none.
        supply: BTC they hold.
        supply_share: Its part of what all addresses hold, in percent. `null` while they hold nothing.
    """
    count_share: Optional[Percent]
    supply_share: Optional[Percent]

class AddressBalanceBand(TypedDict):
    """
    The addresses whose balance falls in one band, and those holding its lowest balance or more.

    Attributes:
        min: The band's lowest balance, in BTC: 0 for addresses holding only zero-value outputs, then 1 satoshi and each power of ten.
        max: The next band's lowest balance, which this band's balances stay under, in BTC. The last band's is the 21M BTC cap.
        within: The addresses holding `min` up to, not including, `max`.
        at_least: The addresses holding `min` or more.
    """
    min: Bitcoin
    max: Bitcoin
    within: AddressHoldings
    at_least: AddressHoldings

class AddressBalances(TypedDict):
    """
    Every funded address after a block, by balance: each band of balances, and all addresses from
    its lowest balance up. An address isn't a person: an exchange keeps many people's coins at one,
    and one person can use many.

    Attributes:
        date: UTC date of the represented block's monotonic timestamp (the running maximum of block times).
        count: Number of funded addresses.
        supply: BTC they hold.
        bands: The 15 bands, from the lowest balances.
    """
    height: Height
    hash: BlockHash
    date: Date
    count: int
    supply: Bitcoin
    bands: List[AddressBalanceBand]

class AddressBreakdownBins(TypedDict):
    """
    Columnar balance bins of a group.

    Attributes:
        bin: The bin's index into `edges`.
        count: Number of addresses in the bin.
        supply: BTC they hold.
        outputs: Unspent outputs these addresses hold.
    """
    bin: List[int]
    count: List[int]
    supply: List[Bitcoin]
    outputs: List[int]

class AddressBreakdownGroup(TypedDict):
    """
    The funded addresses of one type, exposure and last-signed year, by balance bin.

    Attributes:
        exposed: Whether their public key is exposed: shown on the chain, as a pay-to-key or Taproot address's always is and any other's is once it spent.
        last_signed_year: UTC calendar year, of the block's monotonic time, the address last signed: its last spend, or its first funding if it never spent. Funding an address more keeps its year; one emptied and funded again counts from that funding.
        count: Number of addresses in the group.
        supply: BTC they hold.
        outputs: Unspent outputs these addresses hold.
        bins: The bins holding any of them, as columns from the lowest balances.
    """
    type: AddressTypeId
    exposed: bool
    last_signed_year: int
    count: int
    supply: Bitcoin
    outputs: int
    bins: AddressBreakdownBins

class AddressBreakdown(TypedDict):
    """
    Every funded address after a block, by address type, exposure, the calendar year it last
    signed and balance.

    Attributes:
        date: UTC date of the represented block's monotonic timestamp (the running maximum of block times).
        count: Number of funded addresses.
        supply: BTC they hold.
        outputs: Unspent outputs these addresses hold.
        edges: The balance bins' edges in BTC: bin `i` holds balances from `edges[i]` up to, not including, `edges[i + 1]`. Bin 0 is the zero balance (addresses holding only zero-value outputs); the others cover 1 satoshi to the 21M BTC cap, 16 a decade: edges at 10^(k/16) satoshis rounded, each listed once, so every power of ten is one and the lowest bins are a satoshi or two wide. The last edge is the cap.
        groups: The groups holding any address, by type, hidden before exposed, then by year.
    """
    height: Height
    hash: BlockHash
    date: Date
    count: int
    supply: Bitcoin
    outputs: int
    edges: List[Bitcoin]
    groups: List[AddressBreakdownGroup]

class _TxOutRequired(TypedDict):
    scriptpubkey: Hex
    scriptpubkey_asm: str
    scriptpubkey_type: OutputTypeNormalized
    value: Sats

class TxOut(_TxOutRequired, total=False):
    """
    Attributes:
        scriptpubkey: Script pubkey (locking script), encoded as hexadecimal.
        scriptpubkey_asm: Script pubkey in assembly format.
        scriptpubkey_type: Script type, in the words of Esplora and mempool.space, by Bitcoin Core's rules: a multisig or public key output with other data where a key goes is `unknown`. Any script that opens with OP_RETURN is `op_return`.
        scriptpubkey_address: Bitcoin address, omitted for scripts without an address (P2PK included, as Esplora).
        value: Value of the output in satoshis.
    """
    scriptpubkey_address: Address

class _TxInRequired(TypedDict):
    txid: Txid
    vout: Vout
    prevout: Optional[TxOut]
    scriptsig: Hex
    scriptsig_asm: str
    is_coinbase: bool
    sequence: int

class TxIn(_TxInRequired, total=False):
    """
    Attributes:
        txid: Transaction ID of the output being spent
        vout: Output index being spent (coinbase: 4294967295)
        prevout: The output being spent
        scriptsig: Signature script in hex (empty for native SegWit inputs)
        scriptsig_asm: Signature script in assembly format
        witness: Witness data (stack items, present for SegWit inputs; hex-encoded on the wire)
        inner_redeemscript_asm: Inner redeemscript in assembly (P2SH inputs)
        inner_witnessscript_asm: Inner witnessscript in assembly (P2WSH and P2SH-P2WSH: the witness script; P2TR script path: the leaf script)
    """
    witness: List[Hex]
    inner_redeemscript_asm: str
    inner_witnessscript_asm: str

class Transaction(TypedDict):
    """
    Transaction information compatible with mempool.space API format

    Attributes:
        index: Internal transaction index (Bitview's own, not in mempool.space)
        version: Transaction version (the protocol's 32 bits read unsigned, as Esplora reports them; may contain non-standard values in coinbase txs)
        vin: Transaction inputs
        vout: Transaction outputs
        size: Transaction size in bytes
        sigops: BIP-141 signature-operation cost
        fee: Transaction fee in satoshis
    """
    index: Optional[TxIndex]
    txid: Txid
    version: TxVersionRaw
    locktime: RawLockTime
    vin: List[TxIn]
    vout: List[TxOut]
    size: int
    weight: Weight
    sigops: SigOps
    fee: Sats
    status: TxStatus

class KindTxs(TypedDict):
    """
    A range of one kind's transactions, numbered from the oldest

    Attributes:
        start: The first transaction's number, from 0
        end: The number after the last transaction's
        txs: Oldest first
    """
    start: int
    end: int
    txs: List[Transaction]

class PoolDetailInfo(TypedDict):
    """
    Attributes:
        id: One-based pool ID, matching mempool.space's `id`
        link: Pool website URL
        addresses: Known payout addresses
        regexes: Coinbase tags, matched as case-insensitive substrings
        slug: URL-friendly pool identifier
        unique_id: Zero-based pool ID, matching mempool.space's `unique_id`
    """
    id: int
    name: str
    link: str
    addresses: List[Address]
    regexes: List[str]
    slug: PoolSlug
    unique_id: int

class PoolDetail(TypedDict):
    """
    Attributes:
        estimatedHashrate: Estimated hashrate over the last 24 hours, from the blocks mined (H/s)
        reportedHashrate: Self-reported hashrate (if available, H/s)
        avgBlockHealth: Mean match rate (percent) of all the pool's blocks this server holds an audit of; null when it holds none. Blocks without one are left out: audits start when the server first ran with them.
        totalReward: Total reward earned by this pool: coinbase output value of every block it mined (sats), as a decimal string
    """
    pool: PoolDetailInfo
    blockCount: PoolBlockCounts
    blockShare: PoolBlockShares
    estimatedHashrate: int
    reportedHashrate: Optional[int]
    avgBlockHealth: Optional[float]
    totalReward: str

class BlockExtras(TypedDict):
    """
    Extended block data matching mempool.space /api/v1/blocks extras

    Attributes:
        totalFees: Total fees in satoshis
        medianFee: Median effective (CPFP) fee rate in sat/vB, by vsize: the rate half the block's space paid at most (Bitcoin Core's `getblockstats` rule; mempool.space averages the middle 0.25% of a 4M WU block instead)
        feeRange: Effective (CPFP) fee rate range in sat/vB: [min, 10%, 25%, 50%, 75%, 90%, max], the percentiles of block space (vsize-weighted, as `medianFee`; mempool.space ranks transactions by count), max the higher of the 99th percentile and the highest rate in the block's first 2% of vsize, min the lower of the 1st percentile and the lowest rate in the last 2%, both among the transactions that paid (0 only when nobody paid)
        reward: Total block reward (subsidy + fees) in satoshis
        avgFee: Mean fee per non-coinbase transaction in satoshis, rounded down (0 without any)
        avgFeeRate: Average fee rate in whole sat/vB, rounded down: the fees over the virtual size of the transactions that pay them, as Bitcoin Core's `getblockstats` and mempool.space give it (0 in a block with its coinbase alone)
        coinbaseRaw: Raw coinbase transaction scriptsig as hex
        coinbaseAddress: Primary coinbase output address
        coinbaseAddresses: All coinbase output addresses
        coinbaseSignature: Coinbase output script in ASM format
        coinbaseSignatureAscii: Coinbase scriptsig with each byte read as the Unicode code point of the same value
        avgTxSize: Non-coinbase transaction bytes over the transaction count (coinbase included), rounded to 2 decimals
        totalInputs: Total number of inputs (excluding coinbase)
        totalOutputAmt: Total output amount in satoshis, coinbase excluded
        medianFeeAmt: Median fee amount in satoshis
        feePercentiles: Fee amount percentiles in satoshis: [min, 10%, 25%, 50%, 75%, 90%, max]
        segwitTotalSize: Total size of segwit transactions in bytes
        header: Raw 80-byte block header as hex
        utxoSetChange: UTXO set change as mempool.space and bitcoin-cli report it: total outputs minus total inputs, unspendable outputs (OP_RETURN) included, unlike `utxoSetSize`
        utxoSetSize: Total spendable UTXO set size at this height (excludes OP_RETURN and other unspendable outputs)
        totalInputAmt: Total input amount in satoshis
        virtualSize: Virtual size in vbytes: weight / 4, unrounded
        coinbaseBip54: Whether the coinbase follows BIP54 (its lock time is the height minus one and its input's sequence isn't final), from timestamp 1,771,507,776 on; null before
        sv2: Whether the block was built with Stratum V2, as its coinbase says: the tag after the height reads `Sv2/pool/miner/`, either name possibly empty (mempool.space's rule)
        firstSeen: Timestamp when the block was first seen (always null, not yet supported)
        orphans: Stale blocks at this height the server's node knows, each server's own
        matchRate: Match rate of this server's live pre-block observation; null for unaudited blocks.
        expectedFees: Base fees of this server's expected block, excluding coinbase.
        expectedWeight: Raw transaction weight of the expected block, excluding header and coinbase reserve.
        similarity: Matched expected weight plus actual coinbase weight, divided by expected plus coinbase.
        price: USD price at block height, null before the first price (block 74,641, August 2010)
    """
    totalFees: Sats
    medianFee: FeeRate
    feeRange: List[FeeRate]
    reward: Sats
    pool: Optional[BlockPool]
    avgFee: Sats
    avgFeeRate: int
    coinbaseRaw: Hex
    coinbaseAddress: Optional[Address]
    coinbaseAddresses: List[Address]
    coinbaseSignature: str
    coinbaseSignatureAscii: str
    avgTxSize: float
    totalInputs: int
    totalOutputs: int
    totalOutputAmt: Sats
    medianFeeAmt: Sats
    feePercentiles: List[Sats]
    segwitTotalTxs: int
    segwitTotalSize: int
    segwitTotalWeight: Weight
    header: Hex
    utxoSetChange: int
    utxoSetSize: int
    totalInputAmt: Sats
    virtualSize: float
    coinbaseBip54: Optional[bool]
    sv2: bool
    firstSeen: Optional[Timestamp]
    orphans: List[BlockOrphan]
    matchRate: Optional[float]
    expectedFees: Optional[Sats]
    expectedWeight: Optional[Weight]
    similarity: Optional[float]
    price: Optional[Dollars]

class BlockInfoV1(TypedDict):
    """
    Block information with extras, matching mempool.space /api/v1/blocks

    Attributes:
        id: Block hash
        timestamp: Block timestamp (Unix time)
        bits: Compact target (bits)
        size: Block size in bytes
        weight: Block weight in weight units
        previousblockhash: Hash of the previous block (null for the genesis block)
        mediantime: Median time of the last 11 blocks
        stale: Whether this block has been replaced by a longer chain
    """
    id: BlockHash
    height: Height
    version: int
    timestamp: Timestamp
    bits: int
    nonce: int
    difficulty: float
    merkle_root: MerkleNode
    tx_count: int
    size: int
    weight: Weight
    previousblockhash: Optional[BlockHash]
    mediantime: Timestamp
    stale: bool
    extras: BlockExtras

class _AddressValidationRequired(TypedDict):
    isvalid: bool

class AddressValidation(_AddressValidationRequired, total=False):
    """
    Attributes:
        address: The validated address
        scriptPubKey: The scriptPubKey in hex
        isscript: Whether the address is P2SH, P2WSH or P2TR
        witness_version: Witness version (0 for P2WPKH/P2WSH, 1 for P2TR, 2 to 16 for future versions; none for P2A)
        witness_program: Witness program in hex
        error_locations: Positions of the characters at fault in an invalid address (Bitcoin Core's), possibly none; omitted for valid ones
        error: Error message for invalid addresses
    """
    address: Optional[Address]
    scriptPubKey: Optional[Hex]
    isscript: Optional[bool]
    iswitness: Optional[bool]
    witness_version: Optional[int]
    witness_program: Optional[Hex]
    error_locations: Optional[List[int]]
    error: Optional[str]

class AddressStats(TypedDict):
    """
    Address information compatible with mempool.space API format.

    Attributes:
        address: Bitcoin address, or the hex public key of a P2PK output
        address_type: Output script type
        chain_stats: Statistics for confirmed transactions on the blockchain
        mempool_stats: Statistics for unconfirmed transactions in the mempool
        balance: Total current balance in satoshis, including pending (unconfirmed) mempool changes
    """
    address: Address
    address_type: OutputType
    chain_stats: AddressChainStats
    mempool_stats: AddressMempoolStats
    balance: Sats

class _AddressLookAlikeRequired(TypedDict):
    address: Address
    like: Address

class AddressLookAlike(_AddressLookAlikeRequired, total=False):
    """
    An address that starts and ends like another one: which of the two is genuine isn't known

    Attributes:
        address: The address in this transaction
        like: The address it looks like
        like_height: Height of the block of the oldest of these transactions that names `like`. Absent while that one waits in the mempool, and when `like` is the address asked for
    """
    like_height: Optional[Height]

class _AddressTxBriefRequired(TypedDict):
    txid: Txid
    look_alikes: List[AddressLookAlike]

class AddressTxBrief(_AddressTxBriefRequired, total=False):
    """
    One of an address's latest transactions: what it did to the address's balance, and the addresses in it that look like others

    Attributes:
        height: Height of its block. Absent while it waits in the mempool
        time: Time of its block. Absent while it waits in the mempool
        value: What the address received less what it spent (sats): negative when it spent more. Absent while what a waiting transaction spends is still being looked up
        paid_itself: `true` when the address only paid itself: every coin the transaction spends and every amount it pays is the address's own, those of 0 sats aside. It has less by the fee alone, which is `-value`. Absent otherwise
        look_alikes: Addresses in it that start and end like the one asked for, or like an address in another of these transactions. Those like the one asked for come first
    """
    height: Optional[Height]
    time: Optional[Timestamp]
    value: Optional[int]
    paid_itself: bool

class _AddressHistoryRequired(TypedDict):
    address: Address
    opening_sat: int
    closing_sat: int
    more: bool
    columns: List[str]
    rows: List[List[Any]]
    unit: dict[str, str]
    unfinished: dict
    waiting_left_out: int

class AddressHistory(_AddressHistoryRequired, total=False):
    """
    JSON response of `GET /api/address/{address}/history`: an address's payments, newest first, or oldest first with
    `order=oldest`.

    Attributes:
        opening_sat: The address's balance before the oldest row, in satoshis. `null` when it isn't known.
        closing_sat: The address's balance after the newest row, in satoshis: `opening_sat` plus every `change_sat`. `null` when it isn't known.
        more: Whether more rows of what was asked are left, older ones, or with `order=oldest` newer ones: ask again with `after_txid`, the last row's `txid`. Rows not in a block yet are all on one page: the first, or with `order=oldest` the last.
        columns: The name of each cell of a row.
        rows: One row per transaction that pays the address or spends from it, in the order asked, its cells in the order of `columns`. `null` is no value, never zero.
        unit: What each column holds, by its name.
        unfinished: The first rows, or with `order=oldest` the last, when their transactions aren't in a block yet: they can still change or go. `null` when every row is in a block.
        waiting_left_out: How many payments not in a block yet are left out of the page they belong on: all of them when there are more than 100, else 0. (Those an `end` leaves out aren't counted.)
        note: That payments not in a block yet are left out, when some are; how far off exchanges' prices Bitview's own can be, and where there is no price yet. Absent when none applies.
    """
    note: Optional[str]

class AddressHashPrefixMatches(TypedDict):
    """
    Attributes:
        prefix: The requested prefix, lowercased.
    """
    address_type: AddressOutputType
    prefix: str
    truncated: bool
    addresses: List[Address]

class _SeriesLeafWithSchemaRequired(TypedDict):
    name: SeriesName
    kind: str
    indexes: List[Index]
    nullable: List[Index]
    accumulation: Accumulation
    type: JsonType

class SeriesLeafWithSchema(_SeriesLeafWithSchemaRequired, total=False):
    """
    Series leaf with JSON Schema for client generation.

    Attributes:
        kind: The value type, by its schema's name (e.g., "Sats", "Ratio").
        nullable: Indexes whose values can be null: a missing value (e.g. a period before the first block) or an undefined one (e.g. NaN).
        description: Human-readable metric definition, when documented.
        accumulation: How its values combine over time: summed over a window, read at a point, or differenced across one.
        unit: What its values measure, when that isn't its value type's unit (e.g. dollars that are a price per bitcoin, not an amount). Without one here, the series' own page can still say more: over how many blocks, and which figure of them.
        type: What the values are on the wire.
    """
    description: Optional[str]
    unit: Optional[str]

class _SeriesInfoRequired(TypedDict):
    indexes: List[Index]
    nullable: List[Index]
    type: str
    accumulation: Accumulation

class SeriesInfo(_SeriesInfoRequired, total=False):
    """
    Attributes:
        description: Human-readable metric definition, when documented
        nullable: Indexes whose values can be null: a missing value (e.g. a period before the first block) or an undefined one (e.g. NaN)
        type: Value type (e.g. "Ratio", "Sats", "Cents")
        unit: What the values measure, when documented: the series' own unit, else its value type's (e.g. "A duration in days.")
        accumulation: How values combine over time: a `flow` sums over a window, a `level` is read at a point, and a `cumulative` series is already a running total, its flow the difference.
        aliases: The series' earlier ids, from renames: each answers as this id does (the same series, so the same meaning and unit)
    """
    description: Optional[str]
    unit: Optional[str]
    aliases: List[SeriesName]


# Each date-based index's buckets as (unit, size, phase): bucket i starts i * size - phase units
# after 2009-01-01 UTC, except that a month calendar's bucket 0 starts at January 2009.
_CALENDARS: Dict[str, Tuple[str, int, int]] = {
    'minute10': ('second', 600, 0),
    'minute30': ('second', 1800, 0),
    'hour1': ('second', 3600, 0),
    'hour4': ('second', 14400, 0),
    'hour12': ('second', 43200, 0),
    'day1': ('day', 1, 0),
    'day3': ('day', 3, 1),
    'week1': ('day', 7, 3),
    'month1': ('month', 1, 0),
    'month3': ('month', 3, 0),
    'month6': ('month', 6, 0),
    'year1': ('month', 12, 0),
    'year10': ('month', 120, 108),
}

# Each address type's payload length in bytes.
_ADDRESS_PAYLOAD_LENGTHS: Dict[str, int] = {
    'p2pk65': 65,
    'p2pk33': 33,
    'p2pkh': 20,
    'p2sh': 20,
    'p2wpkh': 20,
    'p2wsh': 32,
    'p2tr': 32,
    'p2a': 2,
}


class BitviewError(Exception):
    """A failed request: the HTTP status and the server's error code and message, when it sent them."""

    def __init__(self, message: str, status: Optional[int] = None, code: Optional[ErrorCode] = None):
        super().__init__(message)
        self.status = status
        self.code = code


def _response_error(status: int, data: bytes, url: str) -> BitviewError:
    """The server's error body as a BitviewError; a body this client can't read is named by its
    status and URL, and a redirect is one of these: the client follows none."""
    text = data.decode(errors="replace")
    try:
        detail = json.loads(text).get("error")
    except (ValueError, AttributeError):
        detail = None
    if not isinstance(detail, dict):
        detail = {}
    message = detail.get("message")
    return BitviewError(
        message if isinstance(message, str) else f"HTTP {status} from {url}",
        status,
        detail.get("code"),
    )


def _json(status: int, data: bytes, path: str, or_none: bool = False) -> Any:
    """The decoded JSON. A 204 (no content) raises, or reads as `None` if `or_none`."""
    if status != 204:
        return json.loads(data)
    if or_none:
        return None
    raise BitviewError(f"{path}: 204, no content", status)


def _segment(value: Any) -> str:
    """A path segment, percent-encoded so `/`, `?` or `#` in a value stay inside it."""
    return quote(str(value), safe='')


# How long a server that is gone is passed over: a misconfigured `bitview-origin` costs at most one
# retried request per period, and a restarted server is taken back after it.
_REFUSE_SECONDS = 600.0


class BitviewClientBase:
    """When several servers answer one URL, each names itself in `bitview-origin` on what no cache
    keeps and the requests after go to it, so what one server minted (a diff's `since`) stays with
    it. A success a cache keeps (`immutable`), or whatever a named answer says, 5xx included, is
    the server's own and goes to the caller; a server that fails to answer (network, timeout) or
    answers anything else without the header is gone: it is passed over and a GET goes through the
    configured URL again. A POST is never sent twice."""

    def __init__(self, base_url: str, timeout: float = 30.0):
        self._base = base_url.rstrip('/')
        self._timeout = timeout
        self._pinned: Optional[str] = None
        self._refused: Dict[str, float] = {}
        self._conn: Optional[Union[HTTPSConnection, HTTPConnection]] = None
        self._conn_server: Optional[str] = None

    def _exchange(
        self,
        server: str,
        method: str,
        path: str,
        body: Optional[str],
        content_type: Optional[str],
    ) -> Tuple[int, bytes, Optional[str], bool]:
        """One request to `server`: its status, body, the server it names and whether a cache
        keeps it. A failed exchange closes the connection, which `http.client`
        would otherwise leave mid-request for every later call. A GET goes on the kept connection;
        one the server has since closed fails without the server being down, so that failure (the
        peer's reset or close) is retried once on a fresh connection. A POST takes a fresh
        connection: the same failure there may come after the server got it, so it isn't resent."""
        parsed = urlparse(server)
        headers = {"Accept-Encoding": "gzip"}
        if content_type:
            headers["Content-Type"] = content_type
        while True:
            reused = method == "GET" and self._conn is not None and self._conn_server == server
            try:
                if not reused:
                    self.close()
                    kind = HTTPSConnection if parsed.scheme == 'https' else HTTPConnection
                    self._conn = kind(parsed.netloc, timeout=self._timeout)
                    self._conn_server = server
                self._conn.request(method, parsed.path + path, body=body, headers=headers)
                res = self._conn.getresponse()
                data = res.read()
                if res.getheader("Content-Encoding") == "gzip":
                    data = gzip.decompress(data)
                policy = res.getheader("CDN-Cache-Control") or res.getheader("Cache-Control") or ""
                return res.status, data, res.getheader("bitview-origin"), "immutable" in policy
            except (HTTPException, OSError) as e:
                self.close()
                if not (reused and isinstance(e, (ConnectionResetError, BrokenPipeError))):
                    raise BitviewError(str(e)) from e

    def _request(
        self,
        method: str,
        path: str,
        body: Optional[str] = None,
        content_type: Optional[str] = None,
    ) -> Tuple[int, bytes]:
        """`path` from the pinned server, else the configured URL; any answer but a 2xx raises."""
        pinned = self._pinned
        server = pinned or self._base
        failure = None
        try:
            status, data, origin, kept = self._exchange(server, method, path, body, content_type)
        except BitviewError as e:
            if not pinned:
                raise
            failure = e
        ok = not failure and 200 <= status < 300
        if pinned and (failure or not (origin or (ok and kept))):
            self._refused[pinned] = monotonic() + _REFUSE_SECONDS
            self._pinned = None
            if method == "GET":
                return self._request(method, path, body, content_type)
            if failure:
                raise failure
        # A name a cache kept may be of a server that has since left.
        self._follow(None if kept else origin)
        if not ok:
            raise _response_error(status, data, server + path)
        return status, data

    def _follow(self, origin: Optional[str]) -> None:
        """Pin the server an answer names, unless it's the configured URL or refused."""
        origin = origin.rstrip('/') if origin else None
        if not origin or not origin.startswith(("https://", "http://")):
            return
        if origin == self._base:
            self._pinned = None
        elif self._refused.get(origin, 0.0) <= monotonic():
            self._pinned = origin

    def get(self, path: str) -> bytes:
        return self._request("GET", path)[1]

    def get_json(self, path: str) -> Any:
        return _json(*self._request("GET", path), path)

    def get_json_or_none(self, path: str) -> Any:
        """`get_json` reading a 204 (no content) as `None`."""
        return _json(*self._request("GET", path), path, or_none=True)

    def get_text(self, path: str) -> str:
        return self.get(path).decode()

    def post(self, path: str, body: str = "", content_type: Optional[str] = None) -> bytes:
        return self._request("POST", path, body, content_type)[1]

    def post_json(self, path: str, body: str = "", content_type: Optional[str] = None) -> Any:
        return _json(*self._request("POST", path, body, content_type), path)

    def post_text(self, path: str, body: str = "", content_type: Optional[str] = None) -> str:
        return self.post(path, body, content_type).decode()

    def close(self) -> None:
        if self._conn:
            self._conn.close()
            self._conn = None
            self._conn_server = None

    def __enter__(self) -> BitviewClientBase:
        return self

    def __exit__(self, exc_type: Optional[type], exc_val: Optional[BaseException], exc_tb: Optional[Any]) -> None:
        self.close()


_MASK_64 = (1 << 64) - 1
# RapidHash v3's secrets 1 and 2: the only ones payloads of at most 65 bytes reach.
_RAPIDHASH_SECRET_1 = 0x8bb84b93962eacc9
_RAPIDHASH_SECRET_2 = 0x4b33a62ed433d4a3


def _u64(value: int) -> int:
    return value & _MASK_64


def _rapid_mix(left: int, right: int) -> int:
    result = _u64(left) * _u64(right)
    return _u64(result) ^ _u64(result >> 64)


def _rapid_mum(left: int, right: int) -> Tuple[int, int]:
    result = _u64(left) * _u64(right)
    return _u64(result), _u64(result >> 64)


def _rapid_hash_seed(seed: int) -> int:
    return _u64(seed ^ _rapid_mix(seed ^ _RAPIDHASH_SECRET_2, _RAPIDHASH_SECRET_1))


_RAPIDHASH_SEED = _rapid_hash_seed(0)


def _read_u32(data: bytes, offset: int) -> int:
    return int.from_bytes(data[offset:offset + 4], "little")


def _read_u64(data: bytes, offset: int) -> int:
    return int.from_bytes(data[offset:offset + 8], "little")


def _rapid_hash_v3(payload: Union[bytes, bytearray, memoryview]) -> int:
    data = bytes(payload)
    length = len(data)
    if length == 0:
        raise ValueError("Expected a non-empty address payload")
    if length > 65:
        raise ValueError("Expected at most 65 address payload bytes")

    seed = _RAPIDHASH_SEED
    a = 0
    b = 0

    if length <= 16:
        if length >= 4:
            seed ^= length
            if length >= 8:
                a ^= _read_u64(data, 0)
                b ^= _read_u64(data, length - 8)
            else:
                a ^= _read_u32(data, 0)
                b ^= _read_u32(data, length - 4)
        else:
            a ^= (data[0] << 45) | data[length - 1]
            b ^= data[length >> 1]
        remainder = length
    else:
        seed = _rapid_mix(_read_u64(data, 0) ^ _RAPIDHASH_SECRET_2, _read_u64(data, 8) ^ seed)
        if length > 32:
            seed = _rapid_mix(_read_u64(data, 16) ^ _RAPIDHASH_SECRET_2, _read_u64(data, 24) ^ seed)
            if length > 48:
                seed = _rapid_mix(_read_u64(data, 32) ^ _RAPIDHASH_SECRET_1, _read_u64(data, 40) ^ seed)
                if length > 64:
                    seed = _rapid_mix(_read_u64(data, 48) ^ _RAPIDHASH_SECRET_1, _read_u64(data, 56) ^ seed)
        remainder = length
        a ^= _read_u64(data, length - 16) ^ remainder
        b ^= _read_u64(data, length - 8)

    a ^= _RAPIDHASH_SECRET_1
    b ^= seed
    a, b = _rapid_mum(a, b)
    return _rapid_mix(a ^ 0xaaaaaaaaaaaaaaaa, b ^ _RAPIDHASH_SECRET_1 ^ remainder)


def _validate_hash_prefix_nibbles(nibbles: int) -> None:
    if isinstance(nibbles, bool) or not isinstance(nibbles, int) or nibbles < 1 or nibbles > 16:
        raise ValueError("Expected hash-prefix length from 1 to 16 hex nibbles")


def _validate_address_payload_for_type(address_type: AddressOutputType, payload: Union[bytes, bytearray, memoryview]) -> None:
    length = len(bytes(payload))
    expected = _ADDRESS_PAYLOAD_LENGTHS.get(address_type)
    if expected is None:
        raise ValueError(f"Unsupported address type for address payload hash-prefix: {address_type}")
    if length != expected:
        raise ValueError(f"Expected {address_type} address payload length {expected} bytes")


def address_payload_hash_prefix(payload: Union[bytes, bytearray, memoryview], nibbles: int) -> str:
    """Compute the RapidHash v3 hash-prefix used by `/api/address/hash-prefix/{address_type}/{prefix}`."""
    _validate_hash_prefix_nibbles(nibbles)
    return f"{_rapid_hash_v3(payload):016x}"[:nibbles]


# Date conversion, mirroring the server's indexes (`_CALENDARS`): UTC, from 2009-01-01
_EPOCH = datetime(2009, 1, 1, tzinfo=timezone.utc)
_EPOCH_DATE = _EPOCH.date()


def _calendar(index: str) -> Tuple[str, int, int]:
    calendar = _CALENDARS.get(index)
    if calendar is None:
        raise ValueError(f"{index} is not a date-based index; for its rows between two dates, use [start:end]")
    return calendar


def _index_to_date(index: str, i: int) -> Union[date, datetime]:
    """The start of bucket `i`: a UTC datetime for sub-daily indexes, a date otherwise. Raises
    ValueError for an index without a date calendar."""
    unit, size, phase = _calendar(index)
    if unit == 'second':
        return _EPOCH + timedelta(seconds=i * size)
    if unit == 'day':
        return _EPOCH_DATE + timedelta(days=i * size - phase)
    months = i * size - phase if i else 0
    return date(2009 + months // 12, months % 12 + 1, 1)


def _date_to_index(index: str, d: Union[date, datetime]) -> int:
    """Returns the floor index (latest index whose date is <= the given date).
    For sub-day indexes (minute*, hour*), a plain date is treated as midnight UTC.
    Raises ValueError for dates before the index's first date (2009-01-01; day3's is 2008-12-31, week1's 2008-12-29).
    """
    unit, size, phase = _calendar(index)
    if unit == 'second':
        if isinstance(d, datetime):
            dt = d if d.tzinfo else d.replace(tzinfo=timezone.utc)
        else:
            dt = datetime(d.year, d.month, d.day, tzinfo=timezone.utc)
        if dt < _EPOCH:
            raise ValueError("date is before the first index (2009-01-01)")
        return int((dt - _EPOCH).total_seconds()) // size
    if isinstance(d, datetime):
        d = (d.astimezone(timezone.utc) if d.tzinfo else d).date()
    first = _index_to_date(index, 0)
    if d < first:
        raise ValueError(f"date is before the first {index} date ({first})")
    if unit == 'day':
        return ((d - _EPOCH_DATE).days + phase) // size
    return ((d.year - 2009) * 12 + d.month - 1 + phase) // size


def _frame(library: str, **columns: List[Any]) -> Any:
    """The columns as a DataFrame of Pandas or Polars, imported only here: the client needs neither."""
    try:
        module = import_module(library)
    except ImportError:
        raise ImportError(f"{library} is required: pip install {library}")
    return module.DataFrame(columns)


@dataclass
class SeriesData(Generic[T]):
    """Always int-indexed; a value is None where it is missing or undefined."""
    version: int
    index: Index
    type: str
    start: int
    end: int
    data: List[T]
    #: Of a series a bulk answer couldn't give, why: reading anything else here raises it.
    error: Optional[ItemError] = None

    @property
    def is_date_based(self) -> bool:
        return self.index in _CALENDARS

    def indexes(self) -> List[int]:
        return list(range(self.start, self.end))

    def keys(self) -> List[int]:
        """Alias for indexes()."""
        return self.indexes()

    def items(self) -> List[Tuple[int, T]]:
        return list(zip(range(self.start, self.end), self.data))

    def to_dict(self) -> Dict[int, T]:
        return dict(zip(range(self.start, self.end), self.data))

    def __iter__(self) -> Iterator[Tuple[int, T]]:
        return zip(range(self.start, self.end), self.data)

    def __len__(self) -> int:
        return len(self.data)

    def to_polars(self) -> pl.DataFrame:
        """Convert to Polars DataFrame with 'index' and 'value' columns."""
        return _frame("polars", index=self.indexes(), value=self.data)

    def to_pandas(self) -> pd.DataFrame:
        """Convert to Pandas DataFrame with 'index' and 'value' columns."""
        return _frame("pandas", index=self.indexes(), value=self.data)


@dataclass
class DateSeriesData(SeriesData[T]):
    def dates(self) -> List[Union[date, datetime]]:
        """Get dates for the index range. Returns datetime for sub-daily indexes, date for daily+."""
        return [_index_to_date(self.index, i) for i in range(self.start, self.end)]

    def date_items(self) -> List[Tuple[Union[date, datetime], T]]:
        return list(zip(self.dates(), self.data))

    def to_date_dict(self) -> Dict[Union[date, datetime], T]:
        return dict(zip(self.dates(), self.data))

    def to_polars(self, with_dates: bool = True) -> pl.DataFrame:
        """Columns 'date' and 'value', or 'index' and 'value' with with_dates=False."""
        if with_dates:
            return _frame("polars", date=self.dates(), value=self.data)
        return super().to_polars()

    def to_pandas(self, with_dates: bool = True) -> pd.DataFrame:
        """Columns 'date' and 'value', or 'index' and 'value' with with_dates=False."""
        if with_dates:
            return _frame("pandas", date=self.dates(), value=self.data)
        return super().to_pandas()


AnySeriesData = SeriesData[Any]
AnyDateSeriesData = DateSeriesData[Any]


def _series_data(raw: Dict[str, Any]) -> AnySeriesData:
    """Series data with its helpers (and dates, for a date-based index), from the answer's own fields:
    one the server adds is left out, one it drops is None."""
    cls = DateSeriesData if raw['index'] in _CALENDARS else SeriesData
    return cls(**{field.name: raw.get(field.name) for field in fields(cls)})


class _RefusedSeries(SeriesData[Any]):
    """An item of a bulk answer the server couldn't give: it has none of the fields but `error`, and raises it when one is read."""

    def __init__(self, error: ItemError):
        self.error = error

    def __getattr__(self, name: str) -> Any:
        if name.startswith("__") or self.error is None:
            raise AttributeError(name)
        raise BitviewError(self.error["message"], code=self.error["code"])

    def __repr__(self) -> str:
        return f"SeriesData(error={self.error!r})"


def _series_item(raw: Dict[str, Any]) -> AnySeriesData:
    return _RefusedSeries(raw["error"]) if "error" in raw else _series_data(raw)


_Bound = Union[int, date, datetime]


def _bound(bound: _Bound) -> str:
    """A range's start or end as the server reads it; a datetime without a time zone is UTC."""
    if isinstance(bound, datetime):
        if bound.tzinfo:
            bound = bound.astimezone(timezone.utc).replace(tzinfo=None)
        return f"{bound.isoformat()}Z"
    return str(bound)


class _EndpointConfig:
    client: BitviewClient
    name: str
    index: Index
    start: Optional[_Bound]
    end: Optional[_Bound]
    limit: Optional[int]

    def __init__(self, client: BitviewClient, name: str, index: Index,
                 start: Optional[_Bound] = None, end: Optional[_Bound] = None,
                 limit: Optional[int] = None):
        self.client = client
        self.name = name
        self.index = index
        self.start = start
        self.end = end
        self.limit = limit

    def path(self) -> str:
        return f"/api/series/{_segment(self.name)}/{self.index}"

    def _build_path(self, format: Optional[str] = None) -> str:
        params: List[Tuple[str, Any]] = []
        if self.start is not None:
            params.append(("start", _bound(self.start)))
        if self.end is not None:
            params.append(("end", _bound(self.end)))
        if self.limit is not None:
            params.append(("limit", self.limit))
        if format is not None:
            params.append(("format", format))
        query = urlencode(params)
        path = self.path()
        return f"{path}?{query}" if query else path

    def _new(self, start: Optional[_Bound] = None, end: Optional[_Bound] = None,
             limit: Optional[int] = None) -> _EndpointConfig:
        """Counted selections pass `limit`: the server ends them after resolving a negative start."""
        return _EndpointConfig(self.client, self.name, self.index, start, end, limit)

    def _at(self, key: Union[int, slice, date, datetime]) -> _EndpointConfig:
        """One row, or a contiguous range: a step is rejected, not ignored."""
        if isinstance(key, date):
            key = _date_to_index(self.index, key)
        if isinstance(key, int):
            return self._new(key, limit=1)
        if key.step not in (None, 1):
            raise ValueError("series slices do not support a step")
        return self._new(self._row(key.start), self._row(key.stop))

    def _row(self, bound: Optional[_Bound]) -> Optional[_Bound]:
        """A date as its row. `height` and the epochs have no calendar to work it out from: there the server finds it."""
        if isinstance(bound, date) and self.index in _CALENDARS:
            return _date_to_index(self.index, bound)
        return bound

    def get_series(self) -> Any:
        return _series_data(self.client.get_json(self._build_path()))

    def get_csv(self) -> str:
        return self.client.get_text(self._build_path(format='csv'))

    def get_len(self) -> int:
        return self.client.get_series_len(self.name, self.index)

    def get_version(self) -> Version:
        return self.client.get_series_version(self.name, self.index)


class RangeBuilder(Generic[T]):
    """Builder with a selection (one item or a range) specified."""

    def __init__(self, config: _EndpointConfig):
        self._config = config

    def fetch(self) -> SeriesData[T]:
        return self._config.get_series()

    def fetch_csv(self) -> str:
        return self._config.get_csv()


class SkippedBuilder(RangeBuilder[T]):
    """After skip(n): take() sets a count; fetch() reads from the skipped position to the end."""

    def take(self, n: int) -> RangeBuilder[T]:
        return RangeBuilder(self._config._new(self._config.start, limit=n))


class DateRangeBuilder(RangeBuilder[T]):
    def fetch(self) -> DateSeriesData[T]:
        return self._config.get_series()


class DateSkippedBuilder(SkippedBuilder[T]):
    def take(self, n: int) -> DateRangeBuilder[T]:
        return DateRangeBuilder(self._config._new(self._config.start, limit=n))
    def fetch(self) -> DateSeriesData[T]:
        return self._config.get_series()


class SeriesEndpoint(Generic[T]):
    """Builder for series endpoint queries by position; a range's ends can be dates on `height` and the epochs.

    Examples:
        data = endpoint.fetch()
        data = endpoint[5].fetch()
        data = endpoint[:10].fetch()
        data = endpoint[date(2024, 1, 1):date(2024, 1, 2)].fetch()
        data = endpoint.head(20).fetch()
        data = endpoint.skip(100).take(10).fetch()
    """

    def __init__(self, client: BitviewClient, name: str, index: Index):
        self._config = _EndpointConfig(client, name, index)

    def __getitem__(self, key: Union[int, slice]) -> RangeBuilder[T]:
        return RangeBuilder(self._config._at(key))

    def head(self, n: int = 10) -> RangeBuilder[T]:
        return RangeBuilder(self._config._new(end=n))

    def tail(self, n: int = 10) -> RangeBuilder[T]:
        return RangeBuilder(self._config._new(end=0) if n == 0 else self._config._new(start=-n))

    def skip(self, n: int) -> SkippedBuilder[T]:
        return SkippedBuilder(self._config._new(start=n))

    def fetch(self) -> SeriesData[T]:
        """Fetch all data."""
        return self._config.get_series()

    def fetch_csv(self) -> str:
        """Fetch all data as CSV."""
        return self._config.get_csv()

    def len(self) -> int:
        """Total number of data points for this series."""
        return self._config.get_len()

    def version(self) -> Version:
        return self._config.get_version()

    def path(self) -> str:
        return self._config.path()


class DateSeriesEndpoint(SeriesEndpoint[T]):
    """Builder for series endpoint queries with date-based indexing.

    Accepts dates in __getitem__ and returns DateSeriesData from fetch().

    Examples:
        data = endpoint[date(2020, 1, 1)].fetch()
        data = endpoint[date(2020, 1, 1):date(2023, 1, 1)].fetch()
    """

    def __getitem__(self, key: Union[int, slice, date, datetime]) -> DateRangeBuilder[T]:
        return DateRangeBuilder(self._config._at(key))

    def head(self, n: int = 10) -> DateRangeBuilder[T]:
        return DateRangeBuilder(self._config._new(end=n))

    def tail(self, n: int = 10) -> DateRangeBuilder[T]:
        return DateRangeBuilder(self._config._new(end=0) if n == 0 else self._config._new(start=-n))

    def skip(self, n: int) -> DateSkippedBuilder[T]:
        return DateSkippedBuilder(self._config._new(start=n))

    def fetch(self) -> DateSeriesData[T]:
        """Fetch all data."""
        return self._config.get_series()


AnySeriesEndpoint = SeriesEndpoint[Any]
AnyDateSeriesEndpoint = DateSeriesEndpoint[Any]


class SeriesPattern(Protocol[T]):
    @property
    def name(self) -> str:
        ...

    def indexes(self) -> List[str]:
        ...

    def get(self, index: Index) -> Optional[SeriesEndpoint[T]]:
        """Get an endpoint builder for a specific index, if supported."""
        ...


_i1 = ('minute10', 'minute30', 'hour1', 'hour4', 'hour12', 'day1', 'day3', 'week1', 'month1', 'month3', 'month6', 'year1', 'year10', 'halving_epoch', 'difficulty_epoch', 'height')
_i2 = ('minute10', 'minute30', 'hour1', 'hour4', 'hour12', 'day1', 'day3', 'week1', 'month1', 'month3', 'month6', 'year1', 'year10', 'halving_epoch', 'difficulty_epoch', 'height')
_i3 = ('minute10', 'minute30', 'hour1', 'hour4', 'hour12', 'day1', 'day3', 'week1', 'month1', 'month3', 'month6', 'year1', 'year10', 'halving_epoch', 'difficulty_epoch', 'height')
_i4 = ('minute10', 'minute30', 'hour1', 'hour4', 'hour12', 'day1', 'day3', 'week1', 'month1', 'month3', 'month6', 'year1', 'year10', 'halving_epoch', 'difficulty_epoch')
_i5 = ('minute10', 'minute30', 'hour1', 'hour4', 'hour12', 'day1', 'day3', 'week1', 'month1', 'month3', 'month6', 'year1', 'year10', 'halving_epoch', 'difficulty_epoch')
_i6 = ('minute10', 'minute30', 'hour1', 'hour4', 'hour12', 'day1', 'day3', 'week1', 'month1', 'month3', 'month6', 'year1', 'year10', 'halving_epoch', 'difficulty_epoch')
_i7 = ('minute10', 'minute30', 'hour1', 'hour4', 'hour12', 'day1', 'day3', 'week1', 'month1', 'month3', 'month6', 'year1', 'year10', 'halving_epoch', 'difficulty_epoch')
_i8 = ('day1', 'week1', 'month1', 'year1', 'height')
_i9 = ('day1', 'height')
_i10 = ('minute10',)
_i11 = ('minute30',)
_i12 = ('hour1',)
_i13 = ('hour4',)
_i14 = ('hour12',)
_i15 = ('day1',)
_i16 = ('day3',)
_i17 = ('week1',)
_i18 = ('month1',)
_i19 = ('month3',)
_i20 = ('month6',)
_i21 = ('year1',)
_i22 = ('year10',)
_i23 = ('halving_epoch',)
_i24 = ('difficulty_epoch',)
_i25 = ('height',)
_i26 = ('height',)
_i27 = ('tx_index',)
_i28 = ('txin_index',)
_i29 = ('txin_index',)
_i30 = ('txout_index',)
_i31 = ('txout_index',)
_i32 = ('empty_script_output_index',)
_i33 = ('op_return_output_index',)
_i34 = ('p2a_address_index',)
_i35 = ('p2ms_output_index',)
_i36 = ('p2pk33_address_index',)
_i37 = ('p2pk65_address_index',)
_i38 = ('p2pkh_address_index',)
_i39 = ('p2sh_address_index',)
_i40 = ('p2tr_address_index',)
_i41 = ('p2wpkh_address_index',)
_i42 = ('p2wsh_address_index',)
_i43 = ('unknown_script_output_index',)

def _endpoint(c: BitviewClient, n: str, i: Index) -> Union[SeriesEndpoint[Any], DateSeriesEndpoint[Any]]:
    """The endpoint for any index: with date helpers for a date-based one."""
    return DateSeriesEndpoint(c, n, i) if i in _CALENDARS else SeriesEndpoint(c, n, i)

class _SeriesPattern1By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def minute10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute10')
    def minute30(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute30')
    def hour1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour1')
    def hour4(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour4')
    def hour12(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour12')
    def day1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day1')
    def day3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day3')
    def week1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'week1')
    def month1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month1')
    def month3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month3')
    def month6(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month6')
    def year1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year1')
    def year10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year10')
    def halving_epoch(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'halving_epoch')
    def difficulty_epoch(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'difficulty_epoch')
    def height(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'height')

class SeriesPattern1(Generic[T]):
    by: _SeriesPattern1By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern1By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i1)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[Optional[T]], DateSeriesEndpoint[Optional[T]]]]: return _endpoint(self.by._c, self._n, index) if index in _i1 else None

class _SeriesPattern2By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def minute10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute10')
    def minute30(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute30')
    def hour1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour1')
    def hour4(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour4')
    def hour12(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour12')
    def day1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day1')
    def day3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day3')
    def week1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'week1')
    def month1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month1')
    def month3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month3')
    def month6(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month6')
    def year1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year1')
    def year10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year10')
    def halving_epoch(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'halving_epoch')
    def difficulty_epoch(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'difficulty_epoch')
    def height(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'height')

class SeriesPattern2(Generic[T]):
    by: _SeriesPattern2By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern2By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i2)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[Optional[T]], DateSeriesEndpoint[Optional[T]]]]: return _endpoint(self.by._c, self._n, index) if index in _i2 else None

class _SeriesPattern3By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def minute10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute10')
    def minute30(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute30')
    def hour1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour1')
    def hour4(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour4')
    def hour12(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour12')
    def day1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day1')
    def day3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day3')
    def week1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'week1')
    def month1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month1')
    def month3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month3')
    def month6(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month6')
    def year1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year1')
    def year10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year10')
    def halving_epoch(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'halving_epoch')
    def difficulty_epoch(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'difficulty_epoch')
    def height(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'height')

class SeriesPattern3(Generic[T]):
    by: _SeriesPattern3By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern3By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i3)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[Optional[T]], DateSeriesEndpoint[Optional[T]]]]: return _endpoint(self.by._c, self._n, index) if index in _i3 else None

class _SeriesPattern4By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def minute10(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'minute10')
    def minute30(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'minute30')
    def hour1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'hour1')
    def hour4(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'hour4')
    def hour12(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'hour12')
    def day1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'day1')
    def day3(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'day3')
    def week1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'week1')
    def month1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'month1')
    def month3(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'month3')
    def month6(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'month6')
    def year1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'year1')
    def year10(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'year10')
    def halving_epoch(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'halving_epoch')
    def difficulty_epoch(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'difficulty_epoch')

class SeriesPattern4(Generic[T]):
    by: _SeriesPattern4By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern4By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i4)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i4 else None

class _SeriesPattern5By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def minute10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute10')
    def minute30(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute30')
    def hour1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour1')
    def hour4(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour4')
    def hour12(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour12')
    def day1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day1')
    def day3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day3')
    def week1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'week1')
    def month1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month1')
    def month3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month3')
    def month6(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month6')
    def year1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year1')
    def year10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year10')
    def halving_epoch(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'halving_epoch')
    def difficulty_epoch(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'difficulty_epoch')

class SeriesPattern5(Generic[T]):
    by: _SeriesPattern5By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern5By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i5)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[Optional[T]], DateSeriesEndpoint[Optional[T]]]]: return _endpoint(self.by._c, self._n, index) if index in _i5 else None

class _SeriesPattern6By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def minute10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute10')
    def minute30(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute30')
    def hour1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour1')
    def hour4(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour4')
    def hour12(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour12')
    def day1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day1')
    def day3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day3')
    def week1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'week1')
    def month1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month1')
    def month3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month3')
    def month6(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month6')
    def year1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year1')
    def year10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year10')
    def halving_epoch(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'halving_epoch')
    def difficulty_epoch(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'difficulty_epoch')

class SeriesPattern6(Generic[T]):
    by: _SeriesPattern6By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern6By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i6)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[Optional[T]], DateSeriesEndpoint[Optional[T]]]]: return _endpoint(self.by._c, self._n, index) if index in _i6 else None

class _SeriesPattern7By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def minute10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute10')
    def minute30(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'minute30')
    def hour1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour1')
    def hour4(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour4')
    def hour12(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'hour12')
    def day1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day1')
    def day3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'day3')
    def week1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'week1')
    def month1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month1')
    def month3(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month3')
    def month6(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'month6')
    def year1(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year1')
    def year10(self) -> DateSeriesEndpoint[Optional[T]]: return DateSeriesEndpoint(self._c, self._n, 'year10')
    def halving_epoch(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'halving_epoch')
    def difficulty_epoch(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'difficulty_epoch')

class SeriesPattern7(Generic[T]):
    by: _SeriesPattern7By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern7By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i7)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[Optional[T]], DateSeriesEndpoint[Optional[T]]]]: return _endpoint(self.by._c, self._n, index) if index in _i7 else None

class _SeriesPattern8By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def day1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'day1')
    def week1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'week1')
    def month1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'month1')
    def year1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'year1')
    def height(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'height')

class SeriesPattern8(Generic[T]):
    by: _SeriesPattern8By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern8By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i8)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i8 else None

class _SeriesPattern9By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def day1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'day1')
    def height(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'height')

class SeriesPattern9(Generic[T]):
    by: _SeriesPattern9By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern9By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i9)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i9 else None

class _SeriesPattern10By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def minute10(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'minute10')

class SeriesPattern10(Generic[T]):
    by: _SeriesPattern10By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern10By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i10)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i10 else None

class _SeriesPattern11By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def minute30(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'minute30')

class SeriesPattern11(Generic[T]):
    by: _SeriesPattern11By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern11By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i11)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i11 else None

class _SeriesPattern12By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def hour1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'hour1')

class SeriesPattern12(Generic[T]):
    by: _SeriesPattern12By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern12By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i12)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i12 else None

class _SeriesPattern13By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def hour4(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'hour4')

class SeriesPattern13(Generic[T]):
    by: _SeriesPattern13By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern13By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i13)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i13 else None

class _SeriesPattern14By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def hour12(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'hour12')

class SeriesPattern14(Generic[T]):
    by: _SeriesPattern14By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern14By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i14)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i14 else None

class _SeriesPattern15By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def day1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'day1')

class SeriesPattern15(Generic[T]):
    by: _SeriesPattern15By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern15By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i15)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i15 else None

class _SeriesPattern16By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def day3(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'day3')

class SeriesPattern16(Generic[T]):
    by: _SeriesPattern16By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern16By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i16)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i16 else None

class _SeriesPattern17By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def week1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'week1')

class SeriesPattern17(Generic[T]):
    by: _SeriesPattern17By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern17By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i17)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i17 else None

class _SeriesPattern18By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def month1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'month1')

class SeriesPattern18(Generic[T]):
    by: _SeriesPattern18By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern18By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i18)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i18 else None

class _SeriesPattern19By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def month3(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'month3')

class SeriesPattern19(Generic[T]):
    by: _SeriesPattern19By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern19By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i19)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i19 else None

class _SeriesPattern20By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def month6(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'month6')

class SeriesPattern20(Generic[T]):
    by: _SeriesPattern20By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern20By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i20)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i20 else None

class _SeriesPattern21By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def year1(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'year1')

class SeriesPattern21(Generic[T]):
    by: _SeriesPattern21By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern21By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i21)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i21 else None

class _SeriesPattern22By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def year10(self) -> DateSeriesEndpoint[T]: return DateSeriesEndpoint(self._c, self._n, 'year10')

class SeriesPattern22(Generic[T]):
    by: _SeriesPattern22By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern22By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i22)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i22 else None

class _SeriesPattern23By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def halving_epoch(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'halving_epoch')

class SeriesPattern23(Generic[T]):
    by: _SeriesPattern23By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern23By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i23)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i23 else None

class _SeriesPattern24By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def difficulty_epoch(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'difficulty_epoch')

class SeriesPattern24(Generic[T]):
    by: _SeriesPattern24By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern24By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i24)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i24 else None

class _SeriesPattern25By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def height(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'height')

class SeriesPattern25(Generic[T]):
    by: _SeriesPattern25By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern25By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i25)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i25 else None

class _SeriesPattern26By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def height(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'height')

class SeriesPattern26(Generic[T]):
    by: _SeriesPattern26By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern26By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i26)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[Optional[T]], DateSeriesEndpoint[Optional[T]]]]: return _endpoint(self.by._c, self._n, index) if index in _i26 else None

class _SeriesPattern27By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def tx_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'tx_index')

class SeriesPattern27(Generic[T]):
    by: _SeriesPattern27By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern27By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i27)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i27 else None

class _SeriesPattern28By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def txin_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'txin_index')

class SeriesPattern28(Generic[T]):
    by: _SeriesPattern28By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern28By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i28)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i28 else None

class _SeriesPattern29By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def txin_index(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'txin_index')

class SeriesPattern29(Generic[T]):
    by: _SeriesPattern29By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern29By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i29)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[Optional[T]], DateSeriesEndpoint[Optional[T]]]]: return _endpoint(self.by._c, self._n, index) if index in _i29 else None

class _SeriesPattern30By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def txout_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'txout_index')

class SeriesPattern30(Generic[T]):
    by: _SeriesPattern30By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern30By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i30)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i30 else None

class _SeriesPattern31By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def txout_index(self) -> SeriesEndpoint[Optional[T]]: return SeriesEndpoint(self._c, self._n, 'txout_index')

class SeriesPattern31(Generic[T]):
    by: _SeriesPattern31By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern31By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i31)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[Optional[T]], DateSeriesEndpoint[Optional[T]]]]: return _endpoint(self.by._c, self._n, index) if index in _i31 else None

class _SeriesPattern32By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def empty_script_output_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'empty_script_output_index')

class SeriesPattern32(Generic[T]):
    by: _SeriesPattern32By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern32By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i32)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i32 else None

class _SeriesPattern33By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def op_return_output_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'op_return_output_index')

class SeriesPattern33(Generic[T]):
    by: _SeriesPattern33By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern33By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i33)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i33 else None

class _SeriesPattern34By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def p2a_address_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'p2a_address_index')

class SeriesPattern34(Generic[T]):
    by: _SeriesPattern34By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern34By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i34)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i34 else None

class _SeriesPattern35By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def p2ms_output_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'p2ms_output_index')

class SeriesPattern35(Generic[T]):
    by: _SeriesPattern35By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern35By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i35)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i35 else None

class _SeriesPattern36By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def p2pk33_address_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'p2pk33_address_index')

class SeriesPattern36(Generic[T]):
    by: _SeriesPattern36By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern36By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i36)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i36 else None

class _SeriesPattern37By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def p2pk65_address_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'p2pk65_address_index')

class SeriesPattern37(Generic[T]):
    by: _SeriesPattern37By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern37By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i37)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i37 else None

class _SeriesPattern38By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def p2pkh_address_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'p2pkh_address_index')

class SeriesPattern38(Generic[T]):
    by: _SeriesPattern38By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern38By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i38)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i38 else None

class _SeriesPattern39By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def p2sh_address_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'p2sh_address_index')

class SeriesPattern39(Generic[T]):
    by: _SeriesPattern39By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern39By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i39)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i39 else None

class _SeriesPattern40By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def p2tr_address_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'p2tr_address_index')

class SeriesPattern40(Generic[T]):
    by: _SeriesPattern40By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern40By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i40)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i40 else None

class _SeriesPattern41By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def p2wpkh_address_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'p2wpkh_address_index')

class SeriesPattern41(Generic[T]):
    by: _SeriesPattern41By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern41By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i41)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i41 else None

class _SeriesPattern42By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def p2wsh_address_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'p2wsh_address_index')

class SeriesPattern42(Generic[T]):
    by: _SeriesPattern42By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern42By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i42)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i42 else None

class _SeriesPattern43By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
    def unknown_script_output_index(self) -> SeriesEndpoint[T]: return SeriesEndpoint(self._c, self._n, 'unknown_script_output_index')

class SeriesPattern43(Generic[T]):
    by: _SeriesPattern43By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _SeriesPattern43By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i43)
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[T], DateSeriesEndpoint[T]]]: return _endpoint(self.by._c, self._n, index) if index in _i43 else None

class _Child:
    """A series-tree child, materialized on first access. Its series name (a leaf) or base (a node)
    is the template with `*` replaced by the parent's base, dropping the joining `_` when the base
    is empty. It is made from (client, name) by an accessor or node class, by the index of one of
    the parent's builders, or by a tuple applying a node class to builders."""

    def __init__(self, make: Any, template: str, deprecated: Optional[str]):
        self._make, self._template, self._deprecated = make, template, deprecated

    def __set_name__(self, owner: type, key: str) -> None:
        self._key = key

    def __get__(self, node: Any, owner: Any = None) -> Any:
        if node is None:
            return self
        if self._deprecated:
            warnings.warn(f'{type(node).__name__}.{self._key} is deprecated. {self._deprecated}',
                          DeprecationWarning, stacklevel=2)
        base = node._b
        if base:
            name = self._template.replace('*', base)
        else:
            name = re.sub(r'^\*_|_?\*', '', self._template, count=1)
        value = _builder(node, self._make)(node._c, name)
        node.__dict__[self._key] = value
        return value


def _builder(node: _Node, make: Any) -> Callable[[BitviewClient, str], Any]:
    if isinstance(make, int):
        return node._f[make]
    if isinstance(make, tuple):
        cls, *args = make
        builders = [_builder(node, arg) for arg in args]
        return lambda c, b: cls(c, b, *builders)
    return make


def _at(make: Any, template: str, deprecated: Optional[str] = None) -> Any:
    """A `_Child`, typed `Any` so that each child's annotation can name its type. A deprecated one,
    kept at its released place, warns on access with where its series are now."""
    return _Child(make, template, deprecated)


class _Node:
    """A series-tree node over base `_b`, built with one builder per shape parameter."""

    def __init__(self, c: BitviewClient, b: str, *f: Callable[[BitviewClient, str], Any]):
        self._c, self._b, self._f = c, b, f

    def __dir__(self) -> List[str]:
        # A child kept at its released place answers by name and is never listed, as on the server.
        cls = type(self)
        return [key for key in super().__dir__() if not getattr(getattr(cls, key, None), '_deprecated', None)]

A = TypeVar('A')
B = TypeVar('B')
C = TypeVar('C')
D = TypeVar('D')
E = TypeVar('E')
F = TypeVar('F')
G = TypeVar('G')
H = TypeVar('H')

class Awake(_Node):
    index: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, '*_index')
    short_term_cloud_position: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, '*_short_term_cloud_position')
    long_term_cloud_position: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, '*_long_term_cloud_position')
    mood: SeriesPattern15[Optional[Mood]] = _at(SeriesPattern15, '*_mood')
    extreme: SeriesPattern15[Optional[Flag]] = _at(SeriesPattern15, '*_extreme')
    mood_days: SeriesPattern15[Optional[Days]] = _at(SeriesPattern15, '*_mood_days')


class PendulumSeries(_Node):
    index: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, '*_index')
    index_at_extreme_low: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, '*_index_at_extreme_low')
    index_at_extreme_high: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, '*_index_at_extreme_high')
    short_term_cloud_position: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, '*_short_term_cloud_position')
    long_term_cloud_position: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, '*_long_term_cloud_position')
    short_term_cloud_low_price: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, '*_short_term_cloud_low_price')
    short_term_cloud_high_price: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, '*_short_term_cloud_high_price')
    long_term_cloud_low_price: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, '*_long_term_cloud_low_price')
    long_term_cloud_high_price: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, '*_long_term_cloud_high_price')
    extreme_low_price: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, '*_extreme_low_price')
    extreme_high_price: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, '*_extreme_high_price')
    mood: SeriesPattern15[Optional[Mood]] = _at(SeriesPattern15, '*_mood')
    mood_days: SeriesPattern15[Optional[Days]] = _at(SeriesPattern15, '*_mood_days')
    extreme: SeriesPattern15[Optional[Flag]] = _at(SeriesPattern15, '*_extreme')


class Pendulum(_Node, Generic[A]):
    mobile: A = _at(0, 'mobile_*')
    awake: A = _at(0, 'awake_*')


class Meter(_Node):
    p0_1: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p0_1')
    p0_5: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p0_5')
    p1: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p1')
    p2: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p2')
    p5: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p5')
    p10: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_interpolated_p10')
    p20: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_interpolated_p20')
    p30: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_interpolated_p30')
    p40: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_interpolated_p40')
    median: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_interpolated_midpoint')
    p60: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_interpolated_p60')
    p70: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_interpolated_p70')
    p80: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_interpolated_p80')
    p90: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_interpolated_p90')
    p95: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p95')
    p98: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p98')
    p99: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p99')
    p99_5: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p99_5')
    p99_9: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p99_9')
    level: SeriesPattern1[Optional[Score]] = _at(SeriesPattern1, '*_level')
    score: SeriesPattern1[Optional[Score]] = _at(SeriesPattern1, '*_score')


class Extreme(_Node, Generic[A]):
    value: SeriesPattern1[A] = _at(SeriesPattern1, '*')
    p0_1: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p0_1')
    p0_5: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p0_5')
    p1: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p1')
    p2: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p2')
    p5: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p5')
    p10: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p10')
    p20: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p20')
    p30: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p30')
    p40: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p40')
    median: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_median')
    p60: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p60')
    p70: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p70')
    p80: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p80')
    p90: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p90')
    p95: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p95')
    p98: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p98')
    p99: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p99')
    p99_5: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p99_5')
    p99_9: SeriesPattern1[A] = _at(SeriesPattern1, '*_rarity_p99_9')


class Extremes(_Node):
    supply_in_loss: Extreme[Optional[Bitcoin]] = _at(Extreme, 'supply_in_loss')
    realized_profit_sum_24h: Extreme[Optional[Dollars]] = _at(Extreme, 'realized_profit_sum_*')
    realized_loss_sum_24h: Extreme[Optional[Dollars]] = _at(Extreme, 'realized_loss_sum_*')
    realized_peak_regret_sum_24h: Extreme[Optional[Dollars]] = _at(Extreme, 'realized_peak_regret_sum_*')
    sell_side_risk_ratio_24h: Extreme[Optional[Ratio]] = _at(Extreme, 'sell_side_risk_ratio_*')


class P99_9(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p99_9')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p99_9')


class P99_5(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p99_5')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p99_5')


class P99(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p99')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p99')


class P98(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p98')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p98')


class P95(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p95')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p95')


class P90(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p90')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p90')


class P80(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p80')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p80')


class P70(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p70')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p70')


class P60(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p60')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p60')


class Median(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_median')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_median')


class P40(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p40')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p40')


class P30(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p30')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p30')


class P20(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p20')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p20')


class P10(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p10')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p10')


class P5(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p5')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p5')


class P2(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p2')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p2')


class P1(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p1')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p1')


class P0_5(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p0_5')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p0_5')


class P0_1(_Node):
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio_rarity_p0_1')
    band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_rarity_p0_1')


class LazyComponent(_Node):
    value: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*')
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio')
    p0_1: P0_1 = _at(P0_1, '*')
    p0_5: P0_5 = _at(P0_5, '*')
    p1: P1 = _at(P1, '*')
    p2: P2 = _at(P2, '*')
    p5: P5 = _at(P5, '*')
    p10: P10 = _at(P10, '*')
    p20: P20 = _at(P20, '*')
    p30: P30 = _at(P30, '*')
    p40: P40 = _at(P40, '*')
    median: Median = _at(Median, '*')
    p60: P60 = _at(P60, '*')
    p70: P70 = _at(P70, '*')
    p80: P80 = _at(P80, '*')
    p90: P90 = _at(P90, '*')
    p95: P95 = _at(P95, '*')
    p98: P98 = _at(P98, '*')
    p99: P99 = _at(P99, '*')
    p99_5: P99_5 = _at(P99_5, '*')
    p99_9: P99_9 = _at(P99_9, '*')


class RarityPercentiles(_Node):
    p0_1: P0_1 = _at(P0_1, '*')
    p0_5: P0_5 = _at(P0_5, '*')
    p1: P1 = _at(P1, '*')
    p2: P2 = _at(P2, '*')
    p5: P5 = _at(P5, '*')
    p10: P10 = _at(P10, '*')
    p20: P20 = _at(P20, '*')
    p30: P30 = _at(P30, '*')
    p40: P40 = _at(P40, '*')
    median: Median = _at(Median, '*')
    p60: P60 = _at(P60, '*')
    p70: P70 = _at(P70, '*')
    p80: P80 = _at(P80, '*')
    p90: P90 = _at(P90, '*')
    p95: P95 = _at(P95, '*')
    p98: P98 = _at(P98, '*')
    p99: P99 = _at(P99, '*')
    p99_5: P99_5 = _at(P99_5, '*')
    p99_9: P99_9 = _at(P99_9, '*')


class CohortComponents(_Node):
    realized_price: RarityPercentiles = _at(RarityPercentiles, '*_realized_price')
    capitalized_price: RarityPercentiles = _at(RarityPercentiles, '*_capitalized_price')
    median_realized_price: LazyComponent = _at(LazyComponent, '*_median_realized_price')
    median_capitalized_price: LazyComponent = _at(LazyComponent, '*_median_capitalized_price')


class BySupply(_Node):
    realized_price: RarityPercentiles = _at(RarityPercentiles, '*_realized_price')
    capitalized_price: RarityPercentiles = _at(RarityPercentiles, '*_capitalized_price')
    median_realized_price: LazyComponent = _at(LazyComponent, '*_median_realized_price')
    median_capitalized_price: LazyComponent = _at(LazyComponent, '*_median_capitalized_price')
    awake: CohortComponents = _at(CohortComponents, '*_awake')
    mobile: CohortComponents = _at(CohortComponents, '*_mobile')


class AllComponents(_Node):
    realized_price: RarityPercentiles = _at(RarityPercentiles, 'realized_*')
    capitalized_price: RarityPercentiles = _at(RarityPercentiles, 'capitalized_*')
    median_realized_price: LazyComponent = _at(LazyComponent, 'median_realized_*')
    median_capitalized_price: LazyComponent = _at(LazyComponent, 'median_capitalized_*')
    awake: CohortComponents = _at(CohortComponents, 'awake')
    mobile: CohortComponents = _at(CohortComponents, 'mobile')
    vaulted_price: RarityPercentiles = _at(RarityPercentiles, 'vaulted_*')
    true_market_mean: RarityPercentiles = _at(RarityPercentiles, 'true_market_mean')
    cointime_price: RarityPercentiles = _at(RarityPercentiles, 'cointime_*')
    active_price: RarityPercentiles = _at(RarityPercentiles, 'active_*')
    cvdd: LazyComponent = _at(LazyComponent, 'cvdd')
    balanced_price: LazyComponent = _at(LazyComponent, 'balanced_*')
    delta_price: LazyComponent = _at(LazyComponent, 'delta_*')


class RarityMeterAgeAggregate(_Node):
    all: AllComponents = _at(AllComponents, 'price')
    sth: BySupply = _at(BySupply, 'sth')
    lth: BySupply = _at(BySupply, 'lth')
    under_4m: BySupply = _at(BySupply, '*_under_4m')
    under_6m: BySupply = _at(BySupply, '*_under_6m')
    over_4m: BySupply = _at(BySupply, '*_over_4m')
    over_6m: BySupply = _at(BySupply, '*_over_6m')


class RarityMeter(_Node):
    components: RarityMeterAgeAggregate = _at(RarityMeterAgeAggregate, 'age')
    extremes: Extremes = _at(Extremes, '24h')
    full: Meter = _at(Meter, '*_meter')
    local: Meter = _at(Meter, 'local_*_meter')
    cycle: Meter = _at(Meter, 'cycle_*_meter')
    pendulum: Pendulum[PendulumSeries] = _at((Pendulum, PendulumSeries), 'pendulum')
    trend: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, 'active_price_*_p5_power_law')
    low: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, 'active_price_*_p5_power_law_low')
    high: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, 'active_price_*_p5_power_law_high')
    compass: Pendulum[Awake] = _at((Pendulum, Awake), 'compass', "Use `pendulum`: the same series, by their current ids.")


class Bears(_Node):
    _2018: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, '*_2018')
    _2022: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, '*_2022')
    _2026: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, '*_2026')


class BedrockMode(_Node):
    supply: Bears = _at(Bears, '*_supply_bottom')
    capital: Bears = _at(Bears, '*_capital_bottom')


class Bottoms(_Node):
    mobile: BedrockMode = _at(BedrockMode, '*_mobile')
    awake: BedrockMode = _at(BedrockMode, '*_awake')


class Plan(_Node):
    step: SeriesPattern15[Optional[PlanStep]] = _at(SeriesPattern15, '*_step')
    spend_share: SeriesPattern15[Optional[Percent]] = _at(SeriesPattern15, '*_spend_share')
    close_ath: SeriesPattern15[Optional[Dollars]] = _at(SeriesPattern15, 'price_close_ath')


class UnweightedEntrySupplyBetweenP95AndP98Floors(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, 'bedrock_unweighted_entry_supply_*')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'bedrock_unweighted_entry_supply_*_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'bedrock_unweighted_entry_market_cap_*')


class MobileEntrySupplyBetweenP95AndP98Floors(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, 'bedrock_mobile_entry_supply_*')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'bedrock_mobile_entry_supply_*_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'bedrock_mobile_entry_market_cap_*')


class Floor(_Node, Generic[A]):
    p95: SeriesPattern1[A] = _at(SeriesPattern1, '*_p95')
    p98: SeriesPattern1[A] = _at(SeriesPattern1, '*_p98')
    p99: SeriesPattern1[A] = _at(SeriesPattern1, '*_p99')
    p99_5: SeriesPattern1[A] = _at(SeriesPattern1, '*_p99_5')
    p99_9: SeriesPattern1[A] = _at(SeriesPattern1, '*_p99_9')


class SupplyInProfitShareThreshold(_Node):
    p5: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p5')
    p2: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p2')
    p1: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p1')
    p0_5: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p0_5')
    p0_1: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p0_1')


class AwakeEntryCapital(_Node):
    below_p99_9_floor: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_below_p99_9_floor')
    between_p95_and_p98_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p95_and_p98_floors', "Use `../supply.entry_capital.between_p95_and_p98_floors`: the same series, by their current ids.")
    p95_to_p98: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p95_to_p98', "Use `../supply.entry_capital.between_p95_and_p98_floors`: the same series, by their current ids.")
    between_p98_and_p99_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p98_and_p99_floors', "Use `../supply.entry_capital.between_p98_and_p99_floors`: the same series, by their current ids.")
    p98_to_p99: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p98_to_p99', "Use `../supply.entry_capital.between_p98_and_p99_floors`: the same series, by their current ids.")
    between_p99_and_p99_5_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p99_and_p99_5_floors', "Use `../supply.entry_capital.between_p99_and_p99_5_floors`: the same series, by their current ids.")
    p99_to_p99_5: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p99_to_p99_5', "Use `../supply.entry_capital.between_p99_and_p99_5_floors`: the same series, by their current ids.")
    between_p99_5_and_p99_9_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p99_5_and_p99_9_floors', "Use `../supply.entry_capital.between_p99_5_and_p99_9_floors`: the same series, by their current ids.")
    p99_5_to_p99_9: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p99_5_to_p99_9', "Use `../supply.entry_capital.between_p99_5_and_p99_9_floors`: the same series, by their current ids.")
    below_p99_9: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_below_p99_9', "Use `below_p99_9_floor`: the same series, by their current ids.")


class AwakeEntrySupplyBetweenP95AndP98Floors(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, 'bedrock_awake_entry_supply_*')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'bedrock_awake_entry_supply_*_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'bedrock_awake_entry_market_cap_*')


class BelowP99_9Floor(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, '*_supply_below_p99_9_floor')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_supply_below_p99_9_floor_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_market_cap_below_p99_9_floor', "Use `usd`: the same series, by their current ids.")


class EntryLayers(_Node):
    cost_basis_above_p95_floor_above_p90: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_capital_floor_above_p90')
    cost_basis_above_p95_floor_between_p80_and_p90: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_capital_floor_between_p80_and_p90')
    cost_basis_above_p95_floor_between_p70_and_p80: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_capital_floor_between_p70_and_p80')
    cost_basis_above_p95_floor_between_p60_and_p70: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_capital_floor_between_p60_and_p70')
    cost_basis_above_p95_floor_between_median_and_p60: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_capital_floor_between_median_and_p60')
    cost_basis_above_p95_floor_between_p40_and_median: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_capital_floor_between_p40_and_median')
    cost_basis_above_p95_floor_between_p30_and_p40: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_capital_floor_between_p30_and_p40')
    cost_basis_above_p95_floor_between_p20_and_p30: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_capital_floor_between_p20_and_p30')
    cost_basis_above_p95_floor_between_p10_and_p20: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_capital_floor_between_p10_and_p20')
    cost_basis_above_p95_floor_below_p10: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_capital_floor_below_p10')
    between_p95_and_p98_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p95_and_p98_capital_floors')
    between_p98_and_p99_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p98_and_p99_capital_floors')
    between_p99_and_p99_5_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p99_and_p99_5_capital_floors')
    between_p99_5_and_p99_9_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p99_5_and_p99_9_capital_floors')
    between_p99_9_and_p99_99_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p99_9_and_p99_99_capital_floors')
    between_p99_99_and_p99_999_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p99_99_and_p99_999_capital_floors')
    below_p99_999_floor: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_below_p99_999_capital_floor')
    before_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_before_capital_floors')


class SupplyEntryCapital(_Node):
    cost_basis_above_p95_floor_above_p90: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_supply_floor_above_p90')
    cost_basis_above_p95_floor_between_p80_and_p90: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_supply_floor_between_p80_and_p90')
    cost_basis_above_p95_floor_between_p70_and_p80: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_supply_floor_between_p70_and_p80')
    cost_basis_above_p95_floor_between_p60_and_p70: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_supply_floor_between_p60_and_p70')
    cost_basis_above_p95_floor_between_median_and_p60: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_supply_floor_between_median_and_p60')
    cost_basis_above_p95_floor_between_p40_and_median: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_supply_floor_between_p40_and_median')
    cost_basis_above_p95_floor_between_p30_and_p40: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_supply_floor_between_p30_and_p40')
    cost_basis_above_p95_floor_between_p20_and_p30: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_supply_floor_between_p20_and_p30')
    cost_basis_above_p95_floor_between_p10_and_p20: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_supply_floor_between_p10_and_p20')
    cost_basis_above_p95_floor_below_p10: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_above_p95_supply_floor_below_p10')
    between_p95_and_p98_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p95_and_p98_supply_floors')
    between_p98_and_p99_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p98_and_p99_supply_floors')
    between_p99_and_p99_5_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p99_and_p99_5_supply_floors')
    between_p99_5_and_p99_9_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p99_5_and_p99_9_supply_floors')
    between_p99_9_and_p99_99_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p99_9_and_p99_99_supply_floors')
    between_p99_99_and_p99_999_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_between_p99_99_and_p99_999_supply_floors')
    below_p99_999_floor: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_below_p99_999_supply_floor')
    before_floors: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_before_supply_floors')


class Levels(_Node):
    p10: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p10')
    p20: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p20')
    p30: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p30')
    p40: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p40')
    median: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_median')
    p60: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p60')
    p70: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p70')
    p80: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p80')
    p90: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_p90')


class BedrockPercentiles(_Node):
    p95: SeriesPattern1[Optional[NullableCount]] = _at(SeriesPattern1, '*_p95_block_count')
    p98: SeriesPattern1[Optional[NullableCount]] = _at(SeriesPattern1, '*_p98_block_count')
    p99: SeriesPattern1[Optional[NullableCount]] = _at(SeriesPattern1, '*_p99_block_count')
    p99_5: SeriesPattern1[Optional[NullableCount]] = _at(SeriesPattern1, '*_p99_5_block_count')
    p99_9: SeriesPattern1[Optional[NullableCount]] = _at(SeriesPattern1, '*_p99_9_block_count')
    p99_99: SeriesPattern1[Optional[NullableCount]] = _at(SeriesPattern1, '*_p99_99_block_count')
    p99_999: SeriesPattern1[Optional[NullableCount]] = _at(SeriesPattern1, '*_p99_999_block_count')


class Percentiles(_Node, Generic[A]):
    p95: SeriesPattern1[A] = _at(SeriesPattern1, '*_p95')
    p98: SeriesPattern1[A] = _at(SeriesPattern1, '*_p98')
    p99: SeriesPattern1[A] = _at(SeriesPattern1, '*_p99')
    p99_5: SeriesPattern1[A] = _at(SeriesPattern1, '*_p99_5')
    p99_9: SeriesPattern1[A] = _at(SeriesPattern1, '*_p99_9')
    p99_99: SeriesPattern1[A] = _at(SeriesPattern1, '*_p99_99')
    p99_999: SeriesPattern1[A] = _at(SeriesPattern1, '*_p99_999')


class ProfitPercentiles(_Node):
    p5: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p5')
    p2: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p2')
    p1: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p1')
    p0_5: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p0_5')
    p0_1: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p0_1')
    p0_01: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p0_01')
    p0_001: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_p0_001')


class CointimePriceWithRatio(_Node):
    value: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*')
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio')
    aviv: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, 'aviv')
    aviv_nupl: SeriesPattern1[Optional[Ratio]] = _at(SeriesPattern1, 'aviv_nupl')


class CointimePriceWithMvrv(_Node):
    value: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_price')
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_price_ratio')
    mvrv: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_mvrv')


class Prices(_Node):
    vaulted: CointimePriceWithMvrv = _at(CointimePriceWithMvrv, 'vaulted')
    active: CointimePriceWithMvrv = _at(CointimePriceWithMvrv, 'active')
    true_market_mean: CointimePriceWithRatio = _at(CointimePriceWithRatio, 'true_market_mean')
    cointime: CointimePriceWithMvrv = _at(CointimePriceWithMvrv, 'cointime')
    transferred: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'transferred_*')
    balanced: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'balanced_*')
    terminal: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'terminal_*')
    cvdd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'cvdd')
    delta: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'delta_*')


class Caps(_Node):
    thermo: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'thermo_*')
    investor: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'investor_*')
    active: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'active_*')
    vaulted: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'vaulted_*')
    cointime: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'cointime_*')
    investorness: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, 'investorness')
    producerness: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, 'producerness')


class Velocity(_Node):
    btc: SeriesPattern1[Optional[Ratio]] = _at(SeriesPattern1, '*_btc')
    usd: SeriesPattern1[Optional[Ratio]] = _at(SeriesPattern1, '*_usd')


class Adjusted(_Node):
    inflation_rate: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_inflation_rate')
    velocity: Velocity = _at(Velocity, '*_velocity')


class BandCapital(_Node):
    total: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_capital')
    realized_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_realized_cap')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_capital_share')


class RealizedToMarketCap(_Node):
    profit: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, 'realized_profit_*')
    loss: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, 'realized_loss_*')


class Density(_Node):
    total: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*')
    in_profit: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_in_profit')
    in_loss: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_in_loss')


class PriceWithMvrv(_Node):
    value: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_avg')
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_cost_basis_by_coin_avg_ratio')
    mvrv: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_mvrv')


class CostBasisByCoin(_Node):
    avg: PriceWithMvrv = _at(PriceWithMvrv, '*')
    realized_price: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_realized_price')
    p5: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p5')
    p10: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p10')
    p15: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p15')
    p20: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p20')
    p25: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p25')
    p30: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p30')
    p35: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p35')
    p40: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p40')
    p45: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p45')
    median: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_median')
    p55: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p55')
    p60: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p60')
    p65: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p65')
    p70: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p70')
    p75: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p75')
    p80: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p80')
    p85: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p85')
    p90: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p90')
    p95: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_p95')
    median_realized_price: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_median_realized_price')


class Unrealized(_Node):
    profit: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_unrealized_profit')
    loss: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_unrealized_loss')
    net_pnl: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_net_unrealized_pnl')
    gross_pnl: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_gross_unrealized_pnl')
    nupl: SeriesPattern1[Optional[Ratio]] = _at(SeriesPattern1, '*_nupl')


class Part(_Node):
    value: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_share')


class AllSupplyInLoss(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, '*_supply_in_loss')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_supply_in_loss_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_market_cap_in_loss')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_supply_in_loss_share')


class SupplyInProfit(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, '*_supply_in_profit')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_supply_in_profit_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_market_cap_in_profit')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_supply_in_profit_share')


class HoldersSpotValue(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, '*')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'market_cap')


class AddressesHolding(_Node):
    _1m_sats: SeriesPattern1[Count] = _at(SeriesPattern1, '*_1m_sats_address_count')
    _10m_sats: SeriesPattern1[Count] = _at(SeriesPattern1, '*_10m_sats_address_count')
    _1_btc: SeriesPattern1[Count] = _at(SeriesPattern1, '*_1_btc_address_count')
    _10_btc: SeriesPattern1[Count] = _at(SeriesPattern1, '*_10_btc_address_count')
    _100_btc: SeriesPattern1[Count] = _at(SeriesPattern1, '*_100_btc_address_count')
    _1k_btc: SeriesPattern1[Count] = _at(SeriesPattern1, '*_1k_btc_address_count')
    _10k_btc: SeriesPattern1[Count] = _at(SeriesPattern1, '*_10k_btc_address_count')


class ExposedCount(_Node):
    count: SeriesPattern1[Count] = _at(SeriesPattern1, '*')


class FundedTotal(_Node):
    funded: SeriesPattern1[Count] = _at(SeriesPattern1, '*_funded_exposed_address_count')
    total: SeriesPattern1[Count] = _at(SeriesPattern1, '*_total_exposed_address_count')


class RespentCount(_Node):
    funded: SeriesPattern1[Count] = _at(SeriesPattern1, '*_funded_respent_address_count')
    total: SeriesPattern1[Count] = _at(SeriesPattern1, '*_total_respent_address_count')


class PredicateSupply(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, '*_supply')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_supply_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_market_cap')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_supply_share')


class BalanceExposed(_Node):
    count: SeriesPattern1[Count] = _at(SeriesPattern1, '*_count')
    supply: PredicateSupply = _at(PredicateSupply, '*')


class TopExposed(_Node):
    _1: PredicateSupply = _at(PredicateSupply, 'top_1_*')
    _10: PredicateSupply = _at(PredicateSupply, 'top_10_*')
    _100: PredicateSupply = _at(PredicateSupply, 'top_100_*')
    _1k: PredicateSupply = _at(PredicateSupply, 'top_1k_*')
    _10k: PredicateSupply = _at(PredicateSupply, 'top_10k_*')
    _100k: PredicateSupply = _at(PredicateSupply, 'top_100k_*')
    _1m: PredicateSupply = _at(PredicateSupply, 'top_1m_*')


class LastSigned(_Node):
    _2009: PredicateSupply = _at(PredicateSupply, '*_2009_exposed_address')
    _2010: PredicateSupply = _at(PredicateSupply, '*_2010_exposed_address')
    _2011: PredicateSupply = _at(PredicateSupply, '*_2011_exposed_address')
    _2012: PredicateSupply = _at(PredicateSupply, '*_2012_exposed_address')
    _2013: PredicateSupply = _at(PredicateSupply, '*_2013_exposed_address')
    _2014: PredicateSupply = _at(PredicateSupply, '*_2014_exposed_address')
    _2015: PredicateSupply = _at(PredicateSupply, '*_2015_exposed_address')
    _2016: PredicateSupply = _at(PredicateSupply, '*_2016_exposed_address')
    _2017: PredicateSupply = _at(PredicateSupply, '*_2017_exposed_address')
    _2018: PredicateSupply = _at(PredicateSupply, '*_2018_exposed_address')
    _2019: PredicateSupply = _at(PredicateSupply, '*_2019_exposed_address')
    _2020: PredicateSupply = _at(PredicateSupply, '*_2020_exposed_address')
    _2021: PredicateSupply = _at(PredicateSupply, '*_2021_exposed_address')
    _2022: PredicateSupply = _at(PredicateSupply, '*_2022_exposed_address')
    _2023: PredicateSupply = _at(PredicateSupply, '*_2023_exposed_address')
    _2024: PredicateSupply = _at(PredicateSupply, '*_2024_exposed_address')
    _2025: PredicateSupply = _at(PredicateSupply, '*_2025_exposed_address')
    _2026: PredicateSupply = _at(PredicateSupply, '*_2026_exposed_address')
    _2027: PredicateSupply = _at(PredicateSupply, '*_2027_exposed_address')
    _2028: PredicateSupply = _at(PredicateSupply, '*_2028_exposed_address')


class ReusedCount(_Node):
    funded: SeriesPattern1[Count] = _at(SeriesPattern1, '*_funded_reused_address_count')
    total: SeriesPattern1[Count] = _at(SeriesPattern1, '*_total_reused_address_count')


class TimeUnspent(_Node):
    _1h: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1h_share')
    _1d: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1d_share')
    _1w: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1w_share')
    _1m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1m_share')
    _2m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_2m_share')
    _3m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_3m_share')
    _4m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_4m_share')
    _5m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_5m_share')
    _6m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_6m_share')
    _9m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_9m_share')
    _1y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1y_share')
    _18m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_18m_share')
    _2y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_2y_share')
    _3y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_3y_share')
    _4y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_4y_share')
    _5y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_5y_share')
    _6y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_6y_share')
    _7y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_7y_share')
    _8y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_8y_share')
    _10y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_10y_share')
    _12y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_12y_share')
    _15y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_15y_share')


class SupplyShare(_Node):
    _1y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1y_supply_share')
    _2y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_2y_supply_share')
    _3y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_3y_supply_share')
    _4y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_4y_supply_share')
    _5y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_5y_supply_share')
    _6y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_6y_supply_share')
    _7y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_7y_supply_share')
    _8y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_8y_supply_share')
    _10y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_10y_supply_share')
    _12y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_12y_supply_share')


class ByCoin(_Node):
    avg: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_coin_avg')
    realized_price: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_realized_price')


class CohortCostBasis(_Node):
    by_coin: ByCoin = _at(ByCoin, '*')


class CreationUnrealized(_Node):
    profit: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_unrealized_profit')
    loss: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_unrealized_loss')
    net_pnl: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_net_unrealized_pnl')


class InLoss(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, '*_supply_in_loss')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_supply_in_loss_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_market_cap_in_loss')


class InProfit(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, '*_supply_in_profit')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_supply_in_profit_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_market_cap_in_profit')


class AddressesWindows(_Node):
    _24h: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_24h_percent')
    _1w: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1w_percent')
    _1m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1m_percent')
    _1y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1y_percent')


class PowerLaw(_Node):
    burger: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'burger_*')
    burger_floor: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'burger_*_floor')
    mooij_floor: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'mooij_*_floor')
    rainbow_lowest_band: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'rainbow_lowest_band')
    sminston_floor: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'sminston_*_floor')


class PiCycle(_Node):
    sma_111d: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_111d')
    sma_111d_ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_111d_ratio')
    sma_350d: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_350d')
    sma_350d_ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_350d_ratio')
    line: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'pi_cycle_top_line')
    top: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, 'pi_cycle_top')


class MarketPriceWithRatio(_Node):
    value: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*')
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio')
    mayer_multiple: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, 'mayer_multiple')


class PriceWithRatio(_Node):
    value: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*')
    ratio: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_ratio')


class CostBasisByDollar(_Node):
    avg: PriceWithRatio = _at(PriceWithRatio, '*_cost_basis_by_dollar_avg')
    capitalized_price: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_capitalized_price')
    p5: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p5')
    p10: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p10')
    p15: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p15')
    p20: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p20')
    p25: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p25')
    p30: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p30')
    p35: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p35')
    p40: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p40')
    p45: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p45')
    median: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_median')
    p55: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p55')
    p60: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p60')
    p65: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p65')
    p70: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p70')
    p75: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p75')
    p80: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p80')
    p85: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p85')
    p90: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p90')
    p95: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_by_dollar_p95')
    median_capitalized_price: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_median_capitalized_price')


class CostBasis(_Node):
    by_coin: CostBasisByCoin = _at(CostBasisByCoin, '*')
    by_dollar: CostBasisByDollar = _at(CostBasisByDollar, '*')
    supply_density: Density = _at(Density, '*_supply_density')
    capital_density: Density = _at(Density, '*_capital_density')


class HoldersCostBasis(_Node):
    by_coin: CostBasisByCoin = _at(CostBasisByCoin, '*')
    by_dollar: CostBasisByDollar = _at(CostBasisByDollar, '*')
    min: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_min')
    max: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_cost_basis_max')
    supply_density: Density = _at(Density, '*_supply_density')
    capital_density: Density = _at(Density, '*_capital_density')


class Ema(_Node, Generic[A]):
    _1w: PriceWithRatio = _at(PriceWithRatio, '*_1w')
    _8d: PriceWithRatio = _at(PriceWithRatio, '*_8d')
    _13d: PriceWithRatio = _at(PriceWithRatio, '*_13d')
    _21d: PriceWithRatio = _at(PriceWithRatio, '*_21d')
    _1m: PriceWithRatio = _at(PriceWithRatio, '*_1m')
    _34d: PriceWithRatio = _at(PriceWithRatio, '*_34d')
    _50d: PriceWithRatio = _at(PriceWithRatio, '*_50d')
    _55d: PriceWithRatio = _at(PriceWithRatio, '*_55d')
    _89d: PriceWithRatio = _at(PriceWithRatio, '*_89d')
    _144d: PriceWithRatio = _at(PriceWithRatio, '*_144d')
    _200d: A = _at(0, '*_200d')
    _1y: PriceWithRatio = _at(PriceWithRatio, '*_1y')
    _2y: PriceWithRatio = _at(PriceWithRatio, '*_2y')
    _200w: PriceWithRatio = _at(PriceWithRatio, '*_200w')
    _4y: PriceWithRatio = _at(PriceWithRatio, '*_4y')


class PriceMinMax(_Node):
    _1w: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_1w')
    _1m: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_1m')
    _1y: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_1y')


class MarketRange(_Node):
    min: PriceMinMax = _at(PriceMinMax, '*_min')
    max: PriceMinMax = _at(PriceMinMax, '*_max')


class ByLookbackPeriod(_Node):
    _24h: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_24h')
    _1w: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1w')
    _1m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1m')
    _3m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_3m')
    _6m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_6m')
    _1y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1y')
    _2y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_2y')
    _3y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_3y')
    _4y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_4y')
    _5y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_5y')
    _6y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_6y')
    _8y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_8y')
    _10y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_10y')


class Ath(_Node):
    high: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_ath')
    drawdown: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_drawdown')
    days_since: SeriesPattern1[Optional[Days]] = _at(SeriesPattern1, 'days_since_*_ath')
    days_between_max: SeriesPattern1[Optional[Days]] = _at(SeriesPattern1, 'days_between_*_ath_max')


class Market(_Node):
    ath: Ath = _at(Ath, '*')
    returns: ByLookbackPeriod = _at(ByLookbackPeriod, '*_return')
    range: MarketRange = _at(MarketRange, '*')
    sma: Ema[MarketPriceWithRatio] = _at((Ema, MarketPriceWithRatio), '*_sma')
    pi_cycle: PiCycle = _at(PiCycle, '*_sma')
    ema: Ema[PriceWithRatio] = _at((Ema, PriceWithRatio), '*_ema')
    power_law: PowerLaw = _at(PowerLaw, 'power_law')


class UtxoSetSeries(_Node):
    supply: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, '*')
    count: SeriesPattern1[Count] = _at(SeriesPattern1, 'utxo_count')


class SpotValue(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, '*_supply')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_supply_usd')
    market_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_market_cap')


class CointimeSupply(_Node):
    vaulted: SpotValue = _at(SpotValue, '*')
    hodled_or_lost: SpotValue = _at(SpotValue, 'hodled_or_lost')
    active: SpotValue = _at(SpotValue, 'active')


class Side(_Node):
    supply: SpotValue = _at(SpotValue, '*')


class Range(_Node):
    spending_rate: SeriesPattern1[Optional[PerDay]] = _at(SeriesPattern1, '*_spending_rate')
    spending_exposure: SeriesPattern1[Optional[Float]] = _at(SeriesPattern1, '*_spending_exposure')
    mobility: SeriesPattern1[Optional[Ratio]] = _at(SeriesPattern1, '*_mobility')
    mobile: Side = _at(Side, '*_mobile')
    immobile: Side = _at(Side, '*_immobile')


class BandSupply(_Node):
    total: SpotValue = _at(SpotValue, '*')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_supply_share')


class Band(_Node):
    supply: BandSupply = _at(BandSupply, '*')
    capital: BandCapital = _at(BandCapital, '*')


class ProfitabilityRange(_Node):
    profit_over_1000_percent: Band = _at(Band, '*_profit_over_1000_percent')
    profit_500_to_1000_percent: Band = _at(Band, '*_profit_500_to_1000_percent')
    profit_300_to_500_percent: Band = _at(Band, '*_profit_300_to_500_percent')
    profit_200_to_300_percent: Band = _at(Band, '*_profit_200_to_300_percent')
    profit_100_to_200_percent: Band = _at(Band, '*_profit_100_to_200_percent')
    profit_90_to_100_percent: Band = _at(Band, '*_profit_90_to_100_percent')
    profit_80_to_90_percent: Band = _at(Band, '*_profit_80_to_90_percent')
    profit_70_to_80_percent: Band = _at(Band, '*_profit_70_to_80_percent')
    profit_60_to_70_percent: Band = _at(Band, '*_profit_60_to_70_percent')
    profit_50_to_60_percent: Band = _at(Band, '*_profit_50_to_60_percent')
    profit_40_to_50_percent: Band = _at(Band, '*_profit_40_to_50_percent')
    profit_30_to_40_percent: Band = _at(Band, '*_profit_30_to_40_percent')
    profit_20_to_30_percent: Band = _at(Band, '*_profit_20_to_30_percent')
    profit_10_to_20_percent: Band = _at(Band, '*_profit_10_to_20_percent')
    profit_0_to_10_percent: Band = _at(Band, '*_profit_0_to_10_percent')
    loss_0_to_10_percent: Band = _at(Band, '*_loss_0_to_10_percent')
    loss_10_to_20_percent: Band = _at(Band, '*_loss_10_to_20_percent')
    loss_20_to_30_percent: Band = _at(Band, '*_loss_20_to_30_percent')
    loss_30_to_40_percent: Band = _at(Band, '*_loss_30_to_40_percent')
    loss_40_to_50_percent: Band = _at(Band, '*_loss_40_to_50_percent')
    loss_50_to_60_percent: Band = _at(Band, '*_loss_50_to_60_percent')
    loss_60_to_70_percent: Band = _at(Band, '*_loss_60_to_70_percent')
    loss_70_to_80_percent: Band = _at(Band, '*_loss_70_to_80_percent')
    loss_80_to_90_percent: Band = _at(Band, '*_loss_80_to_90_percent')
    loss_90_to_100_percent: Band = _at(Band, '*_loss_90_to_100_percent')


class Profitability(_Node):
    all: ProfitabilityRange = _at(ProfitabilityRange, '')
    sth: ProfitabilityRange = _at(ProfitabilityRange, '*')
    lth: ProfitabilityRange = _at(ProfitabilityRange, 'lth')


class NeverSpent(_Node):
    _2009: SpotValue = _at(SpotValue, 'first_funded_2009_*')
    _2010: SpotValue = _at(SpotValue, 'first_funded_2010_*')
    _2011: SpotValue = _at(SpotValue, 'first_funded_2011_*')
    _2012: SpotValue = _at(SpotValue, 'first_funded_2012_*')
    _2013: SpotValue = _at(SpotValue, 'first_funded_2013_*')
    _2014: SpotValue = _at(SpotValue, 'first_funded_2014_*')
    _2015: SpotValue = _at(SpotValue, 'first_funded_2015_*')
    _2016: SpotValue = _at(SpotValue, 'first_funded_2016_*')
    _2017: SpotValue = _at(SpotValue, 'first_funded_2017_*')
    _2018: SpotValue = _at(SpotValue, 'first_funded_2018_*')
    _2019: SpotValue = _at(SpotValue, 'first_funded_2019_*')
    _2020: SpotValue = _at(SpotValue, 'first_funded_2020_*')
    _2021: SpotValue = _at(SpotValue, 'first_funded_2021_*')
    _2022: SpotValue = _at(SpotValue, 'first_funded_2022_*')
    _2023: SpotValue = _at(SpotValue, 'first_funded_2023_*')
    _2024: SpotValue = _at(SpotValue, 'first_funded_2024_*')
    _2025: SpotValue = _at(SpotValue, 'first_funded_2025_*')
    _2026: SpotValue = _at(SpotValue, 'first_funded_2026_*')
    _2027: SpotValue = _at(SpotValue, 'first_funded_2027_*')
    _2028: SpotValue = _at(SpotValue, 'first_funded_2028_*')


class Concentration(_Node):
    top1: SeriesPattern15[Count32] = _at(SeriesPattern15, 'top_1_*')
    top2: SeriesPattern15[Count32] = _at(SeriesPattern15, 'top_2_*')
    top3: SeriesPattern15[Count32] = _at(SeriesPattern15, 'top_3_*')
    top4: SeriesPattern15[Count32] = _at(SeriesPattern15, 'top_4_*')
    top5: SeriesPattern15[Count32] = _at(SeriesPattern15, 'top_5_*')
    top6: SeriesPattern15[Count32] = _at(SeriesPattern15, 'top_6_*')


class HashPriceValue(_Node, Generic[A]):
    value: SeriesPattern1[A] = _at(SeriesPattern1, '*')
    atl: SeriesPattern1[A] = _at(SeriesPattern1, '*_atl')
    rebound: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_rebound')


class HashRateSma(_Node):
    _1w: SeriesPattern1[Optional[Hashrate]] = _at(SeriesPattern1, '*_1w')
    _1m: SeriesPattern1[Optional[Hashrate]] = _at(SeriesPattern1, '*_1m')
    _2m: SeriesPattern1[Optional[Hashrate]] = _at(SeriesPattern1, '*_2m')
    _1y: SeriesPattern1[Optional[Hashrate]] = _at(SeriesPattern1, '*_1y')


class Rate(_Node):
    value: SeriesPattern1[Optional[Hashrate]] = _at(SeriesPattern1, '*')
    sma: HashRateSma = _at(HashRateSma, '*_sma')
    ath: SeriesPattern1[Optional[Hashrate]] = _at(SeriesPattern1, '*_ath')
    drawdown: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_drawdown')


class MiningAverageFee(_Node):
    sats: SeriesPattern1[Optional[SatsFract]] = _at(SeriesPattern1, '*')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_usd')


class AverageFee(_Node):
    sats: SeriesPattern1[Optional[SatsFract]] = _at(SeriesPattern1, '*')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_usd')
    _24h: MiningAverageFee = _at(MiningAverageFee, '*_24h')
    _1w: MiningAverageFee = _at(MiningAverageFee, '*_1w')
    _1m: MiningAverageFee = _at(MiningAverageFee, '*_1m')
    _1y: MiningAverageFee = _at(MiningAverageFee, '*_1y')


class EffectiveFeeRate(_Node):
    tx: SeriesPattern27[Optional[FeeRate]] = _at(SeriesPattern27, '*')
    min: SeriesPattern25[Optional[FeeRate]] = _at(SeriesPattern25, '*_low_estimate')
    max: SeriesPattern25[Optional[FeeRate]] = _at(SeriesPattern25, '*_high_estimate')
    p10: SeriesPattern8[Optional[FeeRate]] = _at(SeriesPattern8, '*_p10')
    p25: SeriesPattern8[Optional[FeeRate]] = _at(SeriesPattern8, '*_p25')
    median: SeriesPattern8[Optional[FeeRate]] = _at(SeriesPattern8, '*_median')
    p75: SeriesPattern8[Optional[FeeRate]] = _at(SeriesPattern8, '*_p75')
    p90: SeriesPattern8[Optional[FeeRate]] = _at(SeriesPattern8, '*_p90')


class Fee(_Node):
    tx: SeriesPattern27[Sats] = _at(SeriesPattern27, '*')
    min: SeriesPattern2[Sats] = _at(SeriesPattern2, '*_min')
    max: SeriesPattern2[Sats] = _at(SeriesPattern2, '*_max')
    p10: SeriesPattern8[Sats] = _at(SeriesPattern8, '*_p10')
    p25: SeriesPattern8[Sats] = _at(SeriesPattern8, '*_p25')
    median: SeriesPattern8[Sats] = _at(SeriesPattern8, '*_median')
    p75: SeriesPattern8[Sats] = _at(SeriesPattern8, '*_p75')
    p90: SeriesPattern8[Sats] = _at(SeriesPattern8, '*_p90')


class Value(_Node):
    btc: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, '*')
    usd: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_usd')


class AwakeEntrySupply(_Node, Generic[A]):
    below_p99_9_floor: BelowP99_9Floor = _at(BelowP99_9Floor, '*')
    between_p95_and_p98_floors: A = _at(0, 'between_p95_and_p98_floors', "Use `../supply.entry_supply.between_p95_and_p98_floors`: the same series, by their current ids.")
    p95_to_p98: Value = _at(Value, '*_supply_p95_to_p98', "Use `../supply.entry_supply.between_p95_and_p98_floors`: the same series, by their current ids.")
    between_p98_and_p99_floors: A = _at(0, 'between_p98_and_p99_floors', "Use `../supply.entry_supply.between_p98_and_p99_floors`: the same series, by their current ids.")
    p98_to_p99: Value = _at(Value, '*_supply_p98_to_p99', "Use `../supply.entry_supply.between_p98_and_p99_floors`: the same series, by their current ids.")
    between_p99_and_p99_5_floors: A = _at(0, 'between_p99_and_p99_5_floors', "Use `../supply.entry_supply.between_p99_and_p99_5_floors`: the same series, by their current ids.")
    p99_to_p99_5: Value = _at(Value, '*_supply_p99_to_p99_5', "Use `../supply.entry_supply.between_p99_and_p99_5_floors`: the same series, by their current ids.")
    between_p99_5_and_p99_9_floors: A = _at(0, 'between_p99_5_and_p99_9_floors', "Use `../supply.entry_supply.between_p99_5_and_p99_9_floors`: the same series, by their current ids.")
    p99_5_to_p99_9: Value = _at(Value, '*_supply_p99_5_to_p99_9', "Use `../supply.entry_supply.between_p99_5_and_p99_9_floors`: the same series, by their current ids.")
    below_p99_9: Value = _at(Value, '*_supply_below_p99_9', "Use `below_p99_9_floor`: the same series, by their current ids.")


class CapitalEntrySupply(_Node):
    cost_basis_above_p95_floor_above_p90: Value = _at(Value, '*_cost_basis_above_p95_capital_floor_above_p90')
    cost_basis_above_p95_floor_between_p80_and_p90: Value = _at(Value, '*_cost_basis_above_p95_capital_floor_between_p80_and_p90')
    cost_basis_above_p95_floor_between_p70_and_p80: Value = _at(Value, '*_cost_basis_above_p95_capital_floor_between_p70_and_p80')
    cost_basis_above_p95_floor_between_p60_and_p70: Value = _at(Value, '*_cost_basis_above_p95_capital_floor_between_p60_and_p70')
    cost_basis_above_p95_floor_between_median_and_p60: Value = _at(Value, '*_cost_basis_above_p95_capital_floor_between_median_and_p60')
    cost_basis_above_p95_floor_between_p40_and_median: Value = _at(Value, '*_cost_basis_above_p95_capital_floor_between_p40_and_median')
    cost_basis_above_p95_floor_between_p30_and_p40: Value = _at(Value, '*_cost_basis_above_p95_capital_floor_between_p30_and_p40')
    cost_basis_above_p95_floor_between_p20_and_p30: Value = _at(Value, '*_cost_basis_above_p95_capital_floor_between_p20_and_p30')
    cost_basis_above_p95_floor_between_p10_and_p20: Value = _at(Value, '*_cost_basis_above_p95_capital_floor_between_p10_and_p20')
    cost_basis_above_p95_floor_below_p10: Value = _at(Value, '*_cost_basis_above_p95_capital_floor_below_p10')
    between_p95_and_p98_floors: Value = _at(Value, '*_between_p95_and_p98_capital_floors')
    between_p98_and_p99_floors: Value = _at(Value, '*_between_p98_and_p99_capital_floors')
    between_p99_and_p99_5_floors: Value = _at(Value, '*_between_p99_and_p99_5_capital_floors')
    between_p99_5_and_p99_9_floors: Value = _at(Value, '*_between_p99_5_and_p99_9_capital_floors')
    between_p99_9_and_p99_99_floors: Value = _at(Value, '*_between_p99_9_and_p99_99_capital_floors')
    between_p99_99_and_p99_999_floors: Value = _at(Value, '*_between_p99_99_and_p99_999_capital_floors')
    below_p99_999_floor: Value = _at(Value, '*_below_p99_999_capital_floor')
    before_floors: Value = _at(Value, '*_before_capital_floors')


class BedrockCapital(_Node):
    in_profit_share_threshold: ProfitPercentiles = _at(ProfitPercentiles, '*_capital_in_profit_share_threshold')
    in_loss_share_threshold: Percentiles[Optional[Percent]] = _at(Percentiles, '*_capital_in_loss_share_threshold')
    in_loss_share_threshold_block_count: BedrockPercentiles = _at(BedrockPercentiles, '*_capital_in_loss_share_threshold')
    in_loss_share_depth: SeriesPattern1[Optional[NullableCount]] = _at(SeriesPattern1, '*_capital_in_loss_share_depth')
    in_profit_share_rank: SeriesPattern15[Optional[Ratio]] = _at(SeriesPattern15, '*_capital_in_profit_share_rank')
    in_profit_share_low: SeriesPattern15[Optional[Percent]] = _at(SeriesPattern15, '*_capital_in_profit_share_low')
    in_profit_share_low_rank: SeriesPattern15[Optional[Ratio]] = _at(SeriesPattern15, '*_capital_in_profit_share_low_rank')
    floor: Percentiles[Optional[Dollars]] = _at(Percentiles, '*_capital_floor')
    cost_basis_above_p95_floor: Levels = _at(Levels, '*_cost_basis_above_p95_capital_floor')
    entry_supply: CapitalEntrySupply = _at(CapitalEntrySupply, '*_entry_supply')
    entry_capital: EntryLayers = _at(EntryLayers, '*_entry_capital')


class SupplyEntrySupply(_Node):
    cost_basis_above_p95_floor_above_p90: Value = _at(Value, '*_cost_basis_above_p95_supply_floor_above_p90')
    cost_basis_above_p95_floor_between_p80_and_p90: Value = _at(Value, '*_cost_basis_above_p95_supply_floor_between_p80_and_p90')
    cost_basis_above_p95_floor_between_p70_and_p80: Value = _at(Value, '*_cost_basis_above_p95_supply_floor_between_p70_and_p80')
    cost_basis_above_p95_floor_between_p60_and_p70: Value = _at(Value, '*_cost_basis_above_p95_supply_floor_between_p60_and_p70')
    cost_basis_above_p95_floor_between_median_and_p60: Value = _at(Value, '*_cost_basis_above_p95_supply_floor_between_median_and_p60')
    cost_basis_above_p95_floor_between_p40_and_median: Value = _at(Value, '*_cost_basis_above_p95_supply_floor_between_p40_and_median')
    cost_basis_above_p95_floor_between_p30_and_p40: Value = _at(Value, '*_cost_basis_above_p95_supply_floor_between_p30_and_p40')
    cost_basis_above_p95_floor_between_p20_and_p30: Value = _at(Value, '*_cost_basis_above_p95_supply_floor_between_p20_and_p30')
    cost_basis_above_p95_floor_between_p10_and_p20: Value = _at(Value, '*_cost_basis_above_p95_supply_floor_between_p10_and_p20')
    cost_basis_above_p95_floor_below_p10: Value = _at(Value, '*_cost_basis_above_p95_supply_floor_below_p10')
    between_p95_and_p98_floors: Value = _at(Value, '*_between_p95_and_p98_supply_floors')
    between_p98_and_p99_floors: Value = _at(Value, '*_between_p98_and_p99_supply_floors')
    between_p99_and_p99_5_floors: Value = _at(Value, '*_between_p99_and_p99_5_supply_floors')
    between_p99_5_and_p99_9_floors: Value = _at(Value, '*_between_p99_5_and_p99_9_supply_floors')
    between_p99_9_and_p99_99_floors: Value = _at(Value, '*_between_p99_9_and_p99_99_supply_floors')
    between_p99_99_and_p99_999_floors: Value = _at(Value, '*_between_p99_99_and_p99_999_supply_floors')
    below_p99_999_floor: Value = _at(Value, '*_below_p99_999_supply_floor')
    before_floors: Value = _at(Value, '*_before_supply_floors')


class BedrockSupply(_Node):
    in_profit_share_threshold: ProfitPercentiles = _at(ProfitPercentiles, '*_supply_in_profit_share_threshold')
    in_loss_share_threshold: Percentiles[Optional[Percent]] = _at(Percentiles, '*_supply_in_loss_share_threshold')
    in_loss_share_threshold_block_count: BedrockPercentiles = _at(BedrockPercentiles, '*_supply_in_loss_share_threshold')
    in_loss_share_depth: SeriesPattern1[Optional[NullableCount]] = _at(SeriesPattern1, '*_supply_in_loss_share_depth')
    in_profit_share_rank: SeriesPattern15[Optional[Ratio]] = _at(SeriesPattern15, '*_supply_in_profit_share_rank')
    in_profit_share_low: SeriesPattern15[Optional[Percent]] = _at(SeriesPattern15, '*_supply_in_profit_share_low')
    in_profit_share_low_rank: SeriesPattern15[Optional[Ratio]] = _at(SeriesPattern15, '*_supply_in_profit_share_low_rank')
    floor: Percentiles[Optional[Dollars]] = _at(Percentiles, '*_supply_floor')
    cost_basis_above_p95_floor: Levels = _at(Levels, '*_cost_basis_above_p95_supply_floor')
    entry_supply: SupplyEntrySupply = _at(SupplyEntrySupply, '*_entry_supply')
    entry_capital: SupplyEntryCapital = _at(SupplyEntryCapital, '*_entry_capital')


class Mode(_Node, Generic[A]):
    supply: BedrockSupply = _at(BedrockSupply, '*')
    capital: BedrockCapital = _at(BedrockCapital, '*')
    entry_supply: AwakeEntrySupply[A] = _at((AwakeEntrySupply, 0), '*_entry')
    entry_capital: AwakeEntryCapital = _at(AwakeEntryCapital, '*_entry_capital')
    supply_in_profit_share_threshold: SupplyInProfitShareThreshold = _at(SupplyInProfitShareThreshold, '*_supply_in_profit_share_threshold', "Use `supply.in_profit_share_threshold`: the same series, by their current ids.")
    supply_in_loss_share_threshold: Floor[Optional[Percent]] = _at(Floor, '*_supply_in_loss_share_threshold', "Use `supply.in_loss_share_threshold`: the same series, by their current ids.")
    supply_in_profit_share_rank: SeriesPattern15[Optional[Ratio]] = _at(SeriesPattern15, '*_supply_in_profit_share_rank', "Use `supply.in_profit_share_rank`: the same series, by their current ids.")
    floor: Floor[Optional[Dollars]] = _at(Floor, '*_floor', "Use `supply.floor`: the same series, by their current ids.")
    cost_basis_above_p95_floor: Levels = _at(Levels, '*_cost_basis_above_p95_floor', "Use `supply.cost_basis_above_p95_floor`: the same series, by their current ids.")


class Bedrock(_Node):
    awake: Mode[AwakeEntrySupplyBetweenP95AndP98Floors] = _at((Mode, AwakeEntrySupplyBetweenP95AndP98Floors), '*_awake')
    mobile: Mode[MobileEntrySupplyBetweenP95AndP98Floors] = _at((Mode, MobileEntrySupplyBetweenP95AndP98Floors), '*_mobile')
    unweighted: Mode[UnweightedEntrySupplyBetweenP95AndP98Floors] = _at((Mode, UnweightedEntrySupplyBetweenP95AndP98Floors), '*_unweighted')
    plan: Plan = _at(Plan, '*_plan')
    bottoms: Bottoms = _at(Bottoms, '*')


class UnmovedSupply(_Node):
    _1y: Value = _at(Value, '*_1y_supply')
    _2y: Value = _at(Value, '*_2y_supply')
    _3y: Value = _at(Value, '*_3y_supply')
    _4y: Value = _at(Value, '*_4y_supply')
    _5y: Value = _at(Value, '*_5y_supply')
    _6y: Value = _at(Value, '*_6y_supply')
    _7y: Value = _at(Value, '*_7y_supply')
    _8y: Value = _at(Value, '*_8y_supply')
    _10y: Value = _at(Value, '*_10y_supply')
    _12y: Value = _at(Value, '*_12y_supply')


class OpReturnWindows(_Node):
    _24h: Value = _at(Value, '*_24h')
    _1w: Value = _at(Value, '*_1w')
    _1m: Value = _at(Value, '*_1m')
    _1y: Value = _at(Value, '*_1y')


class PoolFees(_Node):
    cumulative: Value = _at(Value, '*_cumulative')
    sum: OpReturnWindows = _at(OpReturnWindows, '*_sum')
    avg: OpReturnWindows = _at(OpReturnWindows, '*_avg')


class Amount(_Node):
    cumulative: Value = _at(Value, '*_cumulative')
    sum: OpReturnWindows = _at(OpReturnWindows, '*_sum')


class ValueFlow(_Node):
    block: Value = _at(Value, '*')
    cumulative: Value = _at(Value, '*_cumulative')
    sum: OpReturnWindows = _at(OpReturnWindows, '*_sum')


class Hidden(_Node):
    outflow: ValueFlow = _at(ValueFlow, '*')


class Activity(_Node):
    transfer_volume: ValueFlow = _at(ValueFlow, '*')


class TransferVolume(_Node):
    _1y: ValueFlow = _at(ValueFlow, '*_1y_transfer_volume')
    _2y: ValueFlow = _at(ValueFlow, '*_2y_transfer_volume')
    _3y: ValueFlow = _at(ValueFlow, '*_3y_transfer_volume')
    _4y: ValueFlow = _at(ValueFlow, '*_4y_transfer_volume')
    _5y: ValueFlow = _at(ValueFlow, '*_5y_transfer_volume')
    _6y: ValueFlow = _at(ValueFlow, '*_6y_transfer_volume')
    _7y: ValueFlow = _at(ValueFlow, '*_7y_transfer_volume')
    _8y: ValueFlow = _at(ValueFlow, '*_8y_transfer_volume')
    _10y: ValueFlow = _at(ValueFlow, '*_10y_transfer_volume')
    _12y: ValueFlow = _at(ValueFlow, '*_12y_transfer_volume')


class HoldersValueFlow(_Node):
    block: Value = _at(Value, '*')
    cumulative: Value = _at(Value, '*_cumulative')
    sum: OpReturnWindows = _at(OpReturnWindows, '*_sum')
    in_profit: ValueFlow = _at(ValueFlow, '*_in_profit')
    in_loss: ValueFlow = _at(ValueFlow, '*_in_loss')


class Patoshi(_Node):
    is_patoshi: SeriesPattern25[Boolean] = _at(SeriesPattern25, 'is_*')
    supply: SpotValue = _at(SpotValue, '*')
    outflow: ValueFlow = _at(ValueFlow, '*_outflow')
    last_outflow_height: SeriesPattern3[Height] = _at(SeriesPattern3, '*_last_outflow_height')


class Share(_Node):
    cumulative: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_cumulative')
    _24h: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_24h')
    _1w: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1w')
    _1m: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1m')
    _1y: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_1y')


class ValueFlowStats(_Node):
    block: Value = _at(Value, '*')
    cumulative: Value = _at(Value, '*_cumulative')
    sum: OpReturnWindows = _at(OpReturnWindows, '*_sum')
    avg: OpReturnWindows = _at(OpReturnWindows, '*_avg')
    min: OpReturnWindows = _at(OpReturnWindows, '*_min')
    max: OpReturnWindows = _at(OpReturnWindows, '*_max')
    p10: OpReturnWindows = _at(OpReturnWindows, '*_p10')
    p25: OpReturnWindows = _at(OpReturnWindows, '*_p25')
    median: OpReturnWindows = _at(OpReturnWindows, '*_median')
    p75: OpReturnWindows = _at(OpReturnWindows, '*_p75')
    p90: OpReturnWindows = _at(OpReturnWindows, '*_p90')
    per_transaction: AverageFee = _at(AverageFee, 'tx_fee_avg')
    share: Share = _at(Share, 'fee_share')


class FeesSeries(_Node):
    block: Value = _at(Value, '*_fees')
    cumulative: Value = _at(Value, '*_fees_cumulative')
    sum: OpReturnWindows = _at(OpReturnWindows, '*_fees_sum')
    chain_share: Share = _at(Share, '*_fee_chain_share')


class TxValue(_Node):
    block: Value = _at(Value, '*')
    cumulative: Value = _at(Value, '*_cumulative')
    sum: OpReturnWindows = _at(OpReturnWindows, '*_sum')
    share: Share = _at(Share, '*_share')


class Rewards(_Node):
    coinbase: ValueFlow = _at(ValueFlow, 'coinbase')
    subsidy: TxValue = _at(TxValue, 'subsidy')
    puell_multiple: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, 'puell_multiple')
    stock_to_flow: SeriesPattern1[Optional[Float]] = _at(SeriesPattern1, '*')
    stock_to_flow_price: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_price')
    fees: ValueFlowStats = _at(ValueFlowStats, 'fees')
    unclaimed: ValueFlow = _at(ValueFlow, 'unclaimed_rewards')


class Mining(_Node):
    rewards: Rewards = _at(Rewards, 'stock_to_flow')
    hashrate: Rate = _at(Rate, 'hashrate')
    hash_price: HashPriceValue[Optional[HashPrice]] = _at(HashPriceValue, '*_price')
    hash_value: HashPriceValue[Optional[HashValue]] = _at(HashPriceValue, '*_value')


class Halving(_Node):
    epoch: SeriesPattern1[HalvingEpoch] = _at(SeriesPattern1, '*_epoch')
    blocks_to_halving: SeriesPattern1[Count] = _at(SeriesPattern1, 'blocks_to_*')
    days_to_halving: SeriesPattern1[Optional[Days]] = _at(SeriesPattern1, 'days_to_*')


class BlocksDifficulty(_Node):
    value: SeriesPattern1[Optional[Difficulty]] = _at(SeriesPattern1, '*')
    hashrate: SeriesPattern1[Optional[Hashrate]] = _at(SeriesPattern1, '*_hashrate')
    adjustment: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_adjustment')
    epoch: SeriesPattern1[DifficultyEpoch] = _at(SeriesPattern1, '*_epoch')
    blocks_to_retarget: SeriesPattern1[Count] = _at(SeriesPattern1, 'blocks_to_retarget')
    days_to_retarget: SeriesPattern1[Optional[Days]] = _at(SeriesPattern1, 'days_to_retarget')


class Windows(_Node, Generic[A]):
    _24h: SeriesPattern1[A] = _at(SeriesPattern1, '*_24h')
    _1w: SeriesPattern1[A] = _at(SeriesPattern1, '*_1w')
    _1m: SeriesPattern1[A] = _at(SeriesPattern1, '*_1m')
    _1y: SeriesPattern1[A] = _at(SeriesPattern1, '*_1y')


class AddressCount(_Node):
    block: SeriesPattern9[Count] = _at(SeriesPattern9, '*')
    avg: Windows[Optional[CountFract]] = _at(Windows, '*_avg')


class AddressesAddressCount(_Node):
    block: SeriesPattern25[Count] = _at(SeriesPattern25, '*')
    avg: Windows[Optional[CountFract]] = _at(Windows, '*_avg')


class AddressesActivity(_Node):
    reactivated: AddressesAddressCount = _at(AddressesAddressCount, '*_reactivated_address_count')
    sending: AddressCount = _at(AddressCount, '*_sending_address_count')
    receiving: AddressCount = _at(AddressCount, '*_receiving_address_count')
    bidirectional: AddressCount = _at(AddressCount, '*_bidirectional_address_count')
    active: AddressCount = _at(AddressCount, '*_active_address_count')


class NewAddressCount(_Node):
    block: SeriesPattern1[Count] = _at(SeriesPattern1, '*')
    sum: Windows[Count] = _at(Windows, '*_sum')


class Delta(_Node, Generic[A]):
    absolute: Windows[A] = _at(Windows, '*')
    percent: AddressesWindows = _at(AddressesWindows, '*')


class SharedCapital(_Node):
    total: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_capital')
    realized_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_realized_cap')
    in_profit: Part = _at(Part, '*_capital_in_profit')
    in_loss: Part = _at(Part, '*_capital_in_loss')
    delta: Delta[Optional[Dollars]] = _at(Delta, '*_capital_delta')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_capital_share')


class SharedSupply(_Node):
    total: SpotValue = _at(SpotValue, '*')
    in_profit: SupplyInProfit = _at(SupplyInProfit, '*')
    in_loss: AllSupplyInLoss = _at(AllSupplyInLoss, '*')
    delta: Delta[Optional[Bitcoin]] = _at(Delta, '*_supply_delta')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_supply_share')


class WeightedCohort(_Node):
    supply: SharedSupply = _at(SharedSupply, '*')
    capital: SharedCapital = _at(SharedCapital, '*')
    unrealized: Unrealized = _at(Unrealized, '*')
    cost_basis: CostBasis = _at(CostBasis, '*')


class CoinflowCohort(_Node):
    mobile: WeightedCohort = _at(WeightedCohort, '*_mobile')
    immobile: Side = _at(Side, '*_immobile')


class CointimeCohort(_Node):
    awake: WeightedCohort = _at(WeightedCohort, '*_awake')
    dormant: Side = _at(Side, '*_dormant')


class AgeAggregate(_Node, Generic[A]):
    all: A = _at(0, '')
    sth: A = _at(0, 'sth')
    lth: A = _at(0, 'lth')
    under_4m: A = _at(0, '*_under_4m')
    under_6m: A = _at(0, '*_under_6m')
    over_4m: A = _at(0, '*_over_4m')
    over_6m: A = _at(0, '*_over_6m')


class Capital(_Node):
    total: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*')
    realized_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, 'realized_cap')
    in_profit: Part = _at(Part, '*_in_profit')
    in_loss: Part = _at(Part, '*_in_loss')
    delta: Delta[Optional[Dollars]] = _at(Delta, '*_delta')


class HoldersSupply(_Node):
    total: HoldersSpotValue = _at(HoldersSpotValue, 'circulating_*')
    in_profit: SupplyInProfit = _at(SupplyInProfit, '')
    in_loss: AllSupplyInLoss = _at(AllSupplyInLoss, '')
    delta: Delta[Optional[Bitcoin]] = _at(Delta, '*_delta')


class UtxosCohortSupply(_Node):
    total: Value = _at(Value, '*')
    delta: Delta[Optional[Bitcoin]] = _at(Delta, '*_delta')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_share')


class CapitalViews(_Node):
    total: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_capital')
    realized_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_realized_cap')
    delta: Delta[Optional[Dollars]] = _at(Delta, '*_capital_delta')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_capital_share')


class CohortSupply(_Node):
    total: SpotValue = _at(SpotValue, '*')
    delta: Delta[Optional[Bitcoin]] = _at(Delta, '*_supply_delta')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_supply_share')


class CreationSupply(_Node):
    total: SpotValue = _at(SpotValue, '*')
    delta: Delta[Optional[Bitcoin]] = _at(Delta, '*_supply_delta')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_supply_share')
    in_profit: InProfit = _at(InProfit, '*')
    in_loss: InLoss = _at(InLoss, '*')


class WithDelta(_Node, Generic[A, B]):
    value: SeriesPattern1[A] = _at(SeriesPattern1, '*')
    delta: Delta[B] = _at(Delta, '*_delta')


class Supply(_Node):
    circulating: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, 'circulating_*')
    burned: ValueFlow = _at(ValueFlow, 'burned')
    unspendable_script: Value = _at(Value, 'unspendable_script_*')
    inflation_rate: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, 'inflation_rate')
    unmined: SeriesPattern1[Optional[Bitcoin]] = _at(SeriesPattern1, 'unmined_*')
    velocity: Velocity = _at(Velocity, 'velocity')
    market_cap: WithDelta[Optional[Dollars], Optional[Dollars]] = _at(WithDelta, 'market_cap')
    nvt: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, 'nvt')
    nvt_signal: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, 'nvt_signal')


class BalanceUtxos(_Node):
    count: WithDelta[Count, CountSigned] = _at(WithDelta, '*')


class ZeroBalance(_Node):
    funded: WithDelta[Count, CountSigned] = _at(WithDelta, '*_address_count')
    utxos: BalanceUtxos = _at(BalanceUtxos, '*_utxo_count')
    exposed: ExposedCount = _at(ExposedCount, '*_exposed_address_count')


class CreationCapital(_Node):
    total: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_capital')
    realized_cap: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_realized_cap')
    delta: Delta[Optional[Dollars]] = _at(Delta, '*_capital_delta')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_capital_share')
    in_profit: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_capital_in_profit')
    in_loss: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*_capital_in_loss')


class AgeCreationSupply(_Node):
    total: SpotValue = _at(SpotValue, '*')
    delta: Delta[Optional[Bitcoin]] = _at(Delta, '*_supply_delta')
    share: SeriesPattern1[Optional[Percent]] = _at(SeriesPattern1, '*_supply_share')
    in_profit: InProfit = _at(InProfit, '*')
    in_loss: InLoss = _at(InLoss, '*')
    aged_out: ValueFlow = _at(ValueFlow, '*_aged_out_supply')


class DataBytesSeries(_Node):
    block: SeriesPattern1[Bytes] = _at(SeriesPattern1, '*_bytes')
    cumulative: SeriesPattern1[Bytes] = _at(SeriesPattern1, '*_bytes_cumulative')
    sum: Windows[Bytes] = _at(Windows, '*_bytes_sum')
    chain_share: Share = _at(Share, '*_chain_share')


class Inscription(_Node):
    flag: SeriesPattern27[Boolean] = _at(SeriesPattern27, 'has_*')
    block: SeriesPattern1[Count] = _at(SeriesPattern1, '*_tx_count')
    cumulative: SeriesPattern1[Count] = _at(SeriesPattern1, '*_tx_count_cumulative')
    sum: Windows[Count] = _at(Windows, '*_tx_count_sum')
    share: Share = _at(Share, '*_tx_share')
    value: TxValue = _at(TxValue, '*_tx_value')
    fees: FeesSeries = _at(FeesSeries, '*')


class Vsize(_Node):
    tx: SeriesPattern27[VSize] = _at(SeriesPattern27, '*')
    min: SeriesPattern2[VSize] = _at(SeriesPattern2, '*_min')
    max: SeriesPattern2[VSize] = _at(SeriesPattern2, '*_max')
    p10: SeriesPattern8[VSize] = _at(SeriesPattern8, '*_p10')
    p25: SeriesPattern8[VSize] = _at(SeriesPattern8, '*_p25')
    median: SeriesPattern8[VSize] = _at(SeriesPattern8, '*_median')
    p75: SeriesPattern8[VSize] = _at(SeriesPattern8, '*_p75')
    p90: SeriesPattern8[VSize] = _at(SeriesPattern8, '*_p90')
    block: SeriesPattern5[VSize] = _at(SeriesPattern5, '*')
    cumulative: SeriesPattern1[VSize] = _at(SeriesPattern1, '*_cumulative')
    sum: Windows[VSize] = _at(Windows, '*_sum')


class TransactionsFlagged(_Node):
    flag: SeriesPattern27[Boolean] = _at(SeriesPattern27, 'is_*')
    block: SeriesPattern1[Count] = _at(SeriesPattern1, '*_tx_count')
    cumulative: SeriesPattern1[Count] = _at(SeriesPattern1, '*_tx_count_cumulative')
    sum: Windows[Count] = _at(Windows, '*_tx_count_sum')
    share: Share = _at(Share, '*_tx_share')
    value: TxValue = _at(TxValue, '*_tx_value')


class Patterns(_Node):
    coinjoin: TransactionsFlagged = _at(TransactionsFlagged, '*')
    consolidation: TransactionsFlagged = _at(TransactionsFlagged, 'consolidation')
    batch_payout: TransactionsFlagged = _at(TransactionsFlagged, 'batch_payout')


class Flagged(_Node):
    flag: SeriesPattern27[Boolean] = _at(SeriesPattern27, 'has_*')
    block: SeriesPattern1[Count] = _at(SeriesPattern1, '*_tx_count')
    cumulative: SeriesPattern1[Count] = _at(SeriesPattern1, '*_tx_count_cumulative')
    sum: Windows[Count] = _at(Windows, '*_tx_count_sum')
    share: Share = _at(Share, '*_tx_share')
    value: TxValue = _at(TxValue, '*_tx_value')


class Signatures(_Node):
    annex: Flagged = _at(Flagged, 'annex')
    sighash_all: Flagged = _at(Flagged, '*_all')
    sighash_none: Flagged = _at(Flagged, '*_none')
    sighash_single: Flagged = _at(Flagged, '*_single')
    sighash_default: Flagged = _at(Flagged, '*_default')
    sighash_anyone_can_pay: Flagged = _at(Flagged, '*_anyone_can_pay')


class TransactionsScripts(_Node):
    p2pk: Flagged = _at(Flagged, 'p2pk')
    p2pkh: Flagged = _at(Flagged, 'p2pkh')
    p2ms: Flagged = _at(Flagged, 'p2ms')
    p2sh: Flagged = _at(Flagged, 'p2sh')
    p2wpkh: Flagged = _at(Flagged, 'p2wpkh')
    p2wsh: Flagged = _at(Flagged, 'p2wsh')
    p2tr: Flagged = _at(Flagged, 'p2tr')
    p2a: Flagged = _at(Flagged, 'p2a')
    empty_script: Flagged = _at(Flagged, 'empty_*')
    unknown_script: Flagged = _at(Flagged, 'unknown_*')
    post_quantum_script: Flagged = _at(Flagged, 'post_quantum_*')
    fake_pubkey: Flagged = _at(Flagged, 'fake_pubkey')
    fake_scripthash: Flagged = _at(Flagged, 'fake_scripthash')


class TxCount(_Node):
    block: SeriesPattern1[Count] = _at(SeriesPattern1, '*_count')
    cumulative: SeriesPattern1[Count] = _at(SeriesPattern1, '*_count_cumulative')
    sum: Windows[Count] = _at(Windows, '*_count_sum')
    share: Share = _at(Share, '*_share')
    value: TxValue = _at(TxValue, '*_value')


class InputsFlowStats(_Node):
    block: SeriesPattern1[Count] = _at(SeriesPattern1, '*')
    cumulative: SeriesPattern1[Count] = _at(SeriesPattern1, '*_cumulative')
    sum: Windows[Count] = _at(Windows, '*_sum')
    avg: Windows[Optional[CountFract]] = _at(Windows, '*_avg')
    min: Windows[Count] = _at(Windows, '*_min')
    max: Windows[Count] = _at(Windows, '*_max')
    p10: Windows[Count] = _at(Windows, '*_p10')
    p25: Windows[Count] = _at(Windows, '*_p25')
    median: Windows[Count] = _at(Windows, '*_median')
    p75: Windows[Count] = _at(Windows, '*_p75')
    p90: Windows[Count] = _at(Windows, '*_p90')


class Fullness(_Node):
    block: SeriesPattern25[Optional[Percent]] = _at(SeriesPattern25, '*')
    avg: Windows[Optional[Percent]] = _at(Windows, '*_avg')
    min: Windows[Optional[Percent]] = _at(Windows, '*_min')
    max: Windows[Optional[Percent]] = _at(Windows, '*_max')
    p10: Windows[Optional[Percent]] = _at(Windows, '*_p10')
    p25: Windows[Optional[Percent]] = _at(Windows, '*_p25')
    median: Windows[Optional[Percent]] = _at(Windows, '*_median')
    p75: Windows[Optional[Percent]] = _at(Windows, '*_p75')
    p90: Windows[Optional[Percent]] = _at(Windows, '*_p90')


class Flow(_Node, Generic[A]):
    block: SeriesPattern1[A] = _at(SeriesPattern1, '*')
    cumulative: SeriesPattern1[A] = _at(SeriesPattern1, '*_cumulative')
    sum: Windows[A] = _at(Windows, '*_sum')


class ReserveRisk(_Node):
    value: SeriesPattern1[Optional[Float]] = _at(SeriesPattern1, '*')
    hodl_bank: SeriesPattern1[Optional[Float]] = _at(SeriesPattern1, 'hodl_bank')
    vocdd: Flow[Optional[DollarDaysPerCoin]] = _at(Flow, 'vocdd')


class CointimeValue(_Node):
    destroyed: Flow[Optional[DollarBlocks]] = _at(Flow, '*_destroyed')
    created: Flow[Optional[DollarBlocks]] = _at(Flow, '*_created')
    stored: Flow[Optional[DollarBlocks]] = _at(Flow, '*_stored')


class CointimeRange(_Node):
    coindays_created: Flow[Optional[CoinDays]] = _at(Flow, '*_coindays_created')
    coindays_consumed: Flow[Optional[CoinDays]] = _at(Flow, '*_coindays_consumed')
    wakefulness: SeriesPattern1[Optional[Ratio]] = _at(SeriesPattern1, '*_wakefulness')
    awake_to_dormant: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_awake_to_dormant')
    awake: Side = _at(Side, '*_awake')
    dormant: Side = _at(Side, '*_dormant')


class CointimeActivity(_Node):
    coinblocks_created: Flow[Optional[CoinBlocks]] = _at(Flow, '*_created')
    coinblocks_destroyed: Flow[Optional[CoinBlocks]] = _at(Flow, '*_destroyed')
    coinblocks_stored: Flow[Optional[CoinBlocks]] = _at(Flow, '*_stored')
    liveliness: SeriesPattern1[Optional[Ratio]] = _at(SeriesPattern1, 'liveliness')
    vaultedness: SeriesPattern1[Optional[Ratio]] = _at(SeriesPattern1, 'vaultedness')
    liveliness_to_vaultedness: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, 'liveliness_to_vaultedness')
    concurrent_liveliness: Windows[Optional[Ratio]] = _at(Windows, 'concurrent_liveliness')


class HoldersRealized(_Node):
    profit: Flow[Optional[Dollars]] = _at(Flow, '*_realized_profit')
    loss: Flow[Optional[Dollars]] = _at(Flow, '*_realized_loss')
    net_pnl: Flow[Optional[Dollars]] = _at(Flow, '*_net_realized_pnl')
    gross_pnl: Flow[Optional[Dollars]] = _at(Flow, '*_gross_realized_pnl')
    profit_to_loss: Windows[Optional[Multiple]] = _at(Windows, '*_realized_profit_to_loss')
    value_destroyed: Flow[Optional[Dollars]] = _at(Flow, '*_value_destroyed')
    peak_regret: Flow[Optional[Dollars]] = _at(Flow, '*_realized_peak_regret')
    sopr: Windows[Optional[Multiple]] = _at(Windows, '*_sopr')
    sell_side_risk_ratio: Windows[Optional[Ratio]] = _at(Windows, '*_sell_side_risk_ratio')


class AdjustedSopr(_Node):
    _24h: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_sopr_24h')
    _1w: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_sopr_1w')
    _1m: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_sopr_1m')
    _1y: SeriesPattern1[Optional[Multiple]] = _at(SeriesPattern1, '*_sopr_1y')
    value_created: Flow[Optional[Dollars]] = _at(Flow, '*_value_created')
    value_destroyed: Flow[Optional[Dollars]] = _at(Flow, '*_value_destroyed')


class AdjustedRealized(_Node):
    profit: Flow[Optional[Dollars]] = _at(Flow, '*_realized_profit')
    loss: Flow[Optional[Dollars]] = _at(Flow, '*_realized_loss')
    net_pnl: Flow[Optional[Dollars]] = _at(Flow, '*_net_realized_pnl')
    gross_pnl: Flow[Optional[Dollars]] = _at(Flow, '*_gross_realized_pnl')
    profit_to_loss: Windows[Optional[Multiple]] = _at(Windows, '*_realized_profit_to_loss')
    value_destroyed: Flow[Optional[Dollars]] = _at(Flow, '*_value_destroyed')
    peak_regret: Flow[Optional[Dollars]] = _at(Flow, '*_realized_peak_regret')
    sopr: Windows[Optional[Multiple]] = _at(Windows, '*_sopr')
    sell_side_risk_ratio: Windows[Optional[Ratio]] = _at(Windows, '*_sell_side_risk_ratio')
    adjusted_sopr: AdjustedSopr = _at(AdjustedSopr, '*_adjusted')


class HoldersActivity(_Node):
    transfer_volume: HoldersValueFlow = _at(HoldersValueFlow, '*_transfer_volume')
    coindays_destroyed: Flow[Optional[CoinDays]] = _at(Flow, '*_coindays_destroyed')
    dormancy: Windows[Optional[Days]] = _at(Windows, '*_dormancy')


class EventCount(_Node, Generic[A]):
    count: A = _at(0, '*_count')
    share: Share = _at(Share, '*_share')


class ReuseEvents(_Node):
    outputs: EventCount[Flow[Count]] = _at((EventCount, Flow), '*_output_to_exposed_address')
    inputs: EventCount[Flow[Count]] = _at((EventCount, Flow), '*_input_from_exposed_address')
    active: EventCount[AddressesAddressCount] = _at((EventCount, AddressesAddressCount), '*_active_exposed_address')


class AddressesReuse(_Node):
    count: FundedTotal = _at(FundedTotal, '*')
    supply: PredicateSupply = _at(PredicateSupply, '*_exposed_address')
    events: ReuseEvents = _at(ReuseEvents, '*')
    last_signed: LastSigned = _at(LastSigned, '*_last_signed')


class Reuse(_Node):
    count: FundedTotal = _at(FundedTotal, '')
    supply: PredicateSupply = _at(PredicateSupply, '*_address')
    events: ReuseEvents = _at(ReuseEvents, '')
    last_signed: LastSigned = _at(LastSigned, 'last_signed')
    all: CohortSupply = _at(CohortSupply, '*')
    inflow: ValueFlow = _at(ValueFlow, '*_address_inflow')
    revealed: ValueFlow = _at(ValueFlow, '*_address_revealed')
    outflow: ValueFlow = _at(ValueFlow, '*_address_outflow')
    top: TopExposed = _at(TopExposed, '*_address')
    half_address_count: SeriesPattern1[Count] = _at(SeriesPattern1, '*_address_supply_half_address_count')
    outflow_to_hidden_address: ValueFlow = _at(ValueFlow, '*_address_outflow_to_hidden_address')
    p2pk_outflow_to_hidden_address: ValueFlow = _at(ValueFlow, 'p2pk_*_address_outflow_to_hidden_address')
    never_spent: NeverSpent = _at(NeverSpent, 'never_spent_*_address')


class RespentEvents(_Node):
    outputs: EventCount[Flow[Count]] = _at((EventCount, Flow), '*_output_to_respent_address')
    inputs: EventCount[Flow[Count]] = _at((EventCount, Flow), '*_input_from_respent_address')
    active: EventCount[AddressesAddressCount] = _at((EventCount, AddressesAddressCount), '*_active_respent_address')


class Respent(_Node):
    count: RespentCount = _at(RespentCount, '*')
    supply: PredicateSupply = _at(PredicateSupply, '*_respent_address')
    events: RespentEvents = _at(RespentEvents, '*')


class ReusedEvents(_Node):
    outputs: EventCount[Flow[Count]] = _at((EventCount, Flow), '*_output_to_reused_address')
    inputs: EventCount[Flow[Count]] = _at((EventCount, Flow), '*_input_from_reused_address')
    active: EventCount[AddressesAddressCount] = _at((EventCount, AddressesAddressCount), '*_active_reused_address')


class AddressesReused(_Node):
    count: ReusedCount = _at(ReusedCount, '*')
    supply: PredicateSupply = _at(PredicateSupply, '*_reused_address')
    events: ReusedEvents = _at(ReusedEvents, '*')


class AddressSeries(_Node):
    funded: WithDelta[Count, CountSigned] = _at(WithDelta, '*_funded_address_count')
    empty: SeriesPattern1[Count] = _at(SeriesPattern1, '*_empty_address_count')
    total: SeriesPattern1[Count] = _at(SeriesPattern1, '*_total_address_count')
    new: NewAddressCount = _at(NewAddressCount, '*_new_address_count')
    activity: AddressesActivity = _at(AddressesActivity, '*')
    avg_balance: Value = _at(Value, '*_address_balance_avg')
    reused: AddressesReused = _at(AddressesReused, '*')
    respent: Respent = _at(Respent, '*')
    exposed: AddressesReuse = _at(AddressesReuse, '*')


class AddressType(_Node):
    p2pk: AddressSeries = _at(AddressSeries, '*')
    p2pkh: AddressSeries = _at(AddressSeries, 'p2pkh')
    p2sh: AddressSeries = _at(AddressSeries, 'p2sh')
    p2wpkh: AddressSeries = _at(AddressSeries, 'p2wpkh')
    p2wsh: AddressSeries = _at(AddressSeries, 'p2wsh')
    p2tr: AddressSeries = _at(AddressSeries, 'p2tr')


class Realized(_Node):
    profit: Flow[Optional[Dollars]] = _at(Flow, '*_profit')
    loss: Flow[Optional[Dollars]] = _at(Flow, '*_loss')


class Balance(_Node):
    funded: WithDelta[Count, CountSigned] = _at(WithDelta, '*_address_count')
    supply: CohortSupply = _at(CohortSupply, '*')
    capital: CapitalViews = _at(CapitalViews, '*')
    utxos: BalanceUtxos = _at(BalanceUtxos, '*_utxo_count')
    activity: Activity = _at(Activity, '*_transfer_volume')
    realized: Realized = _at(Realized, '*_realized')
    exposed: BalanceExposed = _at(BalanceExposed, '*_exposed_address')


class CreationActivity(_Node):
    transfer_volume: ValueFlow = _at(ValueFlow, '*_transfer_volume')
    coindays_destroyed: Flow[Optional[CoinDays]] = _at(Flow, '*_coindays_destroyed')


class OverYears(_Node):
    _1y: Flow[Optional[Dollars]] = _at(Flow, 'age_over_1y_*')
    _2y: Flow[Optional[Dollars]] = _at(Flow, 'age_over_2y_*')
    _3y: Flow[Optional[Dollars]] = _at(Flow, 'age_over_3y_*')
    _4y: Flow[Optional[Dollars]] = _at(Flow, 'age_over_4y_*')
    _5y: Flow[Optional[Dollars]] = _at(Flow, 'age_over_5y_*')
    _6y: Flow[Optional[Dollars]] = _at(Flow, 'age_over_6y_*')
    _7y: Flow[Optional[Dollars]] = _at(Flow, 'age_over_7y_*')
    _8y: Flow[Optional[Dollars]] = _at(Flow, 'age_over_8y_*')
    _10y: Flow[Optional[Dollars]] = _at(Flow, 'age_over_10y_*')
    _12y: Flow[Optional[Dollars]] = _at(Flow, 'age_over_12y_*')


class Unmoved(_Node):
    supply: UnmovedSupply = _at(UnmovedSupply, '*')
    supply_share: SupplyShare = _at(SupplyShare, '*')
    transfer_volume: TransferVolume = _at(TransferVolume, '*')
    realized_profit: OverYears = _at(OverYears, 'realized_profit')
    realized_loss: OverYears = _at(OverYears, 'realized_loss')


class CreationRealized(_Node):
    profit: Flow[Optional[Dollars]] = _at(Flow, '*_realized_profit')
    loss: Flow[Optional[Dollars]] = _at(Flow, '*_realized_loss')
    net_pnl: Flow[Optional[Dollars]] = _at(Flow, '*_net_realized_pnl')
    value_destroyed: Flow[Optional[Dollars]] = _at(Flow, '*_value_destroyed')


class AgeCreationActivity(_Node):
    transfer_volume: HoldersValueFlow = _at(HoldersValueFlow, '*_transfer_volume')
    coindays_destroyed: Flow[Optional[CoinDays]] = _at(Flow, '*_coindays_destroyed')
    coindays_created: Flow[Optional[CoinDays]] = _at(Flow, '*_coindays_created')


class CohortUtxos(_Node):
    count: WithDelta[Count, CountSigned] = _at(WithDelta, '*_utxo_count')
    spent_count: Flow[Count] = _at(Flow, '*_spent_utxo_count')


class Metrics(_Node):
    supply: HoldersSupply = _at(HoldersSupply, '*')
    capital: Capital = _at(Capital, 'capital')
    utxos: CohortUtxos = _at(CohortUtxos, '')
    activity: HoldersActivity = _at(HoldersActivity, '')
    realized: AdjustedRealized = _at(AdjustedRealized, '')
    unrealized: Unrealized = _at(Unrealized, '')
    cost_basis: HoldersCostBasis = _at(HoldersCostBasis, '')


class PostQuantum(_Node):
    supply: UtxosCohortSupply = _at(UtxosCohortSupply, '*_supply')
    utxos: CohortUtxos = _at(CohortUtxos, '*')
    outputs: Flow[Count] = _at(Flow, '*_output_count')


class Cohort(_Node):
    supply: CohortSupply = _at(CohortSupply, '*')
    capital: CapitalViews = _at(CapitalViews, '*')
    utxos: CohortUtxos = _at(CohortUtxos, '*')
    activity: Activity = _at(Activity, '*_transfer_volume')
    realized: Realized = _at(Realized, '*_realized')
    cost_basis: CohortCostBasis = _at(CohortCostBasis, '*')


class UtxosSpendableTypeSeries(_Node):
    p2pk: Cohort = _at(Cohort, 'p2pk')
    p2pkh: Cohort = _at(Cohort, 'p2pkh')
    p2ms: Cohort = _at(Cohort, 'p2ms')
    p2sh: Cohort = _at(Cohort, 'p2sh')
    p2wpkh: Cohort = _at(Cohort, 'p2wpkh')
    p2wsh: Cohort = _at(Cohort, 'p2wsh')
    p2tr: Cohort = _at(Cohort, 'p2tr')
    p2a: Cohort = _at(Cohort, 'p2a')
    empty_script: Cohort = _at(Cohort, 'empty_*')
    unknown_script: Cohort = _at(Cohort, 'unknown_*')


class Zero(_Node):
    utxos: CohortUtxos = _at(CohortUtxos, '*')


class AmountRange(_Node, Generic[A, B]):
    _0_sats: A = _at(0, '*_0_sats')
    _1_to_10_sats: B = _at(1, '*_1_to_10_sats')
    _10_to_100_sats: B = _at(1, '*_10_to_100_sats')
    _100_to_1k_sats: B = _at(1, '*_100_to_1k_sats')
    _1k_to_10k_sats: B = _at(1, '*_1k_to_10k_sats')
    _10k_to_100k_sats: B = _at(1, '*_10k_to_100k_sats')
    _100k_to_1m_sats: B = _at(1, '*_100k_to_1m_sats')
    _1m_to_10m_sats: B = _at(1, '*_1m_to_10m_sats')
    _10m_to_100m_sats: B = _at(1, '*_10m_to_100m_sats')
    _1_to_10_btc: B = _at(1, '*_1_to_10_btc')
    _10_to_100_btc: B = _at(1, '*_10_to_100_btc')
    _100_to_1k_btc: B = _at(1, '*_100_to_1k_btc')
    _1k_to_10k_btc: B = _at(1, '*_1k_to_10k_btc')
    _10k_to_100k_btc: B = _at(1, '*_10k_to_100k_btc')
    over_100k_btc: B = _at(1, '*_over_100k_btc')


class Utxos(_Node):
    amounts: AmountRange[Zero, Cohort] = _at((AmountRange, Zero, Cohort), '*')
    types: UtxosSpendableTypeSeries = _at(UtxosSpendableTypeSeries, 'script')
    post_quantum_script: PostQuantum = _at(PostQuantum, 'post_quantum_script')
    amount_gini: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, 'utxo_*_gini')


class CreationCohort(_Node, Generic[A, B, C, D, E, F]):
    supply: A = _at(0, '*')
    capital: B = _at(1, '*')
    utxos: CohortUtxos = _at(CohortUtxos, '*')
    activity: C = _at(2, '*')
    realized: D = _at(3, '*')
    unrealized: E = _at(4, '*')
    cost_basis: F = _at(5, '*')


class Entry(_Node):
    discount: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_discount')
    premium: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_premium')


class Holders(_Node):
    all: Metrics = _at(Metrics, 'supply')
    sth: CreationCohort[SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis] = _at((CreationCohort, SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis), 'sth')
    lth: CreationCohort[SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis] = _at((CreationCohort, SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis), 'lth')
    under_4m: CreationCohort[SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis] = _at((CreationCohort, SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis), '*_under_4m')
    under_6m: CreationCohort[SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis] = _at((CreationCohort, SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis), '*_under_6m')
    over_4m: CreationCohort[SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis] = _at((CreationCohort, SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis), '*_over_4m')
    over_6m: CreationCohort[SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis] = _at((CreationCohort, SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis), '*_over_6m')
    mvrv_z: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, 'mvrv_z')
    seller_exhaustion: SeriesPattern15[Optional[Float]] = _at(SeriesPattern15, 'seller_exhaustion')
    realized_to_market_cap: RealizedToMarketCap = _at(RealizedToMarketCap, 'to_market_cap')


class Vintage(_Node):
    _2009: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2009')
    _2010: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2010')
    _2011: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2011')
    _2012: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2012')
    _2013: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2013')
    _2014: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2014')
    _2015: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2015')
    _2016: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2016')
    _2017: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2017')
    _2018: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2018')
    _2019: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2019')
    _2020: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2020')
    _2021: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2021')
    _2022: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2022')
    _2023: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2023')
    _2024: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2024')
    _2025: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2025')
    _2026: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2026')
    _2027: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2027')
    _2028: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2028')


class ByHalvingEpoch(_Node):
    _0: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_0')
    _1: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_1')
    _2: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_2')
    _3: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_3')
    _4: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_4')
    _5: CreationCohort[CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis] = _at((CreationCohort, CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis), '*_5')


class AgeRange(_Node, Generic[A]):
    under_1h: A = _at(0, '*_under_1h')
    _1h_to_1d: A = _at(0, '*_1h_to_1d')
    _1d_to_1w: A = _at(0, '*_1d_to_1w')
    _1w_to_1m: A = _at(0, '*_1w_to_1m')
    _1m_to_2m: A = _at(0, '*_1m_to_2m')
    _2m_to_3m: A = _at(0, '*_2m_to_3m')
    _3m_to_4m: A = _at(0, '*_3m_to_4m')
    _4m_to_5m: A = _at(0, '*_4m_to_5m')
    _5m_to_6m: A = _at(0, '*_5m_to_6m')
    _6m_to_9m: A = _at(0, '*_6m_to_9m')
    _9m_to_1y: A = _at(0, '*_9m_to_1y')
    _1y_to_18m: A = _at(0, '*_1y_to_18m')
    _18m_to_2y: A = _at(0, '*_18m_to_2y')
    _2y_to_3y: A = _at(0, '*_2y_to_3y')
    _3y_to_4y: A = _at(0, '*_3y_to_4y')
    _4y_to_5y: A = _at(0, '*_4y_to_5y')
    _5y_to_6y: A = _at(0, '*_5y_to_6y')
    _6y_to_7y: A = _at(0, '*_6y_to_7y')
    _7y_to_8y: A = _at(0, '*_7y_to_8y')
    _8y_to_10y: A = _at(0, '*_8y_to_10y')
    _10y_to_12y: A = _at(0, '*_10y_to_12y')
    _12y_to_15y: A = _at(0, '*_12y_to_15y')
    over_15y: A = _at(0, '*_over_15y')


class Coinflow(_Node):
    age_ranges: AgeRange[Range] = _at((AgeRange, Range), '*')
    cohorts: AgeAggregate[CoinflowCohort] = _at((AgeAggregate, CoinflowCohort), '*')


class Cointime(_Node):
    activity: CointimeActivity = _at(CointimeActivity, 'coinblocks')
    age_ranges: AgeRange[CointimeRange] = _at((AgeRange, CointimeRange), '*')
    cohorts: AgeAggregate[CointimeCohort] = _at((AgeAggregate, CointimeCohort), '*')
    supply: CointimeSupply = _at(CointimeSupply, 'vaulted')
    value: CointimeValue = _at(CointimeValue, 'cointime_value')
    caps: Caps = _at(Caps, 'cap')
    prices: Prices = _at(Prices, 'price')
    adjusted: Adjusted = _at(Adjusted, 'cointime_adjusted')
    reserve_risk: ReserveRisk = _at(ReserveRisk, 'reserve_risk')


class Age(_Node):
    ranges: AgeRange[CreationCohort[AgeCreationSupply, CreationCapital, AgeCreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis]] = _at((AgeRange, (CreationCohort, AgeCreationSupply, CreationCapital, AgeCreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis)), '*')
    unmoved: Unmoved = _at(Unmoved, '*_over')
    unspent: TimeUnspent = _at(TimeUnspent, 'received_unspent_after')
    rhodl_ratio: SeriesPattern1[Optional[Ratio]] = _at(SeriesPattern1, 'rhodl_ratio')
    halving_epochs: ByHalvingEpoch = _at(ByHalvingEpoch, 'halving_epoch')
    vintages: Vintage = _at(Vintage, 'vintage')


class StratumV2(_Node):
    tagged_block_count: Flow[Count] = _at(Flow, '*')


class OutputCount(_Node):
    output_count: Flow[Count] = _at(Flow, '*')


class Reused(_Node):
    count: ReusedCount = _at(ReusedCount, '')
    supply: PredicateSupply = _at(PredicateSupply, 'reused_*')
    events: ReusedEvents = _at(ReusedEvents, '')
    direct: OutputCount = _at(OutputCount, 'output_back_to_input_*_count')


class Addresses(_Node):
    funded: WithDelta[Count, CountSigned] = _at(WithDelta, 'funded_*_count')
    empty: SeriesPattern1[Count] = _at(SeriesPattern1, 'empty_*_count')
    total: SeriesPattern1[Count] = _at(SeriesPattern1, 'total_*_count')
    new: NewAddressCount = _at(NewAddressCount, 'new_*_count')
    activity: AddressesActivity = _at(AddressesActivity, '')
    avg_balance: Value = _at(Value, '*_balance_avg')
    reused: Reused = _at(Reused, '*')
    respent: Respent = _at(Respent, '')
    exposed: Reuse = _at(Reuse, 'exposed')
    supply: CohortSupply = _at(CohortSupply, '*')
    capital: CapitalViews = _at(CapitalViews, '*')
    types: AddressType = _at(AddressType, 'p2pk')
    hidden: Hidden = _at(Hidden, 'hidden_*_outflow')
    balances: AmountRange[ZeroBalance, Balance] = _at((AmountRange, ZeroBalance, Balance), 'balance')
    holding: AddressesHolding = _at(AddressesHolding, 'balance_over')


class Sizes(_Node):
    over_42_bytes: OutputCount = _at(OutputCount, '*_42_bytes_output_count')
    over_520_bytes: OutputCount = _at(OutputCount, '*_520_bytes_output_count')
    over_10k_bytes: OutputCount = _at(OutputCount, '*_10k_bytes_output_count')


class Bucket(_Node):
    output_count: Flow[Count] = _at(Flow, '*_output_count')
    data_bytes: DataBytesSeries = _at(DataBytesSeries, '*_data')
    tx_count: Flow[Count] = _at(Flow, '*_tx_count')
    tx_share: Share = _at(Share, '*_tx_share')
    tx_vsize: Flow[VSize] = _at(Flow, '*_tx_vsize')
    fees: FeesSeries = _at(FeesSeries, '*')


class Policy(_Node):
    within_pre_v30_relay_limits: Bucket = _at(Bucket, '*_within_pre_v30_relay_limits')
    beyond_pre_v30_relay_limits: Bucket = _at(Bucket, '*_beyond_pre_v30_relay_limits')
    oversized: Bucket = _at(Bucket, '*_oversized')
    multiple: Bucket = _at(Bucket, '*_multiple')
    pre_v30_standard: Bucket = _at(Bucket, '*_pre_v30_standard', "Use `within_pre_v30_relay_limits`: the same series, by their current ids.")
    pre_v30_nonstandard: Bucket = _at(Bucket, '*_pre_v30_nonstandard', "Use `beyond_pre_v30_relay_limits`: the same series, by their current ids.")


class ByKind(_Node):
    runes: Bucket = _at(Bucket, '*_runes')
    witness_commitment: Bucket = _at(Bucket, '*_witness_commitment')
    veriblock: Bucket = _at(Bucket, '*_veriblock')
    omni: Bucket = _at(Bucket, '*_omni')
    stacks: Bucket = _at(Bucket, '*_stacks')
    blockstack: Bucket = _at(Bucket, '*_blockstack')
    colu: Bucket = _at(Bucket, '*_colu')
    open_assets: Bucket = _at(Bucket, '*_open_assets')
    komodo: Bucket = _at(Bucket, '*_komodo')
    coinspark: Bucket = _at(Bucket, '*_coinspark')
    poet: Bucket = _at(Bucket, '*_poet')
    docproof: Bucket = _at(Bucket, '*_docproof')
    factom: Bucket = _at(Bucket, '*_factom')
    eternity_wall: Bucket = _at(Bucket, '*_eternity_wall')
    bitproof: Bucket = _at(Bucket, '*_bitproof')
    ascribe: Bucket = _at(Bucket, '*_ascribe')
    stampery: Bucket = _at(Bucket, '*_stampery')
    bip47: Bucket = _at(Bucket, '*_bip47')
    bare_hash: Bucket = _at(Bucket, '*_bare_hash')
    text: Bucket = _at(Bucket, '*_text')
    empty: Bucket = _at(Bucket, '*_empty')
    unknown: Bucket = _at(Bucket, '*_unknown')


class OpReturn(_Node):
    flag: SeriesPattern27[Boolean] = _at(SeriesPattern27, 'has_*')
    output_count: Flow[Count] = _at(Flow, '*_output_count')
    data_bytes: DataBytesSeries = _at(DataBytesSeries, '*_data')
    tx_count: Flow[Count] = _at(Flow, '*_tx_count')
    tx_share: Share = _at(Share, '*_tx_share')
    tx_vsize: Flow[VSize] = _at(Flow, '*_tx_vsize')
    fees: FeesSeries = _at(FeesSeries, '*')
    protocols: ByKind = _at(ByKind, '*')
    policies: Policy = _at(Policy, '*')
    sizes: Sizes = _at(Sizes, '*_data_over')


class Spending(_Node):
    only_segwit: Flow[Count] = _at(Flow, 'only_segwit_*')
    only_legacy: Flow[Count] = _at(Flow, 'only_legacy_*')
    segwit_and_legacy: Flow[Count] = _at(Flow, 'segwit_and_legacy_*')


class Timelocks(_Node):
    height: Flow[Count] = _at(Flow, 'height_*')
    time: Flow[Count] = _at(Flow, 'time_*')
    unenforced: Flow[Count] = _at(Flow, 'unenforced_*')
    relative_height: Flow[Count] = _at(Flow, 'relative_height_*')
    relative_time: Flow[Count] = _at(Flow, 'relative_time_*')


class Payments(_Node):
    count: Flow[Count] = _at(Flow, '*')
    segwit_spending: Flow[Count] = _at(Flow, 'segwit_spending_*')
    rbf_signaling: Flow[Count] = _at(Flow, 'rbf_signaling_*')


class VsizeByEffectiveFeeRate(_Node):
    under_0p1_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_under_0p1_*')
    _0p1_to_0p25_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_0p1_to_0p25_*')
    _0p25_to_0p5_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_0p25_to_0p5_*')
    _0p5_to_1_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_0p5_to_1_*')
    _1_to_2_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_1_to_2_*')
    _2_to_5_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_2_to_5_*')
    _5_to_10_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_5_to_10_*')
    _10_to_25_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_10_to_25_*')
    _25_to_50_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_25_to_50_*')
    _50_to_100_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_50_to_100_*')
    _100_to_250_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_100_to_250_*')
    _250_to_500_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_250_to_500_*')
    _500_to_1k_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_500_to_1k_*')
    over_1k_sat_vb: Flow[VSize] = _at(Flow, 'effective_fee_rate_over_1k_*')


class TxCountByFeeRate(_Node):
    under_0p1_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_under_0p1_*')
    _0p1_to_0p25_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_0p1_to_0p25_*')
    _0p25_to_0p5_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_0p25_to_0p5_*')
    _0p5_to_1_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_0p5_to_1_*')
    _1_to_2_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_1_to_2_*')
    _2_to_5_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_2_to_5_*')
    _5_to_10_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_5_to_10_*')
    _10_to_25_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_10_to_25_*')
    _25_to_50_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_25_to_50_*')
    _50_to_100_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_50_to_100_*')
    _100_to_250_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_100_to_250_*')
    _250_to_500_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_250_to_500_*')
    _500_to_1k_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_500_to_1k_*')
    over_1k_sat_vb: Flow[Count] = _at(Flow, 'fee_rate_over_1k_*')


class ZeroFee(_Node):
    tx_count: Flow[Count] = _at(Flow, '*')


class Fees(_Node):
    fee: Fee = _at(Fee, '*_fee')
    above_cheapest_rate: TxValue = _at(TxValue, 'fees_above_cheapest_rate')
    fee_rate: SeriesPattern27[Optional[FeeRate]] = _at(SeriesPattern27, '*_fee_rate')
    effective_fee_rate: EffectiveFeeRate = _at(EffectiveFeeRate, '*_effective_fee_rate')
    cpfp_parent: TransactionsFlagged = _at(TransactionsFlagged, 'cpfp_parent')
    cpfp_child: TransactionsFlagged = _at(TransactionsFlagged, 'cpfp_child')
    zero_fee: ZeroFee = _at(ZeroFee, 'zero_fee_*_count')
    tx_count_by_fee_rate: TxCountByFeeRate = _at(TxCountByFeeRate, 'sat_vb_*_count')
    vsize_by_effective_fee_rate: VsizeByEffectiveFeeRate = _at(VsizeByEffectiveFeeRate, 'sat_vb_*_vsize')


class Features(_Node):
    one_input_one_output: Flow[Count] = _at(Flow, 'one_input_one_output_*_count')
    one_input_two_output: Flow[Count] = _at(Flow, 'one_input_two_output_*_count')
    bip69: Flow[Count] = _at(Flow, 'bip69_*_count')
    bip69_expected_by_chance: Flow[Optional[ExpectedCount]] = _at(Flow, 'bip69_expected_by_chance_*_count')
    scripts: TransactionsScripts = _at(TransactionsScripts, 'script')
    signatures: Signatures = _at(Signatures, 'sighash')
    segwit: TxCount = _at(TxCount, 'segwit_*')
    rbf_signaling: TransactionsFlagged = _at(TransactionsFlagged, 'rbf_signaling')
    dust_output: Flagged = _at(Flagged, 'dust_output')
    epobc: TransactionsFlagged = _at(TransactionsFlagged, 'epobc')
    one_input: TxCount = _at(TxCount, 'one_input_*')
    one_output: TxCount = _at(TxCount, 'one_output_*')


class ByType(_Node):
    p2pk: Flow[Count] = _at(Flow, 'coinbase_p2pk_*')
    p2pkh: Flow[Count] = _at(Flow, 'coinbase_p2pkh_*')
    p2ms: Flow[Count] = _at(Flow, 'coinbase_p2ms_*')
    p2sh: Flow[Count] = _at(Flow, 'coinbase_p2sh_*')
    p2wpkh: Flow[Count] = _at(Flow, 'coinbase_p2wpkh_*')
    p2wsh: Flow[Count] = _at(Flow, 'coinbase_p2wsh_*')
    p2tr: Flow[Count] = _at(Flow, 'coinbase_p2tr_*')
    p2a: Flow[Count] = _at(Flow, 'coinbase_p2a_*')
    empty_script: Flow[Count] = _at(Flow, 'coinbase_empty_script_*')
    unknown_script: Flow[Count] = _at(Flow, 'coinbase_unknown_script_*')
    op_return: Flow[Count] = _at(Flow, 'coinbase_op_return_*')


class Coinbase(_Node):
    count: Flow[Count] = _at(Flow, 'coinbase_*')
    types: ByType = _at(ByType, '*')


class OutputTypeSeries(_Node):
    value: ValueFlow = _at(ValueFlow, '*_value')
    count: Flow[Count] = _at(Flow, '*_count')
    share: Share = _at(Share, '*_share')
    tx_count: Flow[Count] = _at(Flow, '*_tx_count')
    tx_share: Share = _at(Share, '*_tx_share')


class SpentWithin(_Node):
    _1_block: Flow[Count] = _at(Flow, 'within_1_block_*')
    _6_blocks: Flow[Count] = _at(Flow, 'within_6_blocks_*')
    _144_blocks: Flow[Count] = _at(Flow, 'within_144_blocks_*')
    _2016_blocks: Flow[Count] = _at(Flow, 'within_2016_blocks_*')


class Opcodes(_Node):
    checksig: Flow[Count] = _at(Flow, 'op_checksig_*')
    checksigverify: Flow[Count] = _at(Flow, 'op_checksigverify_*')
    checkmultisig: Flow[Count] = _at(Flow, 'op_checkmultisig_*')
    checksigadd: Flow[Count] = _at(Flow, 'op_checksigadd_*')
    checklocktimeverify: Flow[Count] = _at(Flow, 'op_checklocktimeverify_*')
    checksequenceverify: Flow[Count] = _at(Flow, 'op_checksequenceverify_*')
    hash160: Flow[Count] = _at(Flow, 'op_hash160_*')
    sha256: Flow[Count] = _at(Flow, 'op_sha256_*')
    if_: Flow[Count] = _at(Flow, 'op_if_*')
    notif: Flow[Count] = _at(Flow, 'op_notif_*')


class Multisig(_Node):
    p2sh: Flow[Count] = _at(Flow, 'p2sh_*')
    p2sh_p2wsh: Flow[Count] = _at(Flow, 'p2sh_p2wsh_*')
    p2wsh: Flow[Count] = _at(Flow, 'p2wsh_*')


class NestedSegwit(_Node):
    p2wpkh: Flow[Count] = _at(Flow, 'p2sh_p2wpkh_*')
    p2wsh: Flow[Count] = _at(Flow, 'p2sh_p2wsh_*')


class Pubkeys(_Node):
    compressed: Flow[Count] = _at(Flow, 'compressed_*')
    uncompressed: Flow[Count] = _at(Flow, 'uncompressed_*')


class EcdsaSighashes(_Node):
    all: Flow[Count] = _at(Flow, 'sighash_all_*')
    none: Flow[Count] = _at(Flow, 'sighash_none_*')
    single: Flow[Count] = _at(Flow, 'sighash_single_*')
    all_anyone_can_pay: Flow[Count] = _at(Flow, 'sighash_all_anyone_can_pay_*')
    none_anyone_can_pay: Flow[Count] = _at(Flow, 'sighash_none_anyone_can_pay_*')
    single_anyone_can_pay: Flow[Count] = _at(Flow, 'sighash_single_anyone_can_pay_*')


class EcdsaLengths(_Node):
    _70_bytes: Flow[Count] = _at(Flow, 'ecdsa_70_*')
    _71_bytes: Flow[Count] = _at(Flow, 'ecdsa_71_*')
    _72_bytes: Flow[Count] = _at(Flow, 'ecdsa_72_*')
    _73_bytes: Flow[Count] = _at(Flow, 'ecdsa_73_*')
    _74_bytes: Flow[Count] = _at(Flow, 'ecdsa_74_*')
    over_74_bytes: Flow[Count] = _at(Flow, 'ecdsa_over_74_*')


class EcdsaSignatures(_Node):
    count: Flow[Count] = _at(Flow, 'ecdsa_*_count')
    bytes: Flow[Bytes] = _at(Flow, 'ecdsa_*_bytes')
    strict_der: Flow[Count] = _at(Flow, 'strict_der_ecdsa_*_count')
    low_r: Flow[Count] = _at(Flow, 'low_r_ecdsa_*_count')
    low_s: Flow[Count] = _at(Flow, 'low_s_ecdsa_*_count')
    low_r_low_s: Flow[Count] = _at(Flow, 'low_r_low_s_ecdsa_*_count')
    length: EcdsaLengths = _at(EcdsaLengths, 'bytes_*_count')
    sighash: EcdsaSighashes = _at(EcdsaSighashes, 'ecdsa_*_count')


class SchnorrSignatures(_Node):
    count: Flow[Count] = _at(Flow, '*_count')
    bytes: Flow[Bytes] = _at(Flow, '*_bytes')


class InputSignatures(_Node):
    schnorr: SchnorrSignatures = _at(SchnorrSignatures, 'schnorr_*')
    ecdsa: EcdsaSignatures = _at(EcdsaSignatures, '*')


class TypeSeries(_Node):
    count: Flow[Count] = _at(Flow, '*_count')
    share: Share = _at(Share, '*_share')
    tx_count: Flow[Count] = _at(Flow, '*_tx_count')
    tx_share: Share = _at(Share, '*_tx_share')


class Types(_Node):
    p2pk: OutputTypeSeries = _at(OutputTypeSeries, 'p2pk_*')
    p2pkh: OutputTypeSeries = _at(OutputTypeSeries, 'p2pkh_*')
    p2ms: OutputTypeSeries = _at(OutputTypeSeries, 'p2ms_*')
    p2sh: OutputTypeSeries = _at(OutputTypeSeries, 'p2sh_*')
    p2wpkh: OutputTypeSeries = _at(OutputTypeSeries, 'p2wpkh_*')
    p2wsh: OutputTypeSeries = _at(OutputTypeSeries, 'p2wsh_*')
    p2tr: OutputTypeSeries = _at(OutputTypeSeries, 'p2tr_*')
    p2a: OutputTypeSeries = _at(OutputTypeSeries, 'p2a_*')
    empty_script: OutputTypeSeries = _at(OutputTypeSeries, 'empty_script_*')
    unknown_script: OutputTypeSeries = _at(OutputTypeSeries, 'unknown_script_*')
    op_return: TypeSeries = _at(TypeSeries, 'op_return_*')


class Outputs(_Node):
    spending_txin_index: SeriesPattern31[TxInIndex] = _at(SeriesPattern31, 'spending_txin_index')
    spending_txin_height: SeriesPattern31[Height] = _at(SeriesPattern31, 'spending_txin_height')
    count: InputsFlowStats = _at(InputsFlowStats, '*_count')
    per_second: Windows[Optional[PerSecond]] = _at(Windows, 'outputs_per_second')
    non_op_return_count: Flow[Count] = _at(Flow, 'non_op_return_*_count')
    types: Types = _at(Types, '*')
    op_return_value: ValueFlow = _at(ValueFlow, 'op_return_value')
    coinbase: Coinbase = _at(Coinbase, '*_count')
    pubkeys: Pubkeys = _at(Pubkeys, 'pubkey_in_*_count')
    spendable_count: Flow[Count] = _at(Flow, 'spendable_*_count', "Use `non_op_return_count`: the same series, by their current ids.")


class SpendableTypeSeries(_Node):
    p2pk: TypeSeries = _at(TypeSeries, 'p2pk_*')
    p2pkh: TypeSeries = _at(TypeSeries, 'p2pkh_*')
    p2ms: TypeSeries = _at(TypeSeries, 'p2ms_*')
    p2sh: TypeSeries = _at(TypeSeries, 'p2sh_*')
    p2wpkh: TypeSeries = _at(TypeSeries, 'p2wpkh_*')
    p2wsh: TypeSeries = _at(TypeSeries, 'p2wsh_*')
    p2tr: TypeSeries = _at(TypeSeries, 'p2tr_*')
    p2a: TypeSeries = _at(TypeSeries, 'p2a_*')
    empty_script: TypeSeries = _at(TypeSeries, 'empty_script_*')
    unknown_script: TypeSeries = _at(TypeSeries, 'unknown_script_*')


class FlowStats(_Node, Generic[A, B]):
    block: SeriesPattern25[A] = _at(SeriesPattern25, '*')
    cumulative: SeriesPattern1[A] = _at(SeriesPattern1, '*_cumulative')
    sum: Windows[A] = _at(Windows, '*_sum')
    avg: Windows[B] = _at(Windows, '*_avg')
    min: Windows[A] = _at(Windows, '*_min')
    max: Windows[A] = _at(Windows, '*_max')
    p10: Windows[A] = _at(Windows, '*_p10')
    p25: Windows[A] = _at(Windows, '*_p25')
    median: Windows[A] = _at(Windows, '*_median')
    p75: Windows[A] = _at(Windows, '*_p75')
    p90: Windows[A] = _at(Windows, '*_p90')


class Averaged(_Node):
    block: SeriesPattern25[Seconds] = _at(SeriesPattern25, '*')
    cumulative: SeriesPattern1[Seconds] = _at(SeriesPattern1, '*_cumulative')
    sum: Windows[Seconds] = _at(Windows, '*_sum')
    avg: Windows[Optional[SecondsFract]] = _at(Windows, '*_avg')
    max: SeriesPattern7[Seconds] = _at(SeriesPattern7, '*_max')


class CumulativeFlow(_Node):
    block: SeriesPattern5[Count] = _at(SeriesPattern5, '*')
    cumulative: SeriesPattern1[Count] = _at(SeriesPattern1, '*_cumulative')
    sum: Windows[Count] = _at(Windows, '*_sum')


class Antpool(_Node):
    block_count: CumulativeFlow = _at(CumulativeFlow, '*')


class Groups(_Node):
    antpool: Antpool = _at(Antpool, '*')


class Pool(_Node):
    block_count: CumulativeFlow = _at(CumulativeFlow, '*_block_count')
    block_share: Share = _at(Share, '*_block_share')
    coinbase: Amount = _at(Amount, '*_coinbase')
    fees: PoolFees = _at(PoolFees, '*_fees')
    empty_block_count: CumulativeFlow = _at(CumulativeFlow, '*_empty_block_count')
    bip54_coinbase_locktime_block_count: CumulativeFlow = _at(CumulativeFlow, '*_bip54_coinbase_locktime_block_count')
    nonzero_coinbase_locktime_block_count: CumulativeFlow = _at(CumulativeFlow, '*_nonzero_coinbase_locktime_block_count')
    fee_rate_under_0p1_sat_vb_tx_count: CumulativeFlow = _at(CumulativeFlow, '*_fee_rate_under_0p1_sat_vb_tx_count')
    hashrate: Windows[Optional[Hashrate]] = _at(Windows, '*_hashrate')


class Pools(_Node):
    block_pool: SeriesPattern25[PoolSlug] = _at(SeriesPattern25, 'block_*')
    unknown: Pool = _at(Pool, '*_unknown')
    blockfills: Pool = _at(Pool, '*_blockfills')
    ultimuspool: Pool = _at(Pool, '*_ultimuspool')
    terrapool: Pool = _at(Pool, '*_terrapool')
    luxor: Pool = _at(Pool, '*_luxor')
    _1thash: Pool = _at(Pool, '*_1thash')
    cloverpool: Pool = _at(Pool, '*_cloverpool')
    bitfarms: Pool = _at(Pool, '*_bitfarms')
    huobipool: Pool = _at(Pool, '*_huobipool')
    wayicn: Pool = _at(Pool, '*_wayicn')
    canoepool: Pool = _at(Pool, '*_canoepool')
    btctop: Pool = _at(Pool, '*_btctop')
    bitcoincom: Pool = _at(Pool, '*_bitcoincom')
    _175btc: Pool = _at(Pool, '*_175btc')
    gbminers: Pool = _at(Pool, '*_gbminers')
    axbt: Pool = _at(Pool, '*_axbt')
    asicminer: Pool = _at(Pool, '*_asicminer')
    bitminter: Pool = _at(Pool, '*_bitminter')
    bitcoinrussia: Pool = _at(Pool, '*_bitcoinrussia')
    btcserv: Pool = _at(Pool, '*_btcserv')
    simplecoinus: Pool = _at(Pool, '*_simplecoinus')
    btcguild: Pool = _at(Pool, '*_btcguild')
    eligius: Pool = _at(Pool, '*_eligius')
    ozcoin: Pool = _at(Pool, '*_ozcoin')
    eclipsemc: Pool = _at(Pool, '*_eclipsemc')
    maxbtc: Pool = _at(Pool, '*_maxbtc')
    triplemining: Pool = _at(Pool, '*_triplemining')
    coinlab: Pool = _at(Pool, '*_coinlab')
    _50btc: Pool = _at(Pool, '*_50btc')
    ghashio: Pool = _at(Pool, '*_ghashio')
    stminingcorp: Pool = _at(Pool, '*_stminingcorp')
    bitparking: Pool = _at(Pool, '*_bitparking')
    mmpool: Pool = _at(Pool, '*_mmpool')
    polmine: Pool = _at(Pool, '*_polmine')
    kncminer: Pool = _at(Pool, '*_kncminer')
    bitalo: Pool = _at(Pool, '*_bitalo')
    f2pool: Pool = _at(Pool, '*_f2pool')
    hhtt: Pool = _at(Pool, '*_hhtt')
    megabigpower: Pool = _at(Pool, '*_megabigpower')
    mtred: Pool = _at(Pool, '*_mtred')
    nmcbit: Pool = _at(Pool, '*_nmcbit')
    yourbtcnet: Pool = _at(Pool, '*_yourbtcnet')
    givemecoins: Pool = _at(Pool, '*_givemecoins')
    braiinspool: Pool = _at(Pool, '*_braiinspool')
    antpool: Pool = _at(Pool, '*_antpool')
    multicoinco: Pool = _at(Pool, '*_multicoinco')
    bcpoolio: Pool = _at(Pool, '*_bcpoolio')
    cointerra: Pool = _at(Pool, '*_cointerra')
    kanopool: Pool = _at(Pool, '*_kanopool')
    solock: Pool = _at(Pool, '*_solock')
    ckpool: Pool = _at(Pool, '*_ckpool')
    nicehash: Pool = _at(Pool, '*_nicehash')
    bitclub: Pool = _at(Pool, '*_bitclub')
    bitcoinaffiliatenetwork: Pool = _at(Pool, '*_bitcoinaffiliatenetwork')
    btcc: Pool = _at(Pool, '*_btcc')
    bwpool: Pool = _at(Pool, '*_bwpool')
    exxbw: Pool = _at(Pool, '*_exxbw')
    bitsolo: Pool = _at(Pool, '*_bitsolo')
    bitfury: Pool = _at(Pool, '*_bitfury')
    _21inc: Pool = _at(Pool, '*_21inc')
    digitalbtc: Pool = _at(Pool, '*_digitalbtc')
    _8baochi: Pool = _at(Pool, '*_8baochi')
    mybtccoinpool: Pool = _at(Pool, '*_mybtccoinpool')
    tbdice: Pool = _at(Pool, '*_tbdice')
    hashpool: Pool = _at(Pool, '*_hashpool')
    nexious: Pool = _at(Pool, '*_nexious')
    bravomining: Pool = _at(Pool, '*_bravomining')
    hotpool: Pool = _at(Pool, '*_hotpool')
    okexpool: Pool = _at(Pool, '*_okexpool')
    bcmonster: Pool = _at(Pool, '*_bcmonster')
    _1hash: Pool = _at(Pool, '*_1hash')
    bixin: Pool = _at(Pool, '*_bixin')
    tatmaspool: Pool = _at(Pool, '*_tatmaspool')
    viabtc: Pool = _at(Pool, '*_viabtc')
    connectbtc: Pool = _at(Pool, '*_connectbtc')
    batpool: Pool = _at(Pool, '*_batpool')
    waterhole: Pool = _at(Pool, '*_waterhole')
    dcexploration: Pool = _at(Pool, '*_dcexploration')
    dcex: Pool = _at(Pool, '*_dcex')
    btpool: Pool = _at(Pool, '*_btpool')
    _58coin: Pool = _at(Pool, '*_58coin')
    bitcoinindia: Pool = _at(Pool, '*_bitcoinindia')
    shawnp0wers: Pool = _at(Pool, '*_shawnp0wers')
    phashio: Pool = _at(Pool, '*_phashio')
    rigpool: Pool = _at(Pool, '*_rigpool')
    haozhuzhu: Pool = _at(Pool, '*_haozhuzhu')
    _7pool: Pool = _at(Pool, '*_7pool')
    miningkings: Pool = _at(Pool, '*_miningkings')
    hashbx: Pool = _at(Pool, '*_hashbx')
    dpool: Pool = _at(Pool, '*_dpool')
    rawpool: Pool = _at(Pool, '*_rawpool')
    haominer: Pool = _at(Pool, '*_haominer')
    helix: Pool = _at(Pool, '*_helix')
    bitcoinukraine: Pool = _at(Pool, '*_bitcoinukraine')
    poolin: Pool = _at(Pool, '*_poolin')
    secretsuperstar: Pool = _at(Pool, '*_secretsuperstar')
    tigerpoolnet: Pool = _at(Pool, '*_tigerpoolnet')
    sigmapoolcom: Pool = _at(Pool, '*_sigmapoolcom')
    okpooltop: Pool = _at(Pool, '*_okpooltop')
    hummerpool: Pool = _at(Pool, '*_hummerpool')
    tangpool: Pool = _at(Pool, '*_tangpool')
    bytepool: Pool = _at(Pool, '*_bytepool')
    spiderpool: Pool = _at(Pool, '*_spiderpool')
    novablock: Pool = _at(Pool, '*_novablock')
    miningcity: Pool = _at(Pool, '*_miningcity')
    binancepool: Pool = _at(Pool, '*_binancepool')
    minerium: Pool = _at(Pool, '*_minerium')
    lubiancom: Pool = _at(Pool, '*_lubiancom')
    okkong: Pool = _at(Pool, '*_okkong')
    aaopool: Pool = _at(Pool, '*_aaopool')
    emcdpool: Pool = _at(Pool, '*_emcdpool')
    foundryusa: Pool = _at(Pool, '*_foundryusa')
    sbicrypto: Pool = _at(Pool, '*_sbicrypto')
    arkpool: Pool = _at(Pool, '*_arkpool')
    purebtccom: Pool = _at(Pool, '*_purebtccom')
    marapool: Pool = _at(Pool, '*_marapool')
    kucoinpool: Pool = _at(Pool, '*_kucoinpool')
    entrustcharitypool: Pool = _at(Pool, '*_entrustcharitypool')
    okminer: Pool = _at(Pool, '*_okminer')
    titan: Pool = _at(Pool, '*_titan')
    pegapool: Pool = _at(Pool, '*_pegapool')
    btcnuggets: Pool = _at(Pool, '*_btcnuggets')
    cloudhashing: Pool = _at(Pool, '*_cloudhashing')
    digitalxmintsy: Pool = _at(Pool, '*_digitalxmintsy')
    telco214: Pool = _at(Pool, '*_telco214')
    btcpoolparty: Pool = _at(Pool, '*_btcpoolparty')
    multipool: Pool = _at(Pool, '*_multipool')
    transactioncoinmining: Pool = _at(Pool, '*_transactioncoinmining')
    btcdig: Pool = _at(Pool, '*_btcdig')
    trickysbtcpool: Pool = _at(Pool, '*_trickysbtcpool')
    btcmp: Pool = _at(Pool, '*_btcmp')
    eobot: Pool = _at(Pool, '*_eobot')
    unomp: Pool = _at(Pool, '*_unomp')
    patels: Pool = _at(Pool, '*_patels')
    gogreenlight: Pool = _at(Pool, '*_gogreenlight')
    bitcoinindiapool: Pool = _at(Pool, '*_bitcoinindiapool')
    ekanembtc: Pool = _at(Pool, '*_ekanembtc')
    canoe: Pool = _at(Pool, '*_canoe')
    tiger: Pool = _at(Pool, '*_tiger')
    _1m1x: Pool = _at(Pool, '*_1m1x')
    zulupool: Pool = _at(Pool, '*_zulupool')
    secpool: Pool = _at(Pool, '*_secpool')
    ocean: Pool = _at(Pool, '*_ocean')
    whitepool: Pool = _at(Pool, '*_whitepool')
    wiz: Pool = _at(Pool, '*_wiz')
    wk057: Pool = _at(Pool, '*_wk057')
    futurebitapollosolo: Pool = _at(Pool, '*_futurebitapollosolo')
    carbonnegative: Pool = _at(Pool, '*_carbonnegative')
    portlandhodl: Pool = _at(Pool, '*_portlandhodl')
    phoenix: Pool = _at(Pool, '*_phoenix')
    neopool: Pool = _at(Pool, '*_neopool')
    maxipool: Pool = _at(Pool, '*_maxipool')
    bitfufupool: Pool = _at(Pool, '*_bitfufupool')
    gdpool: Pool = _at(Pool, '*_gdpool')
    miningdutch: Pool = _at(Pool, '*_miningdutch')
    publicpool: Pool = _at(Pool, '*_publicpool')
    miningsquared: Pool = _at(Pool, '*_miningsquared')
    innopolistech: Pool = _at(Pool, '*_innopolistech')
    btclab: Pool = _at(Pool, '*_btclab')
    parasite: Pool = _at(Pool, '*_parasite')
    redrockpool: Pool = _at(Pool, '*_redrockpool')
    est3lar: Pool = _at(Pool, '*_est3lar')
    braiinssolo: Pool = _at(Pool, '*_braiinssolo')
    solopoolcom: Pool = _at(Pool, '*_solopoolcom')
    noderunners: Pool = _at(Pool, '*_noderunners')
    dmnd: Pool = _at(Pool, '*_dmnd')
    trustpool: Pool = _at(Pool, '*_trustpool')
    _2miners: Pool = _at(Pool, '*_2miners')
    concentration: Concentration = _at(Concentration, 'pools_block_count')
    concentration_grouped: Concentration = _at(Concentration, 'pools_antpool_group_as_one_block_count')
    top_pool: SeriesPattern15[PoolSlug] = _at(SeriesPattern15, 'top_*')
    groups: Groups = _at(Groups, '*_antpool_group_block_count')
    stratum_v2: StratumV2 = _at(StratumV2, 'stratum_v2_tagged_block_count')
    btccom: Pool = _at(Pool, '*_btccom', "Use `cloverpool`: the same series, by their current ids.")


class Inputs(_Node):
    count: InputsFlowStats = _at(InputsFlowStats, 'input_*')
    per_second: Windows[Optional[PerSecond]] = _at(Windows, 'inputs_per_second')
    types: SpendableTypeSeries = _at(SpendableTypeSeries, 'input')
    signatures: InputSignatures = _at(InputSignatures, 'signature')
    pubkeys: Pubkeys = _at(Pubkeys, 'pubkey_in_input_*')
    nested_segwit: NestedSegwit = _at(NestedSegwit, 'input_*')
    multisig: Multisig = _at(Multisig, 'multisig_input_*')
    opcodes: Opcodes = _at(Opcodes, 'in_input_*')
    p2tr_script_path: Flow[Count] = _at(Flow, 'p2tr_script_path_input_*')
    inscriptions: Flow[Count] = _at(Flow, 'inscription_input_*')
    spent_within: SpentWithin = _at(SpentWithin, 'spent_utxo_*')
    same_block: Flow[Count] = _at(Flow, 'same_block_spent_utxo_*')
    oldest_output: SeriesPattern26[TxOutIndex] = _at(SeriesPattern26, 'oldest_spent_txout_index')
    oldest_output_height: SeriesPattern26[Height] = _at(SeriesPattern26, 'oldest_spent_txout_height')
    coinbase_witness: CumulativeFlow = _at(CumulativeFlow, 'coinbase_witness_block_*')
    spent_txout_height: SeriesPattern29[Height] = _at(SeriesPattern29, 'spent_txout_height')


class CoinbaseLocktime(_Node):
    nonzero: CumulativeFlow = _at(CumulativeFlow, 'nonzero_*')
    bip54: CumulativeFlow = _at(CumulativeFlow, 'bip54_*')


class VersionNumbers(_Node):
    v2: CumulativeFlow = _at(CumulativeFlow, 'version_2_*')
    v3: CumulativeFlow = _at(CumulativeFlow, 'version_3_*')
    v4: CumulativeFlow = _at(CumulativeFlow, 'version_4_*')


class VersionBits(_Node):
    bit0: CumulativeFlow = _at(CumulativeFlow, '*_0_block_count')
    bit1: CumulativeFlow = _at(CumulativeFlow, '*_1_block_count')
    bit2: CumulativeFlow = _at(CumulativeFlow, '*_2_block_count')
    bit3: CumulativeFlow = _at(CumulativeFlow, '*_3_block_count')
    bit4: CumulativeFlow = _at(CumulativeFlow, '*_4_block_count')
    bit5: CumulativeFlow = _at(CumulativeFlow, '*_5_block_count')
    bit6: CumulativeFlow = _at(CumulativeFlow, '*_6_block_count')
    bit7: CumulativeFlow = _at(CumulativeFlow, '*_7_block_count')
    bit8: CumulativeFlow = _at(CumulativeFlow, '*_8_block_count')
    bit9: CumulativeFlow = _at(CumulativeFlow, '*_9_block_count')
    bit10: CumulativeFlow = _at(CumulativeFlow, '*_10_block_count')
    bit11: CumulativeFlow = _at(CumulativeFlow, '*_11_block_count')
    bit12: CumulativeFlow = _at(CumulativeFlow, '*_12_block_count')


class Blocks(_Node):
    count: CumulativeFlow = _at(CumulativeFlow, '*_count')
    interval: Averaged = _at(Averaged, '*_interval')
    size: FlowStats[Bytes, Optional[BytesFract]] = _at(FlowStats, '*_size')
    weight: FlowStats[Weight, Optional[WeightFract]] = _at(FlowStats, '*_weight')
    sigop_cost: Flow[SigOps] = _at(Flow, '*_sigop_cost')
    fullness: Fullness = _at(Fullness, '*_fullness')
    difficulty: BlocksDifficulty = _at(BlocksDifficulty, 'difficulty')
    halving: Halving = _at(Halving, 'halving')
    empty_count: CumulativeFlow = _at(CumulativeFlow, 'empty_*_count')
    work: Flow[Optional[Work]] = _at(Flow, '*_work')
    version_bits: VersionBits = _at(VersionBits, 'version_bit')
    version_numbers: VersionNumbers = _at(VersionNumbers, 'or_higher_*_count')
    coinbase_locktime: CoinbaseLocktime = _at(CoinbaseLocktime, 'coinbase_locktime_*_count')
    coinbase_extra_nonce: SeriesPattern26[Count] = _at(SeriesPattern26, 'coinbase_extra_nonce')


class Price(_Node):
    open: SeriesPattern4[Optional[Dollars]] = _at(SeriesPattern4, '*_open')
    high: SeriesPattern4[Optional[Dollars]] = _at(SeriesPattern4, '*_high')
    low: SeriesPattern4[Optional[Dollars]] = _at(SeriesPattern4, '*_low')
    close: SeriesPattern4[Optional[Dollars]] = _at(SeriesPattern4, '*_close')
    ohlc: SeriesPattern6[OHLCDollars] = _at(SeriesPattern6, '*_ohlc')
    spot: SeriesPattern1[Optional[Dollars]] = _at(SeriesPattern1, '*')
    sats_per_dollar: SeriesPattern3[Sats] = _at(SeriesPattern3, 'sats_per_dollar')


class Timestamps(_Node):
    monotonic: SeriesPattern25[Timestamp] = _at(SeriesPattern25, '*_monotonic')
    period_start: SeriesPattern4[Timestamp] = _at(SeriesPattern4, '*')


class TxoutIndex(_Node):
    identity: SeriesPattern30[TxOutIndex] = _at(SeriesPattern30, '*')


class TxinIndex(_Node):
    identity: SeriesPattern28[TxInIndex] = _at(SeriesPattern28, '*')


class MappingsTxIndex(_Node):
    identity: SeriesPattern27[TxIndex] = _at(SeriesPattern27, '*_index')
    input_count: SeriesPattern27[Count] = _at(SeriesPattern27, '*_input_count')
    output_count: SeriesPattern27[Count] = _at(SeriesPattern27, '*_output_count')


class MappingsYear10(_Node):
    date: SeriesPattern22[Date] = _at(SeriesPattern22, '*')
    first_height: SeriesPattern22[Height] = _at(SeriesPattern22, 'first_height')


class MappingsYear1(_Node):
    date: SeriesPattern21[Date] = _at(SeriesPattern21, '*')
    first_height: SeriesPattern21[Height] = _at(SeriesPattern21, 'first_height')


class MappingsMonth6(_Node):
    date: SeriesPattern20[Date] = _at(SeriesPattern20, '*')
    first_height: SeriesPattern20[Height] = _at(SeriesPattern20, 'first_height')


class MappingsMonth3(_Node):
    date: SeriesPattern19[Date] = _at(SeriesPattern19, '*')
    first_height: SeriesPattern19[Height] = _at(SeriesPattern19, 'first_height')


class MappingsMonth1(_Node):
    date: SeriesPattern18[Date] = _at(SeriesPattern18, '*')
    first_height: SeriesPattern18[Height] = _at(SeriesPattern18, 'first_height')


class MappingsWeek1(_Node):
    date: SeriesPattern17[Date] = _at(SeriesPattern17, '*')
    first_height: SeriesPattern17[Height] = _at(SeriesPattern17, 'first_height')


class MappingsDay3(_Node):
    date: SeriesPattern16[Date] = _at(SeriesPattern16, '*')
    first_height: SeriesPattern16[Height] = _at(SeriesPattern16, 'first_height')


class MappingsDay1(_Node):
    date: SeriesPattern15[Date] = _at(SeriesPattern15, '*')
    first_height: SeriesPattern15[Height] = _at(SeriesPattern15, 'first_height')


class MappingsHour12(_Node):
    first_height: SeriesPattern14[Height] = _at(SeriesPattern14, '*')


class MappingsHour4(_Node):
    first_height: SeriesPattern13[Height] = _at(SeriesPattern13, '*')


class MappingsHour1(_Node):
    first_height: SeriesPattern12[Height] = _at(SeriesPattern12, '*')


class MappingsMinute30(_Node):
    first_height: SeriesPattern11[Height] = _at(SeriesPattern11, '*')


class MappingsMinute10(_Node):
    first_height: SeriesPattern10[Height] = _at(SeriesPattern10, '*')


class MappingsHalvingEpoch(_Node):
    first_height: SeriesPattern23[Height] = _at(SeriesPattern23, '*')


class MappingsDifficultyEpoch(_Node):
    first_height: SeriesPattern24[Height] = _at(SeriesPattern24, '*')


class MappingsHeight(_Node):
    minute10: SeriesPattern25[Minute10] = _at(SeriesPattern25, '*_minute10')
    minute30: SeriesPattern25[Minute30] = _at(SeriesPattern25, '*_minute30')
    hour1: SeriesPattern25[Hour1] = _at(SeriesPattern25, '*_hour1')
    hour4: SeriesPattern25[Hour4] = _at(SeriesPattern25, '*_hour4')
    hour12: SeriesPattern25[Hour12] = _at(SeriesPattern25, '*_hour12')
    day1: SeriesPattern25[Day1] = _at(SeriesPattern25, '*_day1')
    day3: SeriesPattern25[Day3] = _at(SeriesPattern25, '*_day3')
    difficulty_epoch: SeriesPattern25[DifficultyEpoch] = _at(SeriesPattern25, 'difficulty_epoch')
    halving_epoch: SeriesPattern25[HalvingEpoch] = _at(SeriesPattern25, 'halving_epoch')
    week1: SeriesPattern25[Week1] = _at(SeriesPattern25, '*_week1')
    month1: SeriesPattern25[Month1] = _at(SeriesPattern25, '*_month1')
    month3: SeriesPattern25[Month3] = _at(SeriesPattern25, '*_month3')
    month6: SeriesPattern25[Month6] = _at(SeriesPattern25, '*_month6')
    year1: SeriesPattern25[Year1] = _at(SeriesPattern25, '*_year1')
    year10: SeriesPattern25[Year10] = _at(SeriesPattern25, '*_year10')


class MappingsOpReturn(_Node):
    identity: SeriesPattern33[OpReturnOutputIndex] = _at(SeriesPattern33, '*')


class MappingsUnknownScript(_Node):
    identity: SeriesPattern43[UnknownScriptOutputIndex] = _at(SeriesPattern43, '*')


class EmptyScript(_Node):
    identity: SeriesPattern32[EmptyScriptOutputIndex] = _at(SeriesPattern32, '*')


class MappingsP2ms(_Node):
    identity: SeriesPattern35[P2MSOutputIndex] = _at(SeriesPattern35, '*')


class Script(_Node):
    p2ms: MappingsP2ms = _at(MappingsP2ms, 'p2ms_*')
    empty_script: EmptyScript = _at(EmptyScript, 'empty_script_*')
    unknown_script: MappingsUnknownScript = _at(MappingsUnknownScript, 'unknown_script_*')
    op_return: MappingsOpReturn = _at(MappingsOpReturn, 'op_return_*')


class MappingsP2a(_Node):
    identity: SeriesPattern34[P2AAddressIndex] = _at(SeriesPattern34, '*_index')
    address: SeriesPattern34[Address] = _at(SeriesPattern34, '*')


class MappingsP2tr(_Node):
    identity: SeriesPattern40[P2TRAddressIndex] = _at(SeriesPattern40, '*_index')
    address: SeriesPattern40[Address] = _at(SeriesPattern40, '*')


class MappingsP2wsh(_Node):
    identity: SeriesPattern42[P2WSHAddressIndex] = _at(SeriesPattern42, '*_index')
    address: SeriesPattern42[Address] = _at(SeriesPattern42, '*')


class MappingsP2wpkh(_Node):
    identity: SeriesPattern41[P2WPKHAddressIndex] = _at(SeriesPattern41, '*_index')
    address: SeriesPattern41[Address] = _at(SeriesPattern41, '*')


class MappingsP2sh(_Node):
    identity: SeriesPattern39[P2SHAddressIndex] = _at(SeriesPattern39, '*_index')
    address: SeriesPattern39[Address] = _at(SeriesPattern39, '*')


class MappingsP2pkh(_Node):
    identity: SeriesPattern38[P2PKHAddressIndex] = _at(SeriesPattern38, '*_index')
    address: SeriesPattern38[Address] = _at(SeriesPattern38, '*')


class MappingsP2pk33(_Node):
    identity: SeriesPattern36[P2PK33AddressIndex] = _at(SeriesPattern36, '*_index')
    address: SeriesPattern36[Address] = _at(SeriesPattern36, '*')


class MappingsP2pk65(_Node):
    identity: SeriesPattern37[P2PK65AddressIndex] = _at(SeriesPattern37, '*_index')
    address: SeriesPattern37[Address] = _at(SeriesPattern37, '*')


class IndexerOpReturn(_Node):
    first_index: SeriesPattern25[OpReturnOutputIndex] = _at(SeriesPattern25, 'first_*_output_index')
    tx_index: SeriesPattern33[TxIndex] = _at(SeriesPattern33, '*_output_tx_index')
    protocol: SeriesPattern33[OpReturnKind] = _at(SeriesPattern33, '*_protocol')
    post_op_return_bytes: SeriesPattern33[Bytes] = _at(SeriesPattern33, 'post_*_bytes')


class IndexerUnknownScript(_Node):
    first_index: SeriesPattern25[UnknownScriptOutputIndex] = _at(SeriesPattern25, 'first_*_output_index')
    tx_index: SeriesPattern43[TxIndex] = _at(SeriesPattern43, '*_output_tx_index')
    legacy_sigop_cost: SeriesPattern43[SigOps] = _at(SeriesPattern43, '*_legacy_sigop_cost')


class ScriptType(_Node):
    first_index: SeriesPattern25[EmptyScriptOutputIndex] = _at(SeriesPattern25, 'first_*_index')
    tx_index: SeriesPattern32[TxIndex] = _at(SeriesPattern32, '*_tx_index')


class IndexerP2ms(_Node):
    first_index: SeriesPattern25[P2MSOutputIndex] = _at(SeriesPattern25, 'first_*_output_index')
    tx_index: SeriesPattern35[TxIndex] = _at(SeriesPattern35, '*_output_tx_index')
    legacy_sigop_cost: SeriesPattern35[SigOps] = _at(SeriesPattern35, '*_legacy_sigop_cost')


class Scripts(_Node):
    p2ms: IndexerP2ms = _at(IndexerP2ms, 'p2ms')
    empty_script: ScriptType = _at(ScriptType, 'empty_*_output')
    unknown_script: IndexerUnknownScript = _at(IndexerUnknownScript, 'unknown_*')


class IndexerP2a(_Node):
    first_index: SeriesPattern25[P2AAddressIndex] = _at(SeriesPattern25, 'first_*_address_index')
    bytes: SeriesPattern34[P2ABytes] = _at(SeriesPattern34, '*_bytes')


class IndexerP2tr(_Node):
    first_index: SeriesPattern25[P2TRAddressIndex] = _at(SeriesPattern25, 'first_*_address_index')
    bytes: SeriesPattern40[P2TRBytes] = _at(SeriesPattern40, '*_bytes')


class IndexerP2wsh(_Node):
    first_index: SeriesPattern25[P2WSHAddressIndex] = _at(SeriesPattern25, 'first_*_address_index')
    bytes: SeriesPattern42[P2WSHBytes] = _at(SeriesPattern42, '*_bytes')


class IndexerP2wpkh(_Node):
    first_index: SeriesPattern25[P2WPKHAddressIndex] = _at(SeriesPattern25, 'first_*_address_index')
    bytes: SeriesPattern41[P2WPKHBytes] = _at(SeriesPattern41, '*_bytes')


class IndexerP2sh(_Node):
    first_index: SeriesPattern25[P2SHAddressIndex] = _at(SeriesPattern25, 'first_*_address_index')
    bytes: SeriesPattern39[P2SHBytes] = _at(SeriesPattern39, '*_bytes')


class IndexerP2pkh(_Node):
    first_index: SeriesPattern25[P2PKHAddressIndex] = _at(SeriesPattern25, 'first_*_address_index')
    bytes: SeriesPattern38[P2PKHBytes] = _at(SeriesPattern38, '*_bytes')


class IndexerP2pk33(_Node):
    first_index: SeriesPattern25[P2PK33AddressIndex] = _at(SeriesPattern25, 'first_*_address_index')
    bytes: SeriesPattern36[P2PK33Bytes] = _at(SeriesPattern36, '*_bytes')


class IndexerP2pk65(_Node):
    first_index: SeriesPattern25[P2PK65AddressIndex] = _at(SeriesPattern25, 'first_*_address_index')
    bytes: SeriesPattern37[P2PK65Bytes] = _at(SeriesPattern37, '*_bytes')


class Addrs(_Node, Generic[A, B, C, D, E, F, G, H]):
    p2pk65: A = _at(0, 'p2pk65_*')
    p2pk33: B = _at(1, 'p2pk33_*')
    p2pkh: C = _at(2, 'p2pkh_*')
    p2sh: D = _at(3, 'p2sh_*')
    p2wpkh: E = _at(4, 'p2wpkh_*')
    p2wsh: F = _at(5, 'p2wsh_*')
    p2tr: G = _at(6, 'p2tr_*')
    p2a: H = _at(7, 'p2a_*')


class Mappings(_Node):
    addresses: Addrs[MappingsP2pk65, MappingsP2pk33, MappingsP2pkh, MappingsP2sh, MappingsP2wpkh, MappingsP2wsh, MappingsP2tr, MappingsP2a] = _at((Addrs, MappingsP2pk65, MappingsP2pk33, MappingsP2pkh, MappingsP2sh, MappingsP2wpkh, MappingsP2wsh, MappingsP2tr, MappingsP2a), 'address')
    scripts: Script = _at(Script, 'output_index')
    height: MappingsHeight = _at(MappingsHeight, 'block')
    difficulty_epoch: MappingsDifficultyEpoch = _at(MappingsDifficultyEpoch, 'first_height')
    halving_epoch: MappingsHalvingEpoch = _at(MappingsHalvingEpoch, 'first_height')
    minute10: MappingsMinute10 = _at(MappingsMinute10, 'first_height')
    minute30: MappingsMinute30 = _at(MappingsMinute30, 'first_height')
    hour1: MappingsHour1 = _at(MappingsHour1, 'first_height')
    hour4: MappingsHour4 = _at(MappingsHour4, 'first_height')
    hour12: MappingsHour12 = _at(MappingsHour12, 'first_height')
    day1: MappingsDay1 = _at(MappingsDay1, '*')
    day3: MappingsDay3 = _at(MappingsDay3, '*')
    week1: MappingsWeek1 = _at(MappingsWeek1, '*')
    month1: MappingsMonth1 = _at(MappingsMonth1, '*')
    month3: MappingsMonth3 = _at(MappingsMonth3, '*')
    month6: MappingsMonth6 = _at(MappingsMonth6, '*')
    year1: MappingsYear1 = _at(MappingsYear1, '*')
    year10: MappingsYear10 = _at(MappingsYear10, '*')
    tx_index: MappingsTxIndex = _at(MappingsTxIndex, 'tx')
    txin_index: TxinIndex = _at(TxinIndex, 'txin_index')
    txout_index: TxoutIndex = _at(TxoutIndex, 'txout_index')
    timestamp: Timestamps = _at(Timestamps, 'timestamp')


class IndexerOutputs(_Node):
    first_txout_index: SeriesPattern25[TxOutIndex] = _at(SeriesPattern25, 'first_txout_index')
    value: SeriesPattern30[Sats] = _at(SeriesPattern30, '*_value')
    output_type: SeriesPattern30[OutputType] = _at(SeriesPattern30, '*_type')
    type_index: SeriesPattern30[TypeIndex] = _at(SeriesPattern30, 'type_index')


class IndexerInputs(_Node):
    first_txin_index: SeriesPattern25[TxInIndex] = _at(SeriesPattern25, 'first_txin_*')
    outpoint: SeriesPattern29[OutPoint] = _at(SeriesPattern29, 'outpoint')
    txout_index: SeriesPattern29[TxOutIndex] = _at(SeriesPattern29, 'spent_txout_*')
    tx_index: SeriesPattern28[TxIndex] = _at(SeriesPattern28, 'input_tx_*')
    output_type: SeriesPattern28[OutputType] = _at(SeriesPattern28, 'output_type')
    type_index: SeriesPattern29[TypeIndex] = _at(SeriesPattern29, 'type_*')
    value: SeriesPattern28[Sats] = _at(SeriesPattern28, 'input_value')


class CountSeries(_Node):
    block: SeriesPattern25[Count] = _at(SeriesPattern25, '*')


class VersionCount(_Node, Generic[A]):
    v1: A = _at(0, 'v1_*')
    v2: A = _at(0, 'v2_*')
    v3: A = _at(0, 'v3_*')
    other: A = _at(0, 'other_version_*')


class Transactions(_Node):
    count: InputsFlowStats = _at(InputsFlowStats, '*_count')
    plain: TxCount = _at(TxCount, 'plain_*')
    features: Features = _at(Features, '*')
    vsize: Vsize = _at(Vsize, '*_vsize')
    fees: Fees = _at(Fees, '*')
    inscription: Inscription = _at(Inscription, 'inscription')
    patterns: Patterns = _at(Patterns, 'coinjoin')
    nonstandard: TransactionsFlagged = _at(TransactionsFlagged, 'nonstandard')
    versions: VersionCount[TxCount] = _at((VersionCount, TxCount), '*')
    transfer_volume: ValueFlow = _at(ValueFlow, 'transfer_volume')
    payments: Payments = _at(Payments, 'payment_count')
    timelocks: Timelocks = _at(Timelocks, 'locktime_*_count')
    spending: Spending = _at(Spending, 'spending_*_count')
    ephemeral_dust: Flow[Count] = _at(Flow, 'ephemeral_dust_spending_*_count')
    same_block_spending: Flow[Count] = _at(Flow, 'same_block_spending_*_count')
    per_second: Windows[Optional[PerSecond]] = _at(Windows, '*_per_second')


class IndexerFeature(_Node):
    flag: SeriesPattern27[Boolean] = _at(SeriesPattern27, 'is_*')
    block: SeriesPattern25[Count] = _at(SeriesPattern25, '*_tx_count')


class Feature(_Node):
    flag: SeriesPattern27[Boolean] = _at(SeriesPattern27, 'has_*')
    block: SeriesPattern25[Count] = _at(SeriesPattern25, '*_tx_count')


class TransactionFeatures(_Node):
    p2pk: Feature = _at(Feature, 'p2pk')
    p2pkh: Feature = _at(Feature, 'p2pkh')
    p2ms: Feature = _at(Feature, 'p2ms')
    p2sh: Feature = _at(Feature, 'p2sh')
    p2wpkh: Feature = _at(Feature, 'p2wpkh')
    p2wsh: Feature = _at(Feature, 'p2wsh')
    p2tr: Feature = _at(Feature, 'p2tr')
    p2a: Feature = _at(Feature, 'p2a')
    empty_script: Feature = _at(Feature, 'empty_script')
    unknown_script: Feature = _at(Feature, 'unknown_script')
    post_quantum_script: Feature = _at(Feature, 'post_quantum_script')
    op_return: Feature = _at(Feature, 'op_return')
    fake_pubkey: Feature = _at(Feature, 'fake_pubkey')
    fake_scripthash: Feature = _at(Feature, 'fake_scripthash')
    inscription: Feature = _at(Feature, 'inscription')
    annex: Feature = _at(Feature, 'annex')
    sighash_all: Feature = _at(Feature, '*_all')
    sighash_none: Feature = _at(Feature, '*_none')
    sighash_single: Feature = _at(Feature, '*_single')
    sighash_default: Feature = _at(Feature, '*_default')
    sighash_anyone_can_pay: Feature = _at(Feature, '*_anyone_can_pay')
    rbf_signaling: IndexerFeature = _at(IndexerFeature, 'rbf_signaling')
    dust_output: Feature = _at(Feature, 'dust_output')
    epobc: IndexerFeature = _at(IndexerFeature, 'epobc')
    one_input: CountSeries = _at(CountSeries, 'one_input_tx_count')
    one_output: CountSeries = _at(CountSeries, 'one_output_tx_count')


class IndexerTransactions(_Node):
    first_tx_index: SeriesPattern25[TxIndex] = _at(SeriesPattern25, 'first_*_index')
    txid: SeriesPattern27[Txid] = _at(SeriesPattern27, 'txid')
    version: SeriesPattern27[TxVersion] = _at(SeriesPattern27, '*_version')
    locktime: SeriesPattern27[RawLockTime] = _at(SeriesPattern27, '*_locktime')
    weight: SeriesPattern27[Weight] = _at(SeriesPattern27, '*_weight')
    size: SeriesPattern27[Bytes] = _at(SeriesPattern27, '*_size')
    sigop_cost: SeriesPattern27[SigOps] = _at(SeriesPattern27, '*_sigop_cost')
    first_txin_index: SeriesPattern27[TxInIndex] = _at(SeriesPattern27, 'first_txin_index')
    first_txout_index: SeriesPattern27[TxOutIndex] = _at(SeriesPattern27, 'first_txout_index')
    features: TransactionFeatures = _at(TransactionFeatures, 'sighash')
    versions: VersionCount[CountSeries] = _at((VersionCount, CountSeries), '*_count')


class IndexerBlocks(_Node):
    blockhash: SeriesPattern25[BlockHash] = _at(SeriesPattern25, 'blockhash')
    coinbase_tag: SeriesPattern25[CoinbaseTag] = _at(SeriesPattern25, 'coinbase_tag')
    timestamp: SeriesPattern25[Timestamp] = _at(SeriesPattern25, 'timestamp')
    median_time: SeriesPattern25[Timestamp] = _at(SeriesPattern25, 'median_time')
    size: SeriesPattern25[Bytes] = _at(SeriesPattern25, 'block_size')
    weight: SeriesPattern25[Weight] = _at(SeriesPattern25, 'block_weight')
    segwit_tx_count: SeriesPattern25[Count] = _at(SeriesPattern25, '*_count')
    segwit_tx_size: SeriesPattern25[Bytes] = _at(SeriesPattern25, '*_size')
    segwit_tx_weight: SeriesPattern25[Weight] = _at(SeriesPattern25, '*_weight')


class Indexer(_Node):
    blocks: IndexerBlocks = _at(IndexerBlocks, 'segwit_*')
    transactions: IndexerTransactions = _at(IndexerTransactions, '*')
    inputs: IndexerInputs = _at(IndexerInputs, 'index')
    outputs: IndexerOutputs = _at(IndexerOutputs, 'output')
    addresses: Addrs[IndexerP2pk65, IndexerP2pk33, IndexerP2pkh, IndexerP2sh, IndexerP2wpkh, IndexerP2wsh, IndexerP2tr, IndexerP2a] = _at((Addrs, IndexerP2pk65, IndexerP2pk33, IndexerP2pkh, IndexerP2sh, IndexerP2wpkh, IndexerP2wsh, IndexerP2tr, IndexerP2a), '')
    scripts: Scripts = _at(Scripts, 'script')
    op_return: IndexerOpReturn = _at(IndexerOpReturn, 'op_return')


class SeriesTree(_Node):
    indexer: Indexer = _at(Indexer, 'tx')
    mappings: Mappings = _at(Mappings, 'date')
    price: Price = _at(Price, 'price')
    blocks: Blocks = _at(Blocks, 'block')
    inputs: Inputs = _at(Inputs, 'count')
    outputs: Outputs = _at(Outputs, 'output')
    transactions: Transactions = _at(Transactions, 'tx')
    mining: Mining = _at(Mining, 'hash')
    op_return: OpReturn = _at(OpReturn, 'op_return')
    pools: Pools = _at(Pools, 'pool')
    patoshi: Patoshi = _at(Patoshi, 'patoshi')
    utxo_set: UtxoSetSeries = _at(UtxoSetSeries, 'circulating_supply')
    market: Market = _at(Market, 'price')
    age: Age = _at(Age, 'age')
    utxos: Utxos = _at(Utxos, 'amount')
    addresses: Addresses = _at(Addresses, 'address')
    holders: Holders = _at(Holders, 'age')
    entry: Entry = _at(Entry, 'entry')
    profitability: Profitability = _at(Profitability, 'sth')
    supply: Supply = _at(Supply, 'supply')
    cointime: Cointime = _at(Cointime, 'age')
    coinflow: Coinflow = _at(Coinflow, 'age')
    bedrock: Bedrock = _at(Bedrock, 'bedrock')
    rarity_meter: RarityMeter = _at(RarityMeter, 'rarity')


if TYPE_CHECKING:
    Exposed = Reuse
    AddressesReuseEvents = ReusedEvents
    EntrySupply = AwakeEntrySupply
    EntryCapital = AwakeEntryCapital
    AwakeEntrySupplyBelowP99_9Floor = AwakeEntrySupplyBetweenP95AndP98Floors
    MobileEntrySupplyBelowP99_9Floor = MobileEntrySupplyBetweenP95AndP98Floors
    UnweightedEntrySupplyBelowP99_9Floor = UnweightedEntrySupplyBetweenP95AndP98Floors

_RELEASED_TYPES = {
    'Exposed': ('Reuse', "Use `Reuse`: the same type under its current name, with every field it had."),
    'AddressesReuseEvents': ('ReusedEvents', "Use `ReusedEvents`: the same type under its current name, with every field it had."),
    'EntrySupply': ('AwakeEntrySupply', "Use `AwakeEntrySupply`: the same type under its current name, with every field it had."),
    'EntryCapital': ('AwakeEntryCapital', "Use `AwakeEntryCapital`: the same type under its current name, with every field it had."),
    'AwakeEntrySupplyBelowP99_9Floor': ('AwakeEntrySupplyBetweenP95AndP98Floors', "Use `AwakeEntrySupplyBetweenP95AndP98Floors`: the same type under its current name, with every field it had."),
    'MobileEntrySupplyBelowP99_9Floor': ('MobileEntrySupplyBetweenP95AndP98Floors', "Use `MobileEntrySupplyBetweenP95AndP98Floors`: the same type under its current name, with every field it had."),
    'UnweightedEntrySupplyBelowP99_9Floor': ('UnweightedEntrySupplyBetweenP95AndP98Floors', "Use `UnweightedEntrySupplyBetweenP95AndP98Floors`: the same type under its current name, with every field it had."),
}


def __getattr__(name: str) -> Any:
    if name in _RELEASED_TYPES:
        current, note = _RELEASED_TYPES[name]
        warnings.warn(f'{name} is deprecated. {note}', DeprecationWarning, stacklevel=2)
        return globals()[current]
    raise AttributeError(f'module {__name__!r} has no attribute {name!r}')


class BitviewClient(BitviewClientBase):
    """A method per API endpoint, and the typed series tree."""

    VERSION = "v2026.12.6"

    INDEXES = [
      "minute10",
      "minute30",
      "hour1",
      "hour4",
      "hour12",
      "day1",
      "day3",
      "week1",
      "month1",
      "month3",
      "month6",
      "year1",
      "year10",
      "halving_epoch",
      "difficulty_epoch",
      "height",
      "tx_index",
      "txin_index",
      "txout_index",
      "empty_script_output_index",
      "op_return_output_index",
      "p2a_address_index",
      "p2ms_output_index",
      "p2pk33_address_index",
      "p2pk65_address_index",
      "p2pkh_address_index",
      "p2sh_address_index",
      "p2tr_address_index",
      "p2wpkh_address_index",
      "p2wsh_address_index",
      "unknown_script_output_index"
    ]

    POOL_SLUG_TO_NAME = {
      "175btc": "175btc",
      "1hash": "1Hash",
      "1m1x": "1M1X",
      "1thash": "1THash",
      "21inc": "21 Inc.",
      "2miners": "2Miners",
      "50btc": "50BTC",
      "58coin": "58COIN",
      "7pool": "7pool",
      "8baochi": "8baochi",
      "aaopool": "AAO Pool",
      "antpool": "AntPool",
      "arkpool": "ArkPool",
      "asicminer": "ASICMiner",
      "axbt": "A-XBT",
      "batpool": "BATPOOL",
      "bcmonster": "BCMonster",
      "bcpoolio": "bcpool.io",
      "binancepool": "Binance Pool",
      "bitalo": "Bitalo",
      "bitclub": "BitClub",
      "bitcoinaffiliatenetwork": "Bitcoin Affiliate Network",
      "bitcoincom": "Bitcoin.com",
      "bitcoinindia": "Bitcoin India",
      "bitcoinindiapool": "BitcoinIndia",
      "bitcoinrussia": "BitcoinRussia",
      "bitcoinukraine": "Bitcoin-Ukraine",
      "bitfarms": "Bitfarms",
      "bitfufupool": "BitFuFuPool",
      "bitfury": "BitFury",
      "bitminter": "BitMinter",
      "bitparking": "Bitparking",
      "bitsolo": "Bitsolo",
      "bixin": "Bixin",
      "blockfills": "BlockFills",
      "braiinspool": "Braiins Pool",
      "braiinssolo": "Braiins Solo",
      "bravomining": "Bravo Mining",
      "btcc": "BTCC",
      "btcdig": "BTCDig",
      "btcguild": "BTC Guild",
      "btclab": "BTCLab",
      "btcmp": "BTCMP",
      "btcnuggets": "BTC Nuggets",
      "btcpoolparty": "BTC Pool Party",
      "btcserv": "BTCServ",
      "btctop": "BTC.TOP",
      "btpool": "BTPOOL",
      "bwpool": "BWPool",
      "bytepool": "BytePool",
      "canoe": "CANOE",
      "canoepool": "CanoePool",
      "carbonnegative": "Carbon Negative",
      "ckpool": "CKPool",
      "cloudhashing": "CloudHashing",
      "cloverpool": "CloverPool",
      "coinlab": "CoinLab",
      "cointerra": "Cointerra",
      "connectbtc": "ConnectBTC",
      "dcex": "DCEX",
      "dcexploration": "DCExploration",
      "digitalbtc": "digitalBTC",
      "digitalxmintsy": "digitalX Mintsy",
      "dmnd": "DMND",
      "dpool": "DPOOL",
      "eclipsemc": "EclipseMC",
      "ekanembtc": "EkanemBTC",
      "eligius": "Eligius",
      "emcdpool": "EMCDPool",
      "entrustcharitypool": "Entrust Charity Pool",
      "eobot": "Eobot",
      "est3lar": "Est3lar",
      "exxbw": "EXX&BW",
      "f2pool": "F2Pool",
      "foundryusa": "Foundry USA",
      "futurebitapollosolo": "FutureBit Apollo Solo",
      "gbminers": "GBMiners",
      "gdpool": "GDPool",
      "ghashio": "GHash.IO",
      "givemecoins": "Give Me Coins",
      "gogreenlight": "GoGreenLight",
      "haominer": "haominer",
      "haozhuzhu": "HAOZHUZHU",
      "hashbx": "HashBX",
      "hashpool": "HASHPOOL",
      "helix": "Helix",
      "hhtt": "HHTT",
      "hotpool": "HotPool",
      "hummerpool": "Hummerpool",
      "huobipool": "Huobi.pool",
      "innopolistech": "Innopolis Tech",
      "kanopool": "KanoPool",
      "kncminer": "KnCMiner",
      "kucoinpool": "KuCoinPool",
      "lubiancom": "Lubian.com",
      "luxor": "Luxor",
      "marapool": "MARA Pool",
      "maxbtc": "MaxBTC",
      "maxipool": "MaxiPool",
      "megabigpower": "MegaBigPower",
      "minerium": "Minerium",
      "miningcity": "MiningCity",
      "miningdutch": "Mining-Dutch",
      "miningkings": "MiningKings",
      "miningsquared": "Mining Squared",
      "mmpool": "mmpool",
      "mtred": "Mt Red",
      "multicoinco": "MultiCoin.co",
      "multipool": "Multipool",
      "mybtccoinpool": "myBTCcoin Pool",
      "neopool": "Neopool",
      "nexious": "Nexious",
      "nicehash": "NiceHash",
      "nmcbit": "NMCbit",
      "noderunners": "Noderunners",
      "novablock": "NovaBlock",
      "ocean": "OCEAN",
      "okexpool": "OKExPool",
      "okkong": "OKKONG",
      "okminer": "OKMINER",
      "okpooltop": "okpool.top",
      "ozcoin": "OzCoin",
      "parasite": "Parasite",
      "patels": "Patels",
      "pegapool": "PEGA Pool",
      "phashio": "PHash.IO",
      "phoenix": "Phoenix",
      "polmine": "Polmine",
      "poolin": "Poolin",
      "portlandhodl": "Portland.HODL",
      "publicpool": "Public Pool",
      "purebtccom": "PureBTC.COM",
      "rawpool": "Rawpool",
      "redrockpool": "RedRock Pool",
      "rigpool": "RigPool",
      "sbicrypto": "SBI Crypto",
      "secpool": "SECPOOL",
      "secretsuperstar": "SecretSuperstar",
      "shawnp0wers": "shawnp0wers",
      "sigmapoolcom": "Sigmapool.com",
      "simplecoinus": "simplecoin.us",
      "solock": "Solo CK",
      "solopoolcom": "SoloPool.com",
      "spiderpool": "SpiderPool",
      "stminingcorp": "ST Mining Corp",
      "tangpool": "Tangpool",
      "tatmaspool": "TATMAS Pool",
      "tbdice": "TBDice",
      "telco214": "Telco 214",
      "terrapool": "Terra Pool",
      "tiger": "tiger",
      "tigerpoolnet": "tigerpool.net",
      "titan": "Titan",
      "transactioncoinmining": "transactioncoinmining",
      "trickysbtcpool": "Tricky's BTC Pool",
      "triplemining": "TripleMining",
      "trustpool": "TrustPool",
      "ultimuspool": "ULTIMUSPOOL",
      "unknown": "Unknown",
      "unomp": "UNOMP",
      "viabtc": "ViaBTC",
      "waterhole": "Waterhole",
      "wayicn": "WAYI.CN",
      "whitepool": "WhitePool",
      "wiz": "wiz",
      "wk057": "wk057",
      "yourbtcnet": "Yourbtc.net",
      "zulupool": "Zulupool"
    }

    TERM_NAMES = {
      "short": {
        "id": "sth",
        "short": "STH",
        "long": "Short Term Holders"
      },
      "long": {
        "id": "lth",
        "short": "LTH",
        "long": "Long Term Holders"
      }
    }

    HALVING_EPOCH_NAMES = {
      "_0": {
        "id": "halving_epoch_0",
        "short": "0",
        "long": "Halving epoch 0"
      },
      "_1": {
        "id": "halving_epoch_1",
        "short": "1",
        "long": "Halving epoch 1"
      },
      "_2": {
        "id": "halving_epoch_2",
        "short": "2",
        "long": "Halving epoch 2"
      },
      "_3": {
        "id": "halving_epoch_3",
        "short": "3",
        "long": "Halving epoch 3"
      },
      "_4": {
        "id": "halving_epoch_4",
        "short": "4",
        "long": "Halving epoch 4"
      },
      "_5": {
        "id": "halving_epoch_5",
        "short": "5",
        "long": "Halving epoch 5"
      }
    }

    VINTAGE_NAMES = {
      "_2009": {
        "id": "vintage_2009",
        "short": "2009",
        "long": "Vintage 2009"
      },
      "_2010": {
        "id": "vintage_2010",
        "short": "2010",
        "long": "Vintage 2010"
      },
      "_2011": {
        "id": "vintage_2011",
        "short": "2011",
        "long": "Vintage 2011"
      },
      "_2012": {
        "id": "vintage_2012",
        "short": "2012",
        "long": "Vintage 2012"
      },
      "_2013": {
        "id": "vintage_2013",
        "short": "2013",
        "long": "Vintage 2013"
      },
      "_2014": {
        "id": "vintage_2014",
        "short": "2014",
        "long": "Vintage 2014"
      },
      "_2015": {
        "id": "vintage_2015",
        "short": "2015",
        "long": "Vintage 2015"
      },
      "_2016": {
        "id": "vintage_2016",
        "short": "2016",
        "long": "Vintage 2016"
      },
      "_2017": {
        "id": "vintage_2017",
        "short": "2017",
        "long": "Vintage 2017"
      },
      "_2018": {
        "id": "vintage_2018",
        "short": "2018",
        "long": "Vintage 2018"
      },
      "_2019": {
        "id": "vintage_2019",
        "short": "2019",
        "long": "Vintage 2019"
      },
      "_2020": {
        "id": "vintage_2020",
        "short": "2020",
        "long": "Vintage 2020"
      },
      "_2021": {
        "id": "vintage_2021",
        "short": "2021",
        "long": "Vintage 2021"
      },
      "_2022": {
        "id": "vintage_2022",
        "short": "2022",
        "long": "Vintage 2022"
      },
      "_2023": {
        "id": "vintage_2023",
        "short": "2023",
        "long": "Vintage 2023"
      },
      "_2024": {
        "id": "vintage_2024",
        "short": "2024",
        "long": "Vintage 2024"
      },
      "_2025": {
        "id": "vintage_2025",
        "short": "2025",
        "long": "Vintage 2025"
      },
      "_2026": {
        "id": "vintage_2026",
        "short": "2026",
        "long": "Vintage 2026"
      },
      "_2027": {
        "id": "vintage_2027",
        "short": "2027",
        "long": "Vintage 2027"
      },
      "_2028": {
        "id": "vintage_2028",
        "short": "2028",
        "long": "Vintage 2028"
      }
    }

    ENTRY_NAMES = {
      "discount": {
        "id": "discount",
        "short": "Discount",
        "long": "Bought at a Discount"
      },
      "premium": {
        "id": "premium",
        "short": "Premium",
        "long": "Bought at a Premium"
      }
    }

    SPENDABLE_TYPE_NAMES = {
      "p2pk": {
        "id": "p2pk",
        "short": "P2PK",
        "long": "Pay to Public Key"
      },
      "p2pkh": {
        "id": "p2pkh",
        "short": "P2PKH",
        "long": "Pay to Public Key Hash"
      },
      "p2ms": {
        "id": "p2ms",
        "short": "P2MS",
        "long": "Pay to Multisig"
      },
      "p2sh": {
        "id": "p2sh",
        "short": "P2SH",
        "long": "Pay to Script Hash"
      },
      "p2wpkh": {
        "id": "p2wpkh",
        "short": "P2WPKH",
        "long": "Pay to Witness Public Key Hash"
      },
      "p2wsh": {
        "id": "p2wsh",
        "short": "P2WSH",
        "long": "Pay to Witness Script Hash"
      },
      "p2tr": {
        "id": "p2tr",
        "short": "P2TR",
        "long": "Pay to Taproot"
      },
      "p2a": {
        "id": "p2a",
        "short": "P2A",
        "long": "Pay to Anchor"
      },
      "empty_script": {
        "id": "empty_script",
        "short": "Empty",
        "long": "Empty Script"
      },
      "unknown_script": {
        "id": "unknown_script",
        "short": "Unknown",
        "long": "Unknown Script"
      }
    }

    AGE_RANGE_NAMES = {
      "under_1h": {
        "id": "under_1h",
        "short": "<1h",
        "long": "Under 1 Hour Old"
      },
      "_1h_to_1d": {
        "id": "1h_to_1d",
        "short": "1h-1d",
        "long": "1 Hour to 1 Day Old"
      },
      "_1d_to_1w": {
        "id": "1d_to_1w",
        "short": "1d-1w",
        "long": "1 Day to 1 Week Old"
      },
      "_1w_to_1m": {
        "id": "1w_to_1m",
        "short": "1w-1m",
        "long": "1 Week to 1 Month Old"
      },
      "_1m_to_2m": {
        "id": "1m_to_2m",
        "short": "1m-2m",
        "long": "1 to 2 Months Old"
      },
      "_2m_to_3m": {
        "id": "2m_to_3m",
        "short": "2m-3m",
        "long": "2 to 3 Months Old"
      },
      "_3m_to_4m": {
        "id": "3m_to_4m",
        "short": "3m-4m",
        "long": "3 to 4 Months Old"
      },
      "_4m_to_5m": {
        "id": "4m_to_5m",
        "short": "4m-5m",
        "long": "4 to 5 Months Old"
      },
      "_5m_to_6m": {
        "id": "5m_to_6m",
        "short": "5m-6m",
        "long": "5 to 6 Months Old"
      },
      "_6m_to_9m": {
        "id": "6m_to_9m",
        "short": "6m-9m",
        "long": "6 to 9 Months Old"
      },
      "_9m_to_1y": {
        "id": "9m_to_1y",
        "short": "9m-1y",
        "long": "9 Months to 1 Year Old"
      },
      "_1y_to_18m": {
        "id": "1y_to_18m",
        "short": "1y-18m",
        "long": "1 Year to 18 Months Old"
      },
      "_18m_to_2y": {
        "id": "18m_to_2y",
        "short": "18m-2y",
        "long": "18 Months to 2 Years Old"
      },
      "_2y_to_3y": {
        "id": "2y_to_3y",
        "short": "2y-3y",
        "long": "2 to 3 Years Old"
      },
      "_3y_to_4y": {
        "id": "3y_to_4y",
        "short": "3y-4y",
        "long": "3 to 4 Years Old"
      },
      "_4y_to_5y": {
        "id": "4y_to_5y",
        "short": "4y-5y",
        "long": "4 to 5 Years Old"
      },
      "_5y_to_6y": {
        "id": "5y_to_6y",
        "short": "5y-6y",
        "long": "5 to 6 Years Old"
      },
      "_6y_to_7y": {
        "id": "6y_to_7y",
        "short": "6y-7y",
        "long": "6 to 7 Years Old"
      },
      "_7y_to_8y": {
        "id": "7y_to_8y",
        "short": "7y-8y",
        "long": "7 to 8 Years Old"
      },
      "_8y_to_10y": {
        "id": "8y_to_10y",
        "short": "8y-10y",
        "long": "8 to 10 Years Old"
      },
      "_10y_to_12y": {
        "id": "10y_to_12y",
        "short": "10y-12y",
        "long": "10 to 12 Years Old"
      },
      "_12y_to_15y": {
        "id": "12y_to_15y",
        "short": "12y-15y",
        "long": "12 to 15 Years Old"
      },
      "over_15y": {
        "id": "over_15y",
        "short": "15y+",
        "long": "15+ Years Old"
      }
    }

    AMOUNT_RANGE_NAMES = {
      "_0_sats": {
        "id": "0_sats",
        "short": "0 sats",
        "long": "0 Sats"
      },
      "_1_to_10_sats": {
        "id": "1_to_10_sats",
        "short": "1-10 sats",
        "long": "1-10 Sats"
      },
      "_10_to_100_sats": {
        "id": "10_to_100_sats",
        "short": "10-100 sats",
        "long": "10-100 Sats"
      },
      "_100_to_1k_sats": {
        "id": "100_to_1k_sats",
        "short": "100-1k sats",
        "long": "100-1K Sats"
      },
      "_1k_to_10k_sats": {
        "id": "1k_to_10k_sats",
        "short": "1k-10k sats",
        "long": "1K-10K Sats"
      },
      "_10k_to_100k_sats": {
        "id": "10k_to_100k_sats",
        "short": "10k-100k sats",
        "long": "10K-100K Sats"
      },
      "_100k_to_1m_sats": {
        "id": "100k_to_1m_sats",
        "short": "100k-1M sats",
        "long": "100K-1M Sats"
      },
      "_1m_to_10m_sats": {
        "id": "1m_to_10m_sats",
        "short": "1M-10M sats",
        "long": "1M-10M Sats"
      },
      "_10m_to_100m_sats": {
        "id": "10m_to_100m_sats",
        "short": "0.1-1 BTC",
        "long": "0.1-1 BTC"
      },
      "_1_to_10_btc": {
        "id": "1_to_10_btc",
        "short": "1-10 BTC",
        "long": "1-10 BTC"
      },
      "_10_to_100_btc": {
        "id": "10_to_100_btc",
        "short": "10-100 BTC",
        "long": "10-100 BTC"
      },
      "_100_to_1k_btc": {
        "id": "100_to_1k_btc",
        "short": "100-1k BTC",
        "long": "100-1K BTC"
      },
      "_1k_to_10k_btc": {
        "id": "1k_to_10k_btc",
        "short": "1k-10k BTC",
        "long": "1K-10K BTC"
      },
      "_10k_to_100k_btc": {
        "id": "10k_to_100k_btc",
        "short": "10k-100k BTC",
        "long": "10K-100K BTC"
      },
      "over_100k_btc": {
        "id": "over_100k_btc",
        "short": "100k+ BTC",
        "long": "100K+ BTC"
      }
    }

    PROFITABILITY_RANGE_NAMES = {
      "profit_over_1000_percent": {
        "id": "profit_over_1000_percent",
        "short": "over +1000%",
        "long": "Over 1000% in Profit"
      },
      "profit_500_to_1000_percent": {
        "id": "profit_500_to_1000_percent",
        "short": "+500 to 1000%",
        "long": "500-1000% in Profit"
      },
      "profit_300_to_500_percent": {
        "id": "profit_300_to_500_percent",
        "short": "+300 to 500%",
        "long": "300-500% in Profit"
      },
      "profit_200_to_300_percent": {
        "id": "profit_200_to_300_percent",
        "short": "+200 to 300%",
        "long": "200-300% in Profit"
      },
      "profit_100_to_200_percent": {
        "id": "profit_100_to_200_percent",
        "short": "+100 to 200%",
        "long": "100-200% in Profit"
      },
      "profit_90_to_100_percent": {
        "id": "profit_90_to_100_percent",
        "short": "+90 to 100%",
        "long": "90-100% in Profit"
      },
      "profit_80_to_90_percent": {
        "id": "profit_80_to_90_percent",
        "short": "+80 to 90%",
        "long": "80-90% in Profit"
      },
      "profit_70_to_80_percent": {
        "id": "profit_70_to_80_percent",
        "short": "+70 to 80%",
        "long": "70-80% in Profit"
      },
      "profit_60_to_70_percent": {
        "id": "profit_60_to_70_percent",
        "short": "+60 to 70%",
        "long": "60-70% in Profit"
      },
      "profit_50_to_60_percent": {
        "id": "profit_50_to_60_percent",
        "short": "+50 to 60%",
        "long": "50-60% in Profit"
      },
      "profit_40_to_50_percent": {
        "id": "profit_40_to_50_percent",
        "short": "+40 to 50%",
        "long": "40-50% in Profit"
      },
      "profit_30_to_40_percent": {
        "id": "profit_30_to_40_percent",
        "short": "+30 to 40%",
        "long": "30-40% in Profit"
      },
      "profit_20_to_30_percent": {
        "id": "profit_20_to_30_percent",
        "short": "+20 to 30%",
        "long": "20-30% in Profit"
      },
      "profit_10_to_20_percent": {
        "id": "profit_10_to_20_percent",
        "short": "+10 to 20%",
        "long": "10-20% in Profit"
      },
      "profit_0_to_10_percent": {
        "id": "profit_0_to_10_percent",
        "short": "+0 to 10%",
        "long": "0-10% in Profit"
      },
      "loss_0_to_10_percent": {
        "id": "loss_0_to_10_percent",
        "short": "-0 to -10%",
        "long": "0-10% in Loss"
      },
      "loss_10_to_20_percent": {
        "id": "loss_10_to_20_percent",
        "short": "-10 to -20%",
        "long": "10-20% in Loss"
      },
      "loss_20_to_30_percent": {
        "id": "loss_20_to_30_percent",
        "short": "-20 to -30%",
        "long": "20-30% in Loss"
      },
      "loss_30_to_40_percent": {
        "id": "loss_30_to_40_percent",
        "short": "-30 to -40%",
        "long": "30-40% in Loss"
      },
      "loss_40_to_50_percent": {
        "id": "loss_40_to_50_percent",
        "short": "-40 to -50%",
        "long": "40-50% in Loss"
      },
      "loss_50_to_60_percent": {
        "id": "loss_50_to_60_percent",
        "short": "-50 to -60%",
        "long": "50-60% in Loss"
      },
      "loss_60_to_70_percent": {
        "id": "loss_60_to_70_percent",
        "short": "-60 to -70%",
        "long": "60-70% in Loss"
      },
      "loss_70_to_80_percent": {
        "id": "loss_70_to_80_percent",
        "short": "-70 to -80%",
        "long": "70-80% in Loss"
      },
      "loss_80_to_90_percent": {
        "id": "loss_80_to_90_percent",
        "short": "-80 to -90%",
        "long": "80-90% in Loss"
      },
      "loss_90_to_100_percent": {
        "id": "loss_90_to_100_percent",
        "short": "-90 to -100%",
        "long": "90-100% in Loss"
      }
    }

    OP_RETURN_KIND_NAMES = {
      "runes": "Runes",
      "witness_commitment": "Witness commitment",
      "veriblock": "VeriBlock",
      "omni": "Omni",
      "stacks": "Stacks",
      "blockstack": "Blockstack",
      "colu": "Colu",
      "open_assets": "Open Assets",
      "komodo": "Komodo",
      "coinspark": "CoinSpark",
      "poet": "Po.et",
      "docproof": "DocProof",
      "factom": "Factom",
      "eternity_wall": "Eternity Wall",
      "bitproof": "Bitproof",
      "ascribe": "Ascribe",
      "stampery": "Stampery",
      "bip47": "BIP-47",
      "bare_hash": "Bare hash",
      "text": "Text",
      "empty": "Empty",
      "unknown": "Unknown"
    }

    def __init__(self, base_url: str = 'http://localhost:3110', timeout: float = 30.0):
        super().__init__(base_url, timeout)

    @cached_property
    def series(self) -> SeriesTree:
        return SeriesTree(self, '')

    def series_endpoint(self, series: str, index: Index) -> Union[SeriesEndpoint[Any], DateSeriesEndpoint[Any]]:
        """A series by a name known only at runtime; `series` has the typed paths."""
        return _endpoint(self, series, index)

    def index_to_date(self, index: Index, i: int) -> Union[date, datetime]:
        """The start of bucket `i`: a UTC datetime for sub-daily indexes, a date otherwise."""
        return _index_to_date(index, i)

    def date_to_index(self, index: Index, d: Union[date, datetime]) -> int:
        """The floor index (latest index whose date is <= the given date)."""
        return _date_to_index(index, d)

    @staticmethod
    def address_payload_hash_prefix(payload: Union[bytes, bytearray, memoryview], nibbles: int) -> str:
        """Compute the RapidHash v3 hash-prefix for raw address payload bytes."""
        return address_payload_hash_prefix(payload, nibbles)

    def get_address_payload_hash_prefix_matches(
        self,
        address_type: AddressOutputType,
        payload: Union[bytes, bytearray, memoryview],
        nibbles: int,
    ) -> AddressHashPrefixMatches:
        """Fetch address hash-prefix matches from raw payload bytes matching address_type length."""
        _validate_address_payload_for_type(address_type, payload)
        return self.get_address_hash_prefix_matches(address_type, address_payload_hash_prefix(payload, nibbles))

    def get_health(self) -> Health:
        """Health check.

        Whether the server is up, with its version, its uptime, how many requests it answered since it started, and how far its data is behind the chain. That last part is the answer of `GET /api/server/sync`. No request asks the Bitcoin node. `status` says the server answers, whatever `blocks_behind` is, whether its node answers (`node_silent_since`) and whether that node has lost its connections (`node_alone_since`). While a block is being processed it reads the last published state; an empty index answers 503 `state_updating` at once. Answers are not cached.

        Endpoint: `GET /health`"""
        return self.get_json('/health')

    def get_version(self) -> ServerVersion:
        """API version.

        The version of Bitview the server runs: a release's number, or the short id of the commit it was built from.

        Endpoint: `GET /version`"""
        return self.get_json('/version')

    def get_sync_status(self) -> SyncStatus:
        """Sync status.

        How far the server's data is behind the Bitcoin chain: the last block it has indexed and the last one its node has seen. The server follows its node's tip by itself, and no request asks the node. The two heights differ while a new block is being indexed; the answer is one snapshot. `node_silent_since` says since when the node answers nothing, null while it answers. `node_alone_since` says since when it has been connected to no other node, so blocks may be missing from both heights.

        Endpoint: `GET /api/server/sync`"""
        return self.get_json('/api/server/sync')

    def get_logs(self, *, after: Optional[str] = None) -> Logs:
        """Logs.

        The server's last log lines, at most 1,000, oldest first: requests (status, method, path and duration; never who made them) and everything else it logs. To read on, send the answer's `next` back as `after`: the lines since, each once. A jump in `seq` shows lines that left memory before the next request; another `started_unix_ms` shows the server restarted, or another server answered, and that answer has every kept line. If an answer has a `bitview-origin` header, several servers share this address: send the next requests to the URL it names to stay on one. Answers are cached for a second.

        Endpoint: `GET /api/server/logs`"""
        params: List[Tuple[str, Any]] = []
        if after is not None: params.append(('after', after))
        query = urlencode(params)
        path = f'/api/server/logs{"?" + query if query else ""}'
        return self.get_json(path)

    def get_disk_usage(self) -> DiskUsage:
        """Disk usage.

        How much disk space Bitview's data and the Bitcoin node's block files take, in bytes. Bitview's total is its indexer stores' table files as the stores track them, plus the allocated bytes (file lengths on non-Unix platforms) of every other file in its data directory, the server's own logs left out, measured when the server starts and after each indexed block. The node's total is its own estimate (`getblockchaininfo`'s `size_on_disk`: block and undo files, without its block index), as of the node's last new tip. No request reads the filesystem or asks the node. The ETag is made from both totals.

        Endpoint: `GET /api/server/disk`"""
        return self.get_json('/api/server/disk')

    def get_series_tree(self) -> TreeNode:
        """Series catalog.

        The available series as a tree of categories and subcategories. A series renamed since a release sits at its released place too, under its released id, which answers as an alias: its description opens with `Earlier id of` and the current id.

        Endpoint: `GET /api/series`"""
        return self.get_json('/api/series')

    def get_catalog(self) -> Catalog:
        """Catalog front.

        The sheets the Catalog page sorts every series into, in its order, each with how many series it holds and the one that stands for it.

        Endpoint: `GET /api/catalog`"""
        return self.get_json('/api/catalog')

    def get_catalog_sheet(self, sheet: str) -> CatalogSheet:
        """Catalog sheet.

        Every series of one sheet, under the names their own descriptions open with. Series that measure the same thing are one figure, whose id is its first series': `series` gives each its id and the words that tell it apart, as places in the sheet's `choices` laid end to end, the plainest first. The figures people ask for most stand first in their group, as of the release.

        Endpoint: `GET /api/catalog/{sheet}`"""
        return self.get_json(f'/api/catalog/{_segment(sheet)}')

    def get_series_count(self) -> DetailedSeriesCount:
        """Series count.

        How many series Bitview has: `distinct` counts each current series id once, whatever its indexes, and leaves out the earlier ids that renamed series still answer to. It is the number of names in `/api/series/list`, and of those in `/api/series` whose description doesn't open with `Earlier id of`.

        Endpoint: `GET /api/series/count`"""
        return self.get_json('/api/series/count')

    def list_indexes(self) -> List[Index]:
        """List available indexes.

        Every index a series can be read at, such as one row a day (`day1`) or one a block (`height`), by the name the series calls take.

        Endpoint: `GET /api/series/indexes`"""
        return self.get_json('/api/series/indexes')

    def list_series(self, *, page: Optional[int] = None, per_page: Optional[int] = None, q: Optional[str] = None) -> PaginatedSeries:
        """Series list.

        The names of the available series, a page at a time: all of them, or with `q` only those that contain that text as written. `q` takes at most 1024 UTF-8 bytes; to find series by words, use `GET /api/series/search`.

        Endpoint: `GET /api/series/list`"""
        params: List[Tuple[str, Any]] = []
        if page is not None: params.append(('page', page))
        if per_page is not None: params.append(('per_page', per_page))
        if q is not None: params.append(('q', q))
        query = urlencode(params)
        path = f'/api/series/list{"?" + query if query else ""}'
        return self.get_json(path)

    def search_series(self, *, q: str, limit: Optional[int] = None) -> List[SeriesName]:
        """Search series.

        The ids of the series that fit a question or a few plain words, best match first: those whose name, id or one sentence about them says every word ("bitcoin" goes without saying); when none fits them all, the closest. `GET /api/series/search/latest` says which they are, with what each is, its latest value and how much of the question it meets. A series is an on-chain metric: MVRV, realized price, SOPR, NUPL, supply held by long-term or short-term holders, coin age, addresses by balance, hashrate, fees, volume, and thousands more. Start here for any metric question, then read an id with `GET /api/series/{series}/{index}/latest` or `GET /api/series/{series}/{index}`. The first results are each of another figure, its series that fits the words best; the other series of those figures follow. A word counts for more in a name than in a description, and a rare word for more than a common one; a typing error and a word cut short are read as the nearest word there is. The decoded q parameter is limited to 1024 UTF-8 bytes.

        Endpoint: `GET /api/series/search`"""
        params: List[Tuple[str, Any]] = []
        params.append(('q', q))
        if limit is not None: params.append(('limit', limit))
        query = urlencode(params)
        path = f'/api/series/search{"?" + query if query else ""}'
        return self.get_json(path)

    def search_series_latest(self, *, q: str, limit: Optional[int] = None) -> SearchLatest:
        """Search series, with their latest values.

        What is MVRV now, in one call: the series closest to a question or to a few plain words, best first, each with what it is, its latest value and its unit. `match` says whether a series is what was asked: `full` when its name, its id or one sentence about it says every word, `closest` when none does, or the question has a date or a "not", with `met` for how much of it the series says; `series` is empty when nothing is close. `searched_for` gives the words as they were read when one was a typing error or cut short. Every value is as of one block, whose `height` and `time` come once. A series that has no value per block is read at its current day, and `unfinished` says that this day isn't over. `value` is `null` where the series has none at that block, never 0. The decoded q parameter is limited to 1024 UTF-8 bytes.

        Endpoint: `GET /api/series/search/latest`"""
        params: List[Tuple[str, Any]] = []
        params.append(('q', q))
        if limit is not None: params.append(('limit', limit))
        query = urlencode(params)
        path = f'/api/series/search/latest{"?" + query if query else ""}'
        return self.get_json(path)

    def get_series_info(self, series: SeriesName) -> SeriesInfo:
        """Get series info.

        What a series measures and how it can be read: its description, unit and value type, how its values combine over time (the accumulation), the indexes it is served at, and those where values can be null. The description and the unit are left out when a series has none. The decoded series name is limited to 1024 UTF-8 bytes.

        Endpoint: `GET /api/series/{series}`"""
        return self.get_json(f'/api/series/{_segment(series)}')

    def get_series(self, series: SeriesName, index: Index, *, start: Optional[RangeIndex] = None, end: Optional[RangeIndex] = None, limit: Optional[Limit] = None, format: Optional[Format] = None) -> Union[AnySeriesData, str]:
        """Get series data.

        The values of an on-chain metric (a series), all of them or a range, as JSON or CSV. The range is given as row numbers, dates (`2026-12-20`) or UTC times (`2026-12-20T00:00:00Z`), never as Unix seconds; `GET /api/series/search` finds the series' id. The values come with no dates beside them: `GET /api/series/{series}/{index}/table` answers the same rows, each with its date, and what the values measure. By a period of time (`day1`, `week1`, `month1`), the last value is the current period's: it stands at the latest block and changes until the period is over. `end=-1` leaves it out.

        Endpoint: `GET /api/series/{series}/{index}`"""
        params: List[Tuple[str, Any]] = []
        if start is not None: params.append(('start', start))
        if end is not None: params.append(('end', end))
        if limit is not None: params.append(('limit', limit))
        if format is not None: params.append(('format', format))
        query = urlencode(params)
        path = f'/api/series/{_segment(series)}/{_segment(index)}{"?" + query if query else ""}'
        if format == 'csv':
            return self.get_text(path)
        return _series_data(self.get_json(path))

    def get_series_table(self, series: SeriesList, index: Index, *, start: Optional[RangeIndex] = None, end: Optional[RangeIndex] = None, limit: Optional[Limit] = None, format: Optional[Format] = None) -> Union[SeriesTable, str]:
        """Get series as a table.

        One or more series (comma-separated) as rows that can be read alone, each with its date: `/api/series/price,mvrv/day1/table?start=-7` is the last seven days of both. Beside the rows, JSON says what each column holds, which row isn't over yet (a week's total on its third day is not a fall), and, for values made with Bitview's own price, how far off that can be. CSV is the columns and rows alone. The range is given as row numbers, dates (`2026-12-20`) or UTC times (`2026-12-20T00:00:00Z`), `end` not included; `GET /api/series/search` finds a series' id. `date` and `timestamp` needn't be asked for: every row says its own.

        Endpoint: `GET /api/series/{series}/{index}/table`"""
        params: List[Tuple[str, Any]] = []
        if start is not None: params.append(('start', start))
        if end is not None: params.append(('end', end))
        if limit is not None: params.append(('limit', limit))
        if format is not None: params.append(('format', format))
        query = urlencode(params)
        path = f'/api/series/{_segment(series)}/{_segment(index)}/table{"?" + query if query else ""}'
        if format == 'csv':
            return self.get_text(path)
        return self.get_json(path)

    def get_series_data(self, series: SeriesName, index: Index, *, start: Optional[RangeIndex] = None, end: Optional[RangeIndex] = None, limit: Optional[Limit] = None, format: Optional[Format] = None) -> Union[List[Any], str]:
        """Get raw series data.

        The values of a series with no object around them, as a plain JSON array or as CSV. `GET /api/series/{series}/{index}` answers the same values inside an object that names their index, type and range, and takes the same parameters. By a period of time (`day1`, `week1`, `month1`), the last value is the current period's and changes until the period is over; `end=-1` leaves it out.

        Endpoint: `GET /api/series/{series}/{index}/data`"""
        params: List[Tuple[str, Any]] = []
        if start is not None: params.append(('start', start))
        if end is not None: params.append(('end', end))
        if limit is not None: params.append(('limit', limit))
        if format is not None: params.append(('format', format))
        query = urlencode(params)
        path = f'/api/series/{_segment(series)}/{_segment(index)}/data{"?" + query if query else ""}'
        if format == 'csv':
            return self.get_text(path)
        return self.get_json(path)

    def get_series_latest(self, series: SeriesName, index: Index) -> Any:
        """Get latest series value.

        The latest value of an on-chain metric (a series), alone rather than inside an object: a bare number has no unit, time or block beside it. By a period of time (`day1`, `week1`, `month1`), it is the current period's and changes until the period is over. The `unit` of `GET /api/series/{series}` says what it counts. `GET /api/series/search` finds the series' id.

        Endpoint: `GET /api/series/{series}/{index}/latest`"""
        return self.get_json(f'/api/series/{_segment(series)}/{_segment(index)}/latest')

    def get_series_len(self, series: SeriesName, index: Index) -> int:
        """Get series data length.

        How many rows a series has at an index, the null ones included.

        Endpoint: `GET /api/series/{series}/{index}/len`"""
        return self.get_json(f'/api/series/{_segment(series)}/{_segment(index)}/len')

    def get_series_version(self, series: SeriesName, index: Index) -> Version:
        """Get series version.

        A number that changes when the way a series is computed or stored changes, not when it gets new values. New blocks and reorganizations don't by themselves change it.

        Endpoint: `GET /api/series/{series}/{index}/version`"""
        return self.get_json(f'/api/series/{_segment(series)}/{_segment(index)}/version')

    def get_series_bulk(self, *, series: SeriesList, index: Index, start: Optional[RangeIndex] = None, end: Optional[RangeIndex] = None, limit: Optional[Limit] = None, format: Optional[Format] = None) -> Union[List[AnySeriesData], str]:
        """Bulk series data.

        The values of several series at once, read at one index and over one range. JSON answers an array with one `SeriesData` object per series, in the order asked, CSV one table. In JSON, a name no series has gets `{"series", "error"}` in its place, and the others keep their values; CSV with such a name, or a request with no other, is refused with a 404. For a single series, use `GET /api/series/{series}/{index}`. For rows with their dates, use `GET /api/series/{series}/{index}/table`, which takes several series too. By a period of time (`day1`, `week1`, `month1`), each series' last value is the current period's and changes until the period is over; `end=-1` leaves it out.

        Endpoint: `GET /api/series/bulk`"""
        params: List[Tuple[str, Any]] = []
        params.append(('series', series))
        params.append(('index', index))
        if start is not None: params.append(('start', start))
        if end is not None: params.append(('end', end))
        if limit is not None: params.append(('limit', limit))
        if format is not None: params.append(('format', format))
        query = urlencode(params)
        path = f'/api/series/bulk{"?" + query if query else ""}'
        if format == 'csv':
            return self.get_text(path)
        return [_series_item(raw) for raw in self.get_json(path)]

    def compute_series(self, *, formula: str, index: Optional[Index] = None, start: Optional[RangeIndex] = None, end: Optional[RangeIndex] = None, limit: Optional[Limit] = None) -> Any:
        """Compute a formula over series.

        The result of a formula over series, such as `market_cap / realized_cap`, computed by the server: one value, or one per row. It reads the series, by their ids from `GET /api/series/search`, at one index and over one range (rows selected as `GET /api/series/{series}/{index}` selects them). Row by row: numbers, `+ - * / ^`, comparisons `< > <= >= == !=` (true or false; arithmetic reads true as 1) joined by `and` and `or`, `abs`, `log`, `log10`, `sqrt`, `exp`, `min(a, b)`, `max(a, b)`, `mod(a, b)` (what is left of `a` divided by `b`), `sma(x, n)`, `lag(x, n)`, `change(x, n)` (`n` rows back; earlier rows are read for them), `cumsum(x)` (from the range's start), `cummax(x)` and `cummin(x)` (the highest or lowest since the series began). Or one value over the range: `sum`, `mean`, `median`, `min`, `max`, `first`, `last`, `count` (rows present and not false, so `count(x > 3)` counts the rows where it holds), `argmax` or `argmin` (the highest or lowest value, its row, and on a calendar index its date, or its time where a row is shorter than a day). Only the rows where a condition holds: `mean(x / (y > 3))`, as a division by false is null. The last row where a condition held: `argmax(cumsum(x > 3))`; its value is how many rows did, 0 for none. Nulls stay null and are left out of reductions. Answers `{"value": …}`, or row by row `{"index", "start", "end", "data"}`; with a `note` when the range starts after the latest block, so holds no row. Examples: `count(price_close < realized_price)` on `day1` over 2024; `argmax(fees)` over a year of `height`; `market_cap / realized_cap` at a date; `mean(tx_count / (mod(timestamp - 172800, 604800) < 172800))` on `day1`, Saturdays and Sundays alone; `(5896.5 - 7037.9) / 7037.9 * 100` (numbers alone need no index). The highest or lowest rows of one series, over every block too: `GET /api/series/{series}/{index}/ranking`. Bounds: 1000 bytes, 64 terms, 10 levels of nesting, 8 series, and 3000000 units of work: rows read (earlier rows windows need included) × the formula's cost per row, where each number, series and operation costs 1 except ^ 16, mod 5, exp 8, log 6, log10 6, sma 4, median 4, and each distinct series read adds 6 (40 for a series read through its decimals: 32-bit floats, and exact BTC sums).

        Endpoint: `GET /api/series/compute`"""
        params: List[Tuple[str, Any]] = []
        params.append(('formula', formula))
        if index is not None: params.append(('index', index))
        if start is not None: params.append(('start', start))
        if end is not None: params.append(('end', end))
        if limit is not None: params.append(('limit', limit))
        query = urlencode(params)
        path = f'/api/series/compute{"?" + query if query else ""}'
        return self.get_json(path)

    def list_urpd_cohorts(self) -> List[UrpdCohort]:
        """Available URPD cohorts.

        The groups of coins (cohorts) whose price distribution can be read: the URPD, how much bitcoin last moved at each price. The age aggregates come first (`all`, `sth`, `lth`, `age_under_4m`, ...), then the age bands from the youngest (`age_under_1h`, `age_1h_to_1d`, ...). The list is empty until a UTXO set is published, and on a chain without prices, as off mainnet, where every cohort answers no data.

        Endpoint: `GET /api/urpd`"""
        return self.get_json('/api/urpd')

    def get_urpd_latest(self, cohort: UrpdCohort, *, agg: Optional[UrpdAggregation] = None, weight: Optional[UrpdWeight] = None) -> Urpd:
        """Latest URPD.

        How much bitcoin last moved at each price, for one group of coins (a cohort), as of the latest block: the URPD, or UTXO realized price distribution. `date` is the date served. Fields, units, price-grid rounding and weighting as in `GET /api/urpd/{cohort}/{point}`.

        Endpoint: `GET /api/urpd/{cohort}`"""
        params: List[Tuple[str, Any]] = []
        if agg is not None: params.append(('agg', agg))
        if weight is not None: params.append(('weight', weight))
        query = urlencode(params)
        path = f'/api/urpd/{_segment(cohort)}{"?" + query if query else ""}'
        return self.get_json(path)

    def get_urpd(self, cohort: UrpdCohort, point: HeightOrDate, *, agg: Optional[UrpdAggregation] = None, weight: Optional[UrpdWeight] = None) -> Urpd:
        """URPD at block height or date.

        How much bitcoin last moved at each price, for one group of coins (a cohort), at a block height or at the last block of a UTC day: the URPD, or UTXO realized price distribution. Returns `{ height, hash, date, cohort, weight, aggregation, close, supply, in_profit, in_loss, buckets }`. `buckets` is columns, `{ price, supply, realized_cap, unrealized_pnl }`, one entry per bucket in ascending price: the same block header and columnar layout as `GET /api/utxo-set/{point}`. `in_profit` and `in_loss`, each `{ supply, realized_cap, unrealized_pnl }`, are the coins created at or below `close` and those created above it: `agg` doesn't change these two, `weight` does. `close`, `price`, `realized_cap`, and `unrealized_pnl` are USD; `supply` is BTC. `unrealized_pnl` can be negative. Bucket `realized_cap` and `unrealized_pnl` value each coin at its creation price on the price grid (four significant digits of the price in cents, within 0.05% of the exact price), rounded to the cent per bucket, so the buckets need not sum to the realized cap series. With a `wakefulness` or `mobility` `weight`, `supply` is the weighted supply (whole satoshis) and the bucket values follow it.

        Endpoint: `GET /api/urpd/{cohort}/{point}`"""
        params: List[Tuple[str, Any]] = []
        if agg is not None: params.append(('agg', agg))
        if weight is not None: params.append(('weight', weight))
        query = urlencode(params)
        path = f'/api/urpd/{_segment(cohort)}/{_segment(point)}{"?" + query if query else ""}'
        return self.get_json(path)

    def get_series_last_time(self, *, series: SeriesList, at: Optional[Date] = None, value: Optional[float] = None) -> List[LastTimeItem]:
        """Get the last time a series was like this.

        Whether a value is unusual: the last day a series was as high and the last day it was as low, or never, and what the 90 days before were like, with a sentence that says it. For one series or several (comma-separated): `series=price,tx_count`. For the latest day (today so far, where a value is read at a block); for another, `at=2026-12-18`; for a figure of your own, `value=100000`: when was the price last at $100,000? The answer is a list, an item per series in the order asked. A series that can't be answered (no value that day, not served by day, unknown) has an `error` in its item and the others their answers; when none can, the request fails with the first one's error. Days are compared: a series read at a day's last block is compared there; where its days' highs and lows are series too, as the price's are, a figure is looked for in those.

        Endpoint: `GET /api/series/last-time`"""
        params: List[Tuple[str, Any]] = []
        params.append(('series', series))
        if at is not None: params.append(('at', at))
        if value is not None: params.append(('value', value))
        query = urlencode(params)
        path = f'/api/series/last-time{"?" + query if query else ""}'
        return self.get_json(path)

    def get_series_ranking(self, series: SeriesName, index: Index, *, order: Optional[RankingOrder] = None, limit: Optional[int] = None, start: Optional[RangeIndex] = None, end: Optional[RangeIndex] = None, at: Optional[RangeIndex] = None) -> SeriesRanking:
        """Get a series' highest or lowest rows.

        The most ever, and the least: a series' highest rows, or with `order=lowest` its lowest, each with its rank and when it was. The largest fee ever paid is the first of `tx_fee_max` by `height`, with its transaction; the longest wait for a block, of `block_interval` by `height` with `start=2011-01-01`, as block times before 2011 are too rough to rank waits by; the day with the most transactions, of `tx_count` by `day1`. With `at`, also where one row stands among all: `start=2011-01-01&end=977699&at=977698` says that the wait for block 977,698 was the 68th longest from 2011 up to that block. Of equal values the earlier comes first, and they share a rank. By day or longer, a row is what `unit` says. A block with only its coinbase has 0 as its highest and its lowest fee, though nobody paid one. Three kinds of row are left out: rows without a value; without a `start`, the zeros at the beginning, before what is counted existed; and a last period that isn't over, when its value depends on all its blocks. A running total, a series whose `accumulation` is `cumulative`, has no ranking: most only grow, so their highest rows are their latest. Up to 1.5 million rows a call.

        Endpoint: `GET /api/series/{series}/{index}/ranking`"""
        params: List[Tuple[str, Any]] = []
        if order is not None: params.append(('order', order))
        if limit is not None: params.append(('limit', limit))
        if start is not None: params.append(('start', start))
        if end is not None: params.append(('end', end))
        if at is not None: params.append(('at', at))
        query = urlencode(params)
        path = f'/api/series/{_segment(series)}/{_segment(index)}/ranking{"?" + query if query else ""}'
        return self.get_json(path)

    def get_difficulty_adjustment(self) -> DifficultyAdjustment:
        """Difficulty adjustment.

        Progress toward the next mining difficulty adjustment, with its estimated size and date. Every field is computed from the chain alone, so the answer changes only with a new block: elapsed time is measured to the tip block, and `estimatedRetargetDate` is the tip block's time plus `remainingTime`, where mempool.space counts both from its clock. That date is early by the tip's age and, with a block or two left in the epoch, can be before now; add `remainingTime` to your own clock for a date counted from now.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-difficulty-adjustment)*

        Endpoint: `GET /api/v1/difficulty-adjustment`"""
        return self.get_json('/api/v1/difficulty-adjustment')

    def get_prices(self) -> PricePoint:
        """Current BTC price.

        The current price of one bitcoin in US dollars, derived from the chain itself. It rests on the payments of the last 12 blocks, the newest counting most (the mempool's waiting ones take the oldest block's place), so after a sudden jump it can trail the exchanges by a few percent for 20 minutes or more. `time` is when the mempool was last read (without one, the tip block's time), not the age of those payments. No other currency is served; `USD` is null on a chain without prices, as off mainnet.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-price)*

        Endpoint: `GET /api/v1/prices`"""
        return self.get_json('/api/v1/prices')

    def get_historical_price(self, *, timestamp: Optional[Timestamp] = None, currency: Optional[Currency] = None) -> HistoricalPrice:
        """Historical price.

        The price of one bitcoin in US dollars every four hours since 16 August 2010, newest first. Each is the last price of a completed four-hour interval, stamped with the interval's end; intervals without a price are left out, the current one too. With a UNIX timestamp, the answer is the one price at or before it, or an empty list before the first. USD only (`currency` accepts `USD`); `exchangeRates` is empty.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-historical-price)*

        Endpoint: `GET /api/v1/historical-price`"""
        params: List[Tuple[str, Any]] = []
        if timestamp is not None: params.append(('timestamp', timestamp))
        if currency is not None: params.append(('currency', currency))
        query = urlencode(params)
        path = f'/api/v1/historical-price{"?" + query if query else ""}'
        return self.get_json(path)

    def get_address_balances_latest(self) -> AddressBalances:
        """Latest addresses by balance.

        How many addresses hold 1 BTC or more, or 0.1, 10, 100 or any power of ten, how much bitcoin that is and what share of the supply, as of the latest block. The layout is that of `GET /api/address/balances/{point}`.

        Endpoint: `GET /api/address/balances`"""
        return self.get_json('/api/address/balances')

    def get_address_balances(self, point: HeightOrDate) -> AddressBalances:
        """Addresses by balance at block height or date.

        How many addresses held 1 BTC or more, or any other power of ten, how much bitcoin that was and what share of the supply, after a block (`840000`) or the last block of a UTC day (`YYYY-MM-DD`). Returns `{ height, hash, date, count, supply, bands }`: `count` funded addresses hold `supply`, and `bands` has a row per band of balances, `{ min, max, within, at_least }`, from the lowest. `within` is the addresses holding `min` up to, not including, `max`; `at_least` those holding `min` or more, so the row whose `min` is 1 answers for 1 BTC or more. Each is `{ count, count_share, supply, supply_share }`, the shares in percent of all funded addresses and of what they hold. That is a little less than the circulating supply (99.99% of it at block 981,000): coins in outputs without an address, and pay-to-anchor ones, are left out. Pay-to-key outputs are counted, each public key as an address. The first row, `min` 0, is the addresses holding only zero-value outputs. Amounts are BTC. An address isn't a person: an exchange keeps many people's coins at one address, and one person can use many. Each band's history is in the series `balance_1_to_10_btc_address_count`, `balance_1_to_10_btc_supply` and so on.

        Endpoint: `GET /api/address/balances/{point}`"""
        return self.get_json(f'/api/address/balances/{_segment(point)}')

    def get_address_breakdown(self) -> AddressBreakdown:
        """Funded addresses by type, exposure, last signed year and balance.

        How many addresses hold bitcoin and how much they hold, split by address type, by whether their public key is exposed, by the year they last signed and by balance. It covers every address of the types below holding unspent outputs after the latest published block (pay-to-anchor ones are left out); each cell has its address count, the BTC and the unspent outputs these addresses hold. Summed, the cells give the funded address count, the bitcoin and the outputs addresses hold, overall or along any of these. Returns `{ height, hash, date, count, supply, outputs, edges, groups }`. `edges` are the balance bins' edges: bin `i` holds balances from `edges[i]` up to, not including, `edges[i + 1]`; bin 0 is a zero balance (only zero-value outputs held), the others cover 1 satoshi to the 21M BTC cap, 16 a decade: edges at 10^(k/16) satoshis rounded, each listed once, so every power of ten is one and the lowest bins are a satoshi or two wide. `groups` has one entry per type, exposure and year holding any address, `{ type, exposed, last_signed_year, count, supply, outputs, bins }`, its `bins` columns `{ bin, count, supply, outputs }` from the lowest balances. Types are p2pk (33- and 65-byte keys together), p2pkh, p2sh, p2wpkh, p2wsh and p2tr. An address is exposed once the chain shows its public key: a pay-to-key or Taproot address from its funding, any other once it spent. Counted per address, not per key: an address whose key was made public by another address counts as hidden until it shows the key itself. That left at least 2,832 BTC out of the whole exposed supply (0.04%) at block 979,786, in a search that didn't cover P2WSH addresses. The last-signed year is the UTC calendar year of the address's last spend, or of its first funding if it never spent: funding it more keeps the year, and an address emptied and funded again counts from that funding. Amounts are BTC.

        Endpoint: `GET /api/address/breakdown`"""
        return self.get_json('/api/address/breakdown')

    def get_exposed_balances(self) -> ExposedBalances:
        """Exposed addresses by balance.

        How many addresses with a public key visible on the chain hold bitcoin, and how much, by balance. These are the pay-to-key and Taproot addresses, and any address once it spent, that hold more than zero after the latest published block. Returns `{ height, hash, date, count, supply, bins }` where `bins` is columns, `{ min, max, count, supply }`, one entry per balance bin holding any, from the lowest balances: each bin holds balances from `min` up to, not including, `max`, 1/64 of a decade (3.7%) wide, its edges 10^(i/64) satoshis rounded, from 1 satoshi to the 21M BTC cap. Amounts are BTC. Counted per address, not per key: an address whose key was made public by another address counts as hidden until it shows the key itself. That left at least 2,832 BTC out of the whole exposed supply (0.04%) at block 979,786, in a search that didn't cover P2WSH addresses.

        Endpoint: `GET /api/address/exposed-balances`"""
        return self.get_json('/api/address/exposed-balances')

    def get_address_hash_prefix_matches(self, address_type: AddressOutputType, prefix: str) -> AddressHashPrefixMatches:
        """Address hash-prefix matches.

        The addresses whose hash starts with the given characters, so a wallet can look up its own without revealing them. The hash is RapidHash v3 over the raw address payload bytes, the prefix its first 1 to 16 hex characters, among addresses of one type: no raw address or xpub is sent. At most 100 are listed, and `truncated` says whether more match. Each match's balance is at `GET /api/address/{address}`.

        Endpoint: `GET /api/address/hash-prefix/{address_type}/{prefix}`"""
        return self.get_json(f'/api/address/hash-prefix/{_segment(address_type)}/{_segment(prefix)}')

    def get_address(self, address: Address) -> AddressStats:
        """Address information.

        An address's balance and transaction counts, confirmed and pending. Supports P2PKH, P2SH, P2WPKH, P2WSH, P2TR and P2A addresses, and P2PK public keys in hex (33 or 65 bytes). An output paid straight to a public key, as most block rewards of 2009 were, is listed under that key and not under the address made from it: the first block's 50 BTC are under its miner's key, not under `1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa`. Whether the address's public key is on show: `GET /api/address/{address}/exposed`.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address)*

        Endpoint: `GET /api/address/{address}`"""
        return self.get_json(f'/api/address/{_segment(address)}')

    def get_address_exposed(self, address: Address) -> AddressExposed:
        """Address exposure.

        Whether an address's public key has been shown, on the chain or in the mempool, and why. The answer is `{"exposed": true, "by": "type", "unchecked": []}`, or `{"exposed": false, "by": null, "unchecked": ["addresses", ...]}`. `by` is the first reason that applies, in this order: `type`, the address holds the key (`p2pk33`, `p2pk65` and `p2tr`); `spent`, a confirmed transaction spent from it (`p2pkh`, `p2sh`, `p2wpkh` and `p2wsh` show their key, or script, when they spend); `pending`, a transaction in the mempool spends from it; `sibling`, another address of the same key or script shows it. Siblings are every address that can be worked out from this one. For `p2pkh` and `p2wpkh`, which share their 20 bytes: each other, the `p2sh` address around the `p2wpkh` one (a "nested SegWit" address, starting with 3), the `p2sh` and `p2wsh` addresses of the `p2pkh` script, and a confirmed `p2pk33` or `p2pk65` output of the key, compressed or uncompressed. For `p2wsh`: the two `p2sh` addresses of its script. A `p2sh` address gives no other. A sibling's spend counts confirmed or pending.

        `exposed: false` is never a promise that the key is secret: it says Bitview found it in none of the places it looks. `unchecked` names the places it doesn't look, where the key may be on show all the same: `addresses`, spends from an address of the key that can't be worked out from this one (its other encoding's or, for `p2sh` and `p2wsh`, any other address of the key); `outputs`, bare multisig outputs listing the key and, for `p2sh` and `p2wsh`, pay-to-key ones; `scripts`, a multisig, Lightning or other script holding the key, shown by another address's spend; `taproot`, a Taproot address or spend using the key; `mempool`, transactions replaced or dropped before they confirmed, and keys in the outputs and scripts of waiting ones; `offchain`, an extended public key given to an app, a signed message, another chain, Lightning announcements. The list is empty when `exposed` is `true`, and for a `p2a` address, which has no key. An address that isn't valid answers as it does for `GET /api/address/{address}`.

        Endpoint: `GET /api/address/{address}/exposed`"""
        return self.get_json(f'/api/address/{_segment(address)}/exposed')

    def get_address_history(self, address: Address, *, start: Optional[RangeIndex] = None, end: Optional[RangeIndex] = None, order: Optional[HistoryOrder] = None, after_txid: Optional[Txid] = None, limit: Optional[int] = None, format: Optional[Format] = None) -> Union[AddressHistory, str]:
        """Address history.

        Every payment to and from an address, newest first, a row each: when, by which transaction, how much its balance changed, the balance after it, and what that change was worth in dollars by Bitview's own estimate of the price. For a year: `?start=2025-01-01&end=2026-01-01`; for a spreadsheet: `format=csv`, the columns and rows alone. `opening_sat` plus every `change_sat` is `closing_sat`. An answer holds at most 100 rows in blocks; more are read page by page with `limit=100`, then `after_txid`, the last row's `txid`, while `more` is `true`. When was an address first paid? The first row of `order=oldest&limit=1`: the oldest come first, and `after_txid` goes on to the newer ones. Newest first, the balance after a row is the balance after the row above it, less the change of that row above: further than about 200 payments from both ends of a long history, `balance_sat`, `opening_sat` and `closing_sat` are `null`, which is not zero, and whoever reads from the newest page goes on from the last balance they had by that sum; oldest first, by adding each row's own change. Payments not in a block yet come first, all on the first page, without a time, a height or dollars, and `unfinished` says how many; oldest first they come last, on the page whose `more` is `false`, and only that one counts those left out; while what one of them spends is still being looked up, its change and the balances from it on are `null`. Asking with an `end` leaves them out, and more than 100 of them are left out too: `waiting_left_out` says how many, and beside a CSV the header `Bitview-Waiting-Left-Out`. Dates pick blocks as they do in a series, so a block's own time can lie a little outside them. An address never used answers no rows and a balance of 0. Blockchain data only: which payments belong to one person, or what tax is due, it can't say.

        Endpoint: `GET /api/address/{address}/history`"""
        params: List[Tuple[str, Any]] = []
        if start is not None: params.append(('start', start))
        if end is not None: params.append(('end', end))
        if order is not None: params.append(('order', order))
        if after_txid is not None: params.append(('after_txid', after_txid))
        if limit is not None: params.append(('limit', limit))
        if format is not None: params.append(('format', format))
        query = urlencode(params)
        path = f'/api/address/{_segment(address)}/history{"?" + query if query else ""}'
        if format == 'csv':
            return self.get_text(path)
        return self.get_json(path)

    def get_address_txs(self, address: Address, *, after_txid: Optional[Txid] = None, max_txs: Optional[int] = None) -> List[Transaction]:
        """Address transactions.

        An address's transactions, newest first: those waiting in the mempool, then the confirmed ones. Up to `max_txs` are answered (50 by default and at most). To continue, pass the last returned txid as `after_txid`, or request `GET /api/address/{address}/txs/chain/{after_txid}` for confirmed history. It gives no dollars: `GET /api/address/{address}/history` says what each payment was worth, and `GET /api/series/price_close/day1?start=2025-03-15&limit=1` a day's closing price. Two lists are far smaller, about 140 bytes a transaction, because they leave out inputs, outputs and fees. `GET /api/address/{address}/txs/brief` gives only the latest 50, those waiting in the mempool included: each one's ID, `value` (the satoshis the address received less those it spent), any look-alike addresses and, once it is in a block, the block's height and time. `GET /api/address/{address}/txs/summary` gives the whole confirmed history, up to 5,000 a page, without those waiting: each one's ID, `value`, block height and time, and place in the block.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions)*

        Endpoint: `GET /api/address/{address}/txs`"""
        params: List[Tuple[str, Any]] = []
        if after_txid is not None: params.append(('after_txid', after_txid))
        if max_txs is not None: params.append(('max_txs', max_txs))
        query = urlencode(params)
        path = f'/api/address/{_segment(address)}/txs{"?" + query if query else ""}'
        return self.get_json(path)

    def get_address_confirmed_txs(self, address: Address, *, max_txs: Optional[int] = None) -> List[Transaction]:
        """Address confirmed transactions.

        An address's newest confirmed transactions, up to `max_txs` (25 by default and at most). For the next page, request `GET /api/address/{address}/txs/chain/{after_txid}` with the last returned txid. Two lists are far smaller, about 140 bytes a transaction, because they leave out inputs, outputs and fees. `GET /api/address/{address}/txs/brief` gives only the latest 50, those waiting in the mempool included: each one's ID, `value` (the satoshis the address received less those it spent), any look-alike addresses and, once it is in a block, the block's height and time. `GET /api/address/{address}/txs/summary` gives the whole confirmed history, up to 5,000 a page, without those waiting: each one's ID, `value`, block height and time, and place in the block.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-chain)*

        Endpoint: `GET /api/address/{address}/txs/chain`"""
        params: List[Tuple[str, Any]] = []
        if max_txs is not None: params.append(('max_txs', max_txs))
        query = urlencode(params)
        path = f'/api/address/{_segment(address)}/txs/chain{"?" + query if query else ""}'
        return self.get_json(path)

    def get_address_confirmed_txs_after(self, address: Address, after_txid: Txid, *, max_txs: Optional[int] = None) -> List[Transaction]:
        """Address confirmed transactions (paginated).

        An address's confirmed transactions older than `after_txid`, newest first: the next page of `GET /api/address/{address}/txs/chain`. Up to `max_txs` are answered (25 by default and at most); a txid outside the address's history answers `[]`. Esplora and mempool.space page the same way. Two lists are far smaller, about 140 bytes a transaction, because they leave out inputs, outputs and fees. `GET /api/address/{address}/txs/brief` gives only the latest 50, those waiting in the mempool included: each one's ID, `value` (the satoshis the address received less those it spent), any look-alike addresses and, once it is in a block, the block's height and time. `GET /api/address/{address}/txs/summary` gives the whole confirmed history, up to 5,000 a page, without those waiting: each one's ID, `value`, block height and time, and place in the block.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-chain)*

        Endpoint: `GET /api/address/{address}/txs/chain/{after_txid}`"""
        params: List[Tuple[str, Any]] = []
        if max_txs is not None: params.append(('max_txs', max_txs))
        query = urlencode(params)
        path = f'/api/address/{_segment(address)}/txs/chain/{_segment(after_txid)}{"?" + query if query else ""}'
        return self.get_json(path)

    def get_address_txs_summary(self, address: Address, *, max_txs: Optional[str] = None) -> List[AddressTxSummary]:
        """Address transaction summary.

        What each of an address's confirmed transactions did to its balance, newest first: the transaction's ID, its block's height and time, its place in the block, and `value`, the satoshis the address received less those it spent. Up to `max_txs` are answered (5,000 by default and at most). For the next page, request `GET /api/address/{address}/txs/summary/{last_seen_txid}` with the last returned txid. It gives no dollars: `GET /api/address/{address}/history` says what each payment was worth, and `GET /api/series/price_close/day1?start=2025-03-15&limit=1` a day's closing price.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-summary)*

        Endpoint: `GET /api/address/{address}/txs/summary`"""
        params: List[Tuple[str, Any]] = []
        if max_txs is not None: params.append(('max_txs', max_txs))
        query = urlencode(params)
        path = f'/api/address/{_segment(address)}/txs/summary{"?" + query if query else ""}'
        return self.get_json(path)

    def get_address_txs_summary_after(self, address: Address, last_seen_txid: str, *, max_txs: Optional[str] = None) -> List[AddressTxSummary]:
        """Address transaction summary (paginated).

        What each of an address's confirmed transactions older than `last_seen_txid` did to its balance: the next page of `GET /api/address/{address}/txs/summary`. Up to `max_txs` are answered (5,000 by default and at most). A txid outside the address's history, or one waiting in the mempool, answers `[]`; one the server doesn't know answers 422.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-summary)*

        Endpoint: `GET /api/address/{address}/txs/summary/{last_seen_txid}`"""
        params: List[Tuple[str, Any]] = []
        if max_txs is not None: params.append(('max_txs', max_txs))
        query = urlencode(params)
        path = f'/api/address/{_segment(address)}/txs/summary/{_segment(last_seen_txid)}{"?" + query if query else ""}'
        return self.get_json(path)

    def get_address_txs_brief(self, address: Address) -> List[AddressTxBrief]:
        """Address transactions in brief.

        An address's latest 50 transactions, usually in a few KB: those `GET /api/address/{address}/txs` answers whole, the ones waiting in the mempool first, then the confirmed ones, newest first. Each has its ID, its block's height and time, and `value`: the satoshis the address received less those it spent. A waiting one has no height or time, and no `value` while what it spends is still being looked up. `paid_itself` is `true` where the address only paid itself: all the transaction spends and pays is its own, so the fee is `-value`. For the whole confirmed history: `GET /api/address/{address}/txs/summary`.

        `look_alikes` helps against address poisoning: a small payment sent so that an address made to resemble a familiar one is copied by mistake. It lists the addresses in the transaction that look like the one asked for, or like an address in another of these transactions, and is mostly `[]`. Of two such others each is listed as like the other: which one is genuine can't be told from here, and a likeness can be chance. Two addresses look alike when their last 4 characters agree and so do the first ones, past what every address of their type begins with (`1`, `3`, `bc1q`, `bc1p`): 2 of them against the address asked for, 3 between two others. Upper and lower case count as the same. One further back in the history isn't looked for, nor are two others compared that first appear in the same transaction: whoever made it chose both.

        Endpoint: `GET /api/address/{address}/txs/brief`"""
        return self.get_json(f'/api/address/{_segment(address)}/txs/brief')

    def get_address_mempool_txs(self, address: Address, *, max_txs: Optional[int] = None) -> List[Transaction]:
        """Address mempool transactions.

        An address's transactions still waiting in the mempool, newest first, up to `max_txs` (50 by default and at most).

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-mempool)*

        Endpoint: `GET /api/address/{address}/txs/mempool`"""
        params: List[Tuple[str, Any]] = []
        if max_txs is not None: params.append(('max_txs', max_txs))
        query = urlencode(params)
        path = f'/api/address/{_segment(address)}/txs/mempool{"?" + query if query else ""}'
        return self.get_json(path)

    def get_address_utxos(self, address: Address) -> List[Utxo]:
        """Address UTXOs.

        The outputs an address can still spend (UTXOs, unspent transaction outputs), unconfirmed ones included. Outputs that mempool transactions spend are left out. An address with more of them than `address_unspent_outputs` of `x-limits` (in `/openapi.json`; 500 by default) answers 400.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-utxo)*

        Endpoint: `GET /api/address/{address}/utxo`"""
        return self.get_json(f'/api/address/{_segment(address)}/utxo')

    def validate_address(self, address: str) -> AddressValidation:
        """Validate address.

        Whether a string is a valid Bitcoin address and, if so, its type and scriptPubKey. An invalid address answers `isvalid: false` with an error message; a string that isn't 2 to 130 letters and digits answers 400.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-validate)*

        Endpoint: `GET /api/v1/validate-address/{address}`"""
        return self.get_json(f'/api/v1/validate-address/{_segment(address)}')

    def get_block(self, hash: BlockHash) -> BlockInfo:
        """Block information.

        Details of a block by hash: height, time, transaction count, size, weight, and difficulty.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block)*

        Endpoint: `GET /api/block/{hash}`"""
        return self.get_json(f'/api/block/{_segment(hash)}')

    def get_block_v1(self, hash: BlockHash) -> BlockInfoV1:
        """Block with extras.

        A block's details with its fees, its reward and the mining pool that found it. It answers every field of `GET /api/block/{hash}`, plus `extras` and `stale`. `extras` holds the fees (total, median, percentiles), the reward, the pool, the coinbase, the input and output totals, the UTXO set's size, the bitcoin price in USD, the stale blocks at its height (`orphans`), and how the block matched the one this server expected from the mempool (`matchRate`, `expectedFees`; null without an audit). `stale` is always false: a block outside the best chain is not found.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-v1)*

        Endpoint: `GET /api/v1/block/{hash}`"""
        return self.get_json(f'/api/v1/block/{_segment(hash)}')

    def get_block_summary(self, hash: BlockHash) -> List[BlockTxSummary]:
        """Block summary.

        Every transaction of a block, in block order, as mempool.space summarises them.

        `vsize` is the weight / 4, unrounded, and `value` the sum of the outputs. `rate` is the effective feerate, unrounded: the fee over the virtual size Bitcoin Core's policy uses (larger for a transaction with many signature operations), as `GET /api/v1/cpfp/{txid}` measures it, or that of its chunk, the group of related transactions it was worth mining with. mempool.space's rates can differ: in many blocks it divides by the weight / 4 rounded up, which makes most of them slightly lower, and it groups transactions by a quicker approximation.

        `flags` takes mempool.space's bits. Some follow Bitview's own definition:
        - `nonstandard`: Bitcoin Core's default policy at the block's height, as far as one transaction shows.
        - `p2pk`: only when the key's first byte fits its length; mempool.space goes by the script's shape.
        - `cpfp_parent`, `cpfp_child`: only where a transaction paid less, or more, than its share of its group's fee, by weight, by at least one satoshi and the price of one vbyte at the group's rate; mempool.space marks any relative in the block.
        - `op_return`: only when nothing but data follows `OP_RETURN`.
        - `inscription`: Ordinals envelopes only, not other protocols'.
        - `fake_scripthash`: data that fills its scripts exactly counts only over two outputs or more, the last of at most 10,000 sats.
        - `coinjoin`: no address may repeat, even among the inputs alone, and a bare public key counts as an address; mempool.space allows both. There is no `OP_RETURN` output and no inscription, and neither the inputs nor the outputs are five times as many as the other, or more. An amount found on both sides counts once, where mempool.space counts it on each.
        - `batch_payout`: never the coinbase.
        - `sighash_*`: from signatures read as a node reads them, where mempool.space goes by their sizes.
        - `replacement`: never set, as the chain doesn't tell.

        Endpoint: `GET /api/v1/block/{hash}/summary`"""
        return self.get_json(f'/api/v1/block/{_segment(hash)}/summary')

    def get_block_tx_summary(self, hash: BlockHash, txid: Txid) -> BlockTxSummary:
        """Block summary of one transaction.

        One transaction of a block, as `GET /api/v1/block/{hash}/summary` shows it. 404 when the block doesn't hold it.

        Endpoint: `GET /api/v1/block/{hash}/tx/{txid}/summary`"""
        return self.get_json(f'/api/v1/block/{_segment(hash)}/tx/{_segment(txid)}/summary')

    def get_block_sent(self, hash: BlockHash) -> BlockSent:
        """What a block's transactions sent.

        Every transaction of a block but the coinbase in one answer, a list for each fact about them: how much it sent, who got it (others, only itself, or nobody), its fee, its size, how many outputs it spent, whether it has an `OP_RETURN` output (one that only holds data), and which of them have the same address on their first input. No address is named.

        What is sent is an upper limit, as in `GET /api/txs/day/{date}`: all that didn't go back to an address the transaction spent from, `OP_RETURN` outputs left out. Change to a new address counts too, as the chain doesn't tell it from a payment.

        Endpoint: `GET /api/block/{hash}/sent`"""
        return self.get_json(f'/api/block/{_segment(hash)}/sent')

    def get_block_notes(self, hash: BlockHash) -> BlockNotes:
        """A block's notes by kind.

        How many of a block's transactions carry a note, what an `OP_RETURN` output holds (an output that only carries data), and how many of each kind: minting a token (Runes, a way of putting tokens on Bitcoin), other Runes notes, words, other text, and the rest. Counts only: what a note says isn't given, nor which transaction carries it. The coinbase is left out.

        Each kind is told by a rule on the bytes, not by a guess of what they are for: an order to an exchange, or a note of another token protocol, is among the words, the text or the rest. The formats of single protocols are counted by block in the `op_return_*` series.

        Endpoint: `GET /api/block/{hash}/notes`"""
        return self.get_json(f'/api/block/{_segment(hash)}/notes')

    def get_block_header(self, hash: BlockHash) -> Hex:
        """Block header.

        The block's 80-byte header, in hex.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-header)*

        Endpoint: `GET /api/block/{hash}/header`"""
        return self.get_text(f'/api/block/{_segment(hash)}/header')

    def get_block_hash_by_height(self, height: Height) -> BlockHash:
        """Block hash by height.

        The hash of the block at a height, as plain text.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-height)*

        Endpoint: `GET /api/block-height/{height}`"""
        return self.get_text(f'/api/block-height/{_segment(height)}')

    def get_block_by_timestamp(self, timestamp: Timestamp) -> BlockTimestamp:
        """Block by timestamp.

        The block whose timestamp is the closest at or before the given UNIX time. Of several with that timestamp, the lowest. For a time to come, that is the latest block.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-timestamp)*

        Endpoint: `GET /api/v1/mining/blocks/timestamp/{timestamp}`"""
        return self.get_json(f'/api/v1/mining/blocks/timestamp/{_segment(timestamp)}')

    def get_block_raw(self, hash: BlockHash) -> bytes:
        """Raw block.

        The whole block, in its raw binary form.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-raw)*

        Endpoint: `GET /api/block/{hash}/raw`"""
        return self.get(f'/api/block/{_segment(hash)}/raw')

    def get_block_status(self, hash: BlockHash) -> BlockStatus:
        """Block status.

        Whether the block is in the best chain and, if so, its height and the hash of the next block. A block outside the best chain (orphaned or unknown) reports `in_best_chain: false`.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-status)*

        Endpoint: `GET /api/block/{hash}/status`"""
        return self.get_json(f'/api/block/{_segment(hash)}/status')

    def get_block_tip_height(self) -> Height:
        """Block tip height.

        Height of the latest block.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-tip-height)*

        Endpoint: `GET /api/blocks/tip/height`"""
        return int(self.get_text('/api/blocks/tip/height'))

    def get_block_tip_hash(self) -> BlockHash:
        """Block tip hash.

        Hash of the latest block.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-tip-hash)*

        Endpoint: `GET /api/blocks/tip/hash`"""
        return self.get_text('/api/blocks/tip/hash')

    def get_block_txid(self, hash: BlockHash, index: BlockTxIndex) -> Txid:
        """Transaction ID at index.

        The ID of the transaction at a position in the block (0 is the first), as plain text.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transaction-id)*

        Endpoint: `GET /api/block/{hash}/txid/{index}`"""
        return self.get_text(f'/api/block/{_segment(hash)}/txid/{_segment(index)}')

    def get_block_txids(self, hash: BlockHash) -> List[Txid]:
        """Block transaction IDs.

        The IDs of the block's transactions, in block order.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transaction-ids)*

        Endpoint: `GET /api/block/{hash}/txids`"""
        return self.get_json(f'/api/block/{_segment(hash)}/txids')

    def get_block_txs(self, hash: BlockHash) -> List[Transaction]:
        """Block transactions.

        The block's first transactions, up to 25. The next ones are at `GET /api/block/{hash}/txs/{start_index}`.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transactions)*

        Endpoint: `GET /api/block/{hash}/txs`"""
        return self.get_json(f'/api/block/{_segment(hash)}/txs')

    def get_block_txs_from_index(self, hash: BlockHash, start_index: BlockTxIndex) -> List[Transaction]:
        """Block transactions (paginated).

        Up to 25 of the block's transactions, from position `start_index` on, a multiple of 25.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transactions)*

        Endpoint: `GET /api/block/{hash}/txs/{start_index}`"""
        return self.get_json(f'/api/block/{_segment(hash)}/txs/{_segment(start_index)}')

    def get_blocks(self) -> List[BlockInfo]:
        """Recent blocks.

        The last 10 blocks.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks)*

        Endpoint: `GET /api/blocks`"""
        return self.get_json('/api/blocks')

    def get_blocks_from_height(self, height: Height) -> List[BlockInfo]:
        """Blocks from height.

        Up to 10 blocks, from the given height down. For example, height=100 returns blocks 100, 99, 98, ..., 91. Height=0 returns only block 0. A height past the tip is not found.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks)*

        Endpoint: `GET /api/blocks/{height}`"""
        return self.get_json(f'/api/blocks/{_segment(height)}')

    def get_blocks_v1(self) -> List[BlockInfoV1]:
        """Recent blocks with extras.

        The last 15 blocks, each with its fees, its reward and the mining pool that found it. Each row is as `GET /api/v1/block/{hash}` answers it.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks-v1)*

        Endpoint: `GET /api/v1/blocks`"""
        return self.get_json('/api/v1/blocks')

    def get_blocks_v1_from_height(self, height: Height) -> List[BlockInfoV1]:
        """Blocks from height with extras.

        Up to 15 blocks, from the given height down, each with its fees, its reward and the mining pool that found it. Each row is as `GET /api/v1/block/{hash}` answers it. They are the published blocks among the 15 heights ending at the given one, so fewer (or none) past the tip.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks-v1)*

        Endpoint: `GET /api/v1/blocks/{height}`"""
        return self.get_json(f'/api/v1/blocks/{_segment(height)}')

    def get_chain_tips(self) -> List[ChainTip]:
        """Chain tips.

        The last block of every chain the server's node knows: the best chain and each fork off it. They are listed as the node lists them (bitcoind's `getchaintips`, read at each new block). Only what this node saw: a resynced one knows few forks. 503 until the node's first answer is read.

        Endpoint: `GET /api/v1/chain-tips`"""
        return self.get_json('/api/v1/chain-tips')

    def get_stale_tips(self) -> List[ChainTip]:
        """Stale tips.

        The latest stale blocks, mined but left out of the best chain, highest first: the last block of each of the 25 highest forks. This is no record of all there have been: a node only learns of a fork while it runs, so there are none here from before this server's node was set up, and earlier ones have been longer. They are the forks the server's node holds as valid (`valid-fork` or `valid-headers` in `getchaintips`); every fork at the last height listed comes along, so a page ends between heights. Each fork's other blocks are listed in `extras.orphans` of the block rows at their heights. mempool.space's `stale`, `canonical`, `resolvedBy` and `txOverlap` are left out: the stale block's own details aren't indexed, and the canonical blocks at the tip's height and the next are rows of `/api/v1/blocks/{height}`. 503 until the node's first answer is read.

        Endpoint: `GET /api/v1/stale-tips`"""
        return self.get_json('/api/v1/stale-tips')

    def get_stale_tips_below(self, height: Height) -> List[ChainTip]:
        """Stale tips below a height.

        Stale blocks below a height, highest first: the next page of `GET /api/v1/stale-tips`. It lists the last blocks of 25 forks and of every other at the last height listed; empty past the last, about where this server's node was set up, not where forks began.

        Endpoint: `GET /api/v1/stale-tips/{height}`"""
        return self.get_json(f'/api/v1/stale-tips/{_segment(height)}')

    def get_patoshi_blocks(self) -> PatoshiBlocks:
        """Blocks likely mined by Satoshi.

        The blocks `is_patoshi` marks, about 21,000 from 2009 and 2010, by UTC day, with which of their coins have moved, when, and how much never has. It is an estimate: they share one early miner's pattern (Sergio Lerner's 'Patoshi'), often taken to be Satoshi Nakamoto's; the chain shows a way of mining, not who mined. The series `is_patoshi` says how it is read and how far to trust it.

        Amounts are in sats. Each block mined `value`, except those in `other_values`; block 0 is there at 0, as its 50 BTC can never be spent. The blocks' amounts less those in `moved` add up to `unmoved`, which is `patoshi_supply` at the latest block.

        Beside them, `unmarked_blocks` counts the other blocks up to the last marked one, and `unmarked_unmoved_blocks` those of them whose coins have never moved. Nearly all of the first are other miners'. Of the second, about 1,100 are likely the pattern's own, which the method leaves out (their nonces say how many, not which), so other miners' are nearer 3,800.

        The answer changes only when coins of the chain's first 70,000 blocks move: some months never, some days many times. A client that has it gets 304 until then. The `Bitview-Height` header, sent with the 304 too, is the latest block it was checked against. About 136 KB. 404 off mainnet, and until the chain holds block 70,000.

        Endpoint: `GET /api/blocks/patoshi`"""
        return self.get_json('/api/blocks/patoshi')

    def get_block_audit_file(self, start: Height) -> str:
        """Block audits as a text file.

        How 100 blocks compared with the ones this server expected from the mempool (their audits), from `start`, a multiple of 100. Each block is one line of tab-separated text, with its `observer`: this server's `--publicurl`, or `local` without one. A transaction the block left out is named by the later block that mined it (`+2:7,12-15` is positions 7 and 12 to 15 of the block two heights up), or by its txid when none of the next 36 blocks did. So a block's line appears about seven hours after it, and never changes. Only the audits this server recorded itself are here. Another server takes the file, as it is, in its `<bitviewdir>/mempool/audit-imports/` folder, for the blocks it has no audit of.

        Endpoint: `GET /api/server/audits/{start}`"""
        return self.get_text(f'/api/server/audits/{_segment(start)}')

    def get_audited_heights(self) -> List[List[Height]]:
        """Audited heights.

        Which blocks this server compared with the ones it expected from the mempool (their audits), as runs of heights, both ends included. The runs are `[first, last]` in ascending order, such as `[[976752, 978502], [978716, 979120]]`. They count the audits taken from other servers' files too; `GET /api/server/audits/{start}` gives only this server's own.

        Endpoint: `GET /api/server/audits`"""
        return self.get_json('/api/server/audits')

    def get_block_audit_summary(self, hash: BlockHash) -> AuditSummary:
        """Block health of a block.

        How closely a block matched the one a server expected from its mempool (the transactions waiting to be mined), with the fees and weight expected. `matchRate` is the percent of the expected block's counted transactions the block included, as mempool.space computes block health (extra transactions don't lower it; ones too fresh, conflicting, under 1 sat/vB or displaced by better-paying extras aren't counted). With it come the expected fees and weight, the block's height and time, and `observer`, the server that expected it: this one, or another whose audits it took. A block with no audit answers 404.

        Endpoint: `GET /api/v1/block/{hash}/audit-summary`"""
        return self.get_json(f'/api/v1/block/{_segment(hash)}/audit-summary')

    def get_block_audit(self, hash: BlockHash) -> AuditDetail:
        """Transactions a block left out of or added to its expected template.

        Which transactions a block left out of, or added to, the one a server expected from its mempool, with how closely the two matched (`matchRate`). The lists are `missingTxs` (expected at 1 sat/vB or more, not mined, and not displaced by better-paying extras), `freshTxs` (expected, their package first seen within 3 minutes of the block, so not counted), `fullrbfTxs` (expected ones the block double-spent, with their descendants, and the mined ones that did it), `addedTxs` (mined, known but not expected) and `unseenTxs` (mined, not in the mempool before); `prioritizedTxs`, `sigopTxs` and `acceleratedTxs` are always empty here. `observer` is the server that expected it: this one, or another whose audits it took. A block with no audit answers 204 with no body, as mempool.space does, which the MCP tool reads as `null`.

        A 204 (no content) fails; the same name ending in "or none" reads it as null.

        Endpoint: `GET /api/v1/mining/blocks/audit/{hash}`"""
        return self.get_json(f'/api/v1/mining/blocks/audit/{_segment(hash)}')

    def get_block_audit_or_none(self, hash: BlockHash) -> Optional[AuditDetail]:
        """Transactions a block left out of or added to its expected template.

        Which transactions a block left out of, or added to, the one a server expected from its mempool, with how closely the two matched (`matchRate`). The lists are `missingTxs` (expected at 1 sat/vB or more, not mined, and not displaced by better-paying extras), `freshTxs` (expected, their package first seen within 3 minutes of the block, so not counted), `fullrbfTxs` (expected ones the block double-spent, with their descendants, and the mined ones that did it), `addedTxs` (mined, known but not expected) and `unseenTxs` (mined, not in the mempool before); `prioritizedTxs`, `sigopTxs` and `acceleratedTxs` are always empty here. `observer` is the server that expected it: this one, or another whose audits it took. A block with no audit answers 204 with no body, as mempool.space does, which the MCP tool reads as `null`.

        A 204 (no content) reads as null.

        Endpoint: `GET /api/v1/mining/blocks/audit/{hash}`"""
        return self.get_json_or_none(f'/api/v1/mining/blocks/audit/{_segment(hash)}')

    def get_block_audit_score(self, hash: BlockHash) -> AuditScoreResponse:
        """Block health score of a block.

        The same block health as `GET /api/v1/block/{hash}/audit-summary`, in the shape mempool.space gives a block's score. It says how closely the block matched the one this server expected from the mempool, with the expected fees and weight. `matchRate` is in percent. A block with no audit returns the JSON string "null".

        Endpoint: `GET /api/v1/mining/blocks/audit/score/{hash}`"""
        return self.get_json(f'/api/v1/mining/blocks/audit/score/{_segment(hash)}')

    def get_recent_audit_scores(self) -> List[AuditScore]:
        """Block health of the latest 16 blocks.

        How closely each of the latest 16 blocks matched the one this server expected from the mempool, in percent. `matchRate` is mempool.space's block health, as `GET /api/v1/block/{hash}/audit-summary` defines it; each row names its block by hash, and blocks with no audit are left out.

        Endpoint: `GET /api/v1/mining/blocks/audit/scores`"""
        return self.get_json('/api/v1/mining/blocks/audit/scores')

    def get_audit_scores(self, height: Height) -> List[AuditScore]:
        """Block health of the 16 blocks through a height.

        How closely each of the 16 blocks ending at `height` matched the one this server expected from the mempool, in percent. `matchRate` is mempool.space's block health, as `GET /api/v1/block/{hash}/audit-summary` defines it; each row names its block by hash, and blocks with no audit are left out.

        Endpoint: `GET /api/v1/mining/blocks/audit/scores/{height}`"""
        return self.get_json(f'/api/v1/mining/blocks/audit/scores/{_segment(height)}')

    def get_audit_predictions(self, time_period: TimePeriod) -> List[List[Union[int, Height, float]]]:
        """Block health over time.

        How closely blocks matched the ones this server expected from the mempool, one block for each stretch of a period. The rows are `[timestamp, height, matchRate]` (in percent, as `GET /api/v1/block/{hash}/audit-summary` defines it): one per time bucket, its first audited block. Over HTTP, the `x-total-count` header counts the period's audited blocks.

        Endpoint: `GET /api/v1/mining/blocks/predictions/{time_period}`"""
        return self.get_json(f'/api/v1/mining/blocks/predictions/{_segment(time_period)}')

    def get_transaction_audit(self, hash: BlockHash, txid: Txid) -> TxAudit:
        """Whether a mined transaction was expected.

        Whether one of a block's transactions was in the block this server expected from the mempool. `expected` says it was, `seen` that it was in the mempool before the block, and `conflict` that it double-spent an expected transaction; `added`, `prioritized` and `accelerated` are always false here.

        Endpoint: `GET /api/v1/block/{hash}/tx/{txid}/audit`"""
        return self.get_json(f'/api/v1/block/{_segment(hash)}/tx/{_segment(txid)}/audit')

    def get_deployments(self) -> List[Deployment]:
        """Soft-fork deployments.

        Every soft fork (a tightening of Bitcoin's rules) that mainnet's miners signalled for in the blocks they mined, oldest first. Each has its signal (a block version number, or one of version bits 0 to 12), counting window, threshold, start and timeout, activation height and the source of each value. Empty on other chains, whose heights and thresholds differ. The series `version_bit_{bit}_block_count_*` and `version_{number}_or_higher_block_count_*` count the blocks signalling each.

        Endpoint: `GET /api/deployments`"""
        return self.get_json('/api/deployments')

    def get_pools(self) -> List[PoolInfo]:
        """List all mining pools.

        Every known mining pool, by today's name, with the names it had before.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pools)*

        Endpoint: `GET /api/v1/mining/pools`"""
        return self.get_json('/api/v1/mining/pools')

    def get_pool_ranking(self, time_period: TimePeriod) -> PoolsSummary:
        """Mining pool statistics.

        Mining pools ranked by the blocks they mined over a period, with each one's share of all blocks. Each also has its count of empty blocks and how its blocks matched the ones expected from the mempool; the answer adds the network's estimated hashrate over the last 24 hours, 3 days and 7 days.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pools)*

        Endpoint: `GET /api/v1/mining/pools/{time_period}`"""
        return self.get_json(f'/api/v1/mining/pools/{_segment(time_period)}')

    def get_pool(self, slug: PoolSlug) -> PoolDetail:
        """Mining pool details.

        Block counts and mining shares by time period for one pool.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool)*

        Endpoint: `GET /api/v1/mining/pool/{slug}`"""
        return self.get_json(f'/api/v1/mining/pool/{_segment(slug)}')

    def get_pools_hashrate(self) -> List[PoolHashrateEntry]:
        """All pools hashrate (all time).

        Each mining pool's estimated hashrate (the computing power it mines with), week by week over the whole chain. Only the pools that mined in the last week are listed, by time and then by their rank over that last week. `share` is the pool's part of a week's blocks, `avgHashrate` that part of the network's hashrate over the week. Weeks end on Mondays at 00:00 UTC.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-hashrates)*

        Endpoint: `GET /api/v1/mining/hashrate/pools`"""
        return self.get_json('/api/v1/mining/hashrate/pools')

    def get_pools_hashrate_by_period(self, time_period: TimePeriod) -> List[PoolHashrateEntry]:
        """All pools hashrate.

        Each mining pool's estimated hashrate (the computing power it mines with), week by week over a period. The rows are as in `GET /api/v1/mining/hashrate/pools`. Only completed weeks that end in the period are listed, so `24h` and `3d` are often empty.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-hashrates)*

        Endpoint: `GET /api/v1/mining/hashrate/pools/{time_period}`"""
        return self.get_json(f'/api/v1/mining/hashrate/pools/{_segment(time_period)}')

    def get_pool_hashrate(self, slug: PoolSlug) -> List[PoolHashrateEntry]:
        """Mining pool hashrate.

        One mining pool's estimated hashrate (the computing power it mines with), week by week over the whole chain. Weeks in which it found no block are left out.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-hashrate)*

        Endpoint: `GET /api/v1/mining/pool/{slug}/hashrate`"""
        return self.get_json(f'/api/v1/mining/pool/{_segment(slug)}/hashrate')

    def get_pool_blocks(self, slug: PoolSlug) -> List[BlockInfoV1]:
        """Mining pool blocks.

        The latest blocks a mining pool found, up to 100, newest first.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-blocks)*

        Endpoint: `GET /api/v1/mining/pool/{slug}/blocks`"""
        return self.get_json(f'/api/v1/mining/pool/{_segment(slug)}/blocks')

    def get_pool_blocks_from_height(self, slug: PoolSlug, height: Height) -> List[BlockInfoV1]:
        """Mining pool blocks before height.

        Up to 100 blocks a mining pool found below the given height, newest first. Pass the last height of a page to get the next one.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-blocks)*

        Endpoint: `GET /api/v1/mining/pool/{slug}/blocks/{height}`"""
        return self.get_json(f'/api/v1/mining/pool/{_segment(slug)}/blocks/{_segment(height)}')

    def get_hashrate(self) -> HashrateSummary:
        """Network hashrate (all time).

        The network's estimated hashrate (all miners' computing power) day by day, and every difficulty adjustment, since the first block. The answer also has the current hashrate, over the last 7 days, and the current difficulty.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-hashrate)*

        Endpoint: `GET /api/v1/mining/hashrate`"""
        return self.get_json('/api/v1/mining/hashrate')

    def get_hashrate_by_period(self, time_period: TimePeriod) -> HashrateSummary:
        """Network hashrate.

        The network's estimated hashrate (all miners' computing power) day by day over a period, with its difficulty adjustments. The answer also has the current hashrate, over the last 7 days, and the current difficulty.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-hashrate)*

        Endpoint: `GET /api/v1/mining/hashrate/{time_period}`"""
        return self.get_json(f'/api/v1/mining/hashrate/{_segment(time_period)}')

    def get_difficulty_adjustments(self) -> List[DifficultyAdjustmentEntry]:
        """Difficulty adjustments (all time).

        Every difficulty adjustment in the chain's history.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-difficulty-adjustments)*

        Endpoint: `GET /api/v1/mining/difficulty-adjustments`"""
        return self.get_json('/api/v1/mining/difficulty-adjustments')

    def get_difficulty_adjustments_by_period(self, time_period: TimePeriod) -> List[DifficultyAdjustmentEntry]:
        """Difficulty adjustments.

        The difficulty adjustments of a period, newest first. Each is `[timestamp, height, difficulty, adjustment]`, `adjustment` being the new difficulty divided by the one before.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-difficulty-adjustments)*

        Endpoint: `GET /api/v1/mining/difficulty-adjustments/{time_period}`"""
        return self.get_json(f'/api/v1/mining/difficulty-adjustments/{_segment(time_period)}')

    def get_reward_stats(self, block_count: int) -> RewardStats:
        """Mining reward statistics.

        What miners earned over the last `block_count` blocks: the total reward and the fees in it, with the number of transactions. Amounts are in sats.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-reward-stats)*

        Endpoint: `GET /api/v1/mining/reward-stats/{block_count}`"""
        return self.get_json(f'/api/v1/mining/reward-stats/{_segment(block_count)}')

    def get_block_fees(self, time_period: TimePeriod) -> List[BlockFeesEntry]:
        """Block fees.

        The average total of the fees in a block, point by point over a period. A point averages the blocks of a stretch of time that grows with the period: one block a point for `24h` and `3d`, 5 minutes for `1w`, up to a day for `all`. Fees are in sats, with the stretch's average bitcoin price in USD.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-fees)*

        Endpoint: `GET /api/v1/mining/blocks/fees/{time_period}`"""
        return self.get_json(f'/api/v1/mining/blocks/fees/{_segment(time_period)}')

    def get_block_rewards(self, time_period: TimePeriod) -> List[BlockRewardsEntry]:
        """Block rewards.

        The average reward a block paid its miner (new bitcoin plus fees), point by point over a period. The points are spaced as in `GET /api/v1/mining/blocks/fees/{time_period}`. Rewards are in sats, with the stretch's average bitcoin price in USD.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-rewards)*

        Endpoint: `GET /api/v1/mining/blocks/rewards/{time_period}`"""
        return self.get_json(f'/api/v1/mining/blocks/rewards/{_segment(time_period)}')

    def get_block_fee_rates(self, time_period: TimePeriod) -> List[BlockFeeRatesEntry]:
        """Block fee rates.

        The spread of the fee rates paid in blocks, from the lowest to the highest, point by point over a period. Each point has the minimum, the 10th, 25th, 50th (median), 75th and 90th percentiles and the maximum, in whole sat/vB (satoshis per virtual byte); `GET /api/v1/mining/blocks/fee-rates/{time_period}/precise` has 3 decimals.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-feerates)*

        Endpoint: `GET /api/v1/mining/blocks/fee-rates/{time_period}`"""
        return self.get_json(f'/api/v1/mining/blocks/fee-rates/{_segment(time_period)}')

    def get_block_fee_rates_precise(self, time_period: TimePeriod) -> List[BlockFeeRatesPreciseEntry]:
        """Block fee rates (precise).

        The spread of the fee rates paid in blocks, from the lowest to the highest, point by point over a period, to 3 decimals. Each point has the minimum, the 10th, 25th, 50th (median), 75th and 90th percentiles and the maximum, in sat/vB (satoshis per virtual byte).

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-feerates)*

        Endpoint: `GET /api/v1/mining/blocks/fee-rates/{time_period}/precise`"""
        return self.get_json(f'/api/v1/mining/blocks/fee-rates/{_segment(time_period)}/precise')

    def get_block_sizes_weights(self, time_period: TimePeriod) -> BlockSizesWeights:
        """Block sizes and weights.

        The average size (in bytes) and weight (in weight units) of blocks, point by point over a period. The points are spaced as in `GET /api/v1/mining/blocks/fees/{time_period}`.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-sizes-weights)*

        Endpoint: `GET /api/v1/mining/blocks/sizes-weights/{time_period}`"""
        return self.get_json(f'/api/v1/mining/blocks/sizes-weights/{_segment(time_period)}')

    def get_mempool_blocks(self) -> List[MempoolBlock]:
        """Projected mempool blocks.

        The next blocks as they'd be mined from the transactions waiting now, each with its size, transaction count and fees. Up to eight are projected, as mempool.space does. Every block, block 0 the next, is packed much as Bitcoin Core packs a block (whole CPFP chunks by feerate, in dependency order, within Core's default weight and sigop budgets), ranked by the node's signed modified fees (including `prioritisetransaction`), with paid fees in the statistics. One thing differs from Core: a large transaction, or group of linked ones, that just misses takes the place of the last smaller ones when it pays more than they do together. The last block holds whatever is left: more than a block when the mempool is busy. `GET /api/mempool-blocks/{index}` serves each with its transactions, except such a last one.

        Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-blocks-fees)*

        Endpoint: `GET /api/v1/fees/mempool-blocks`"""
        return self.get_json('/api/v1/fees/mempool-blocks')

    def get_recommended_fees(self) -> RecommendedFees:
        """Recommended fees.

        The fee rate to pay for a transaction to confirm in the next block, within half an hour or within an hour, in whole sat/vB (satoshis per virtual byte). `economyFee` is for one that can wait, and `minimumFee` is the lowest rate the mempool takes, rounded up to a whole sat/vB, so at least 1. `hourFee` is no promise of an hour: it is worked out from the middle rates of the next three projected blocks, and is lower when they aren't full. When the third block's middle rate is under `minimumFee`, it is `minimumFee`, so it can be 1 here and 1.6 in `GET /api/v1/fees/precise`, whose `minimumFee` can be far under 1. From 19 November to 17 December 2026 it was enough for a block within the hour 82.8% of the time.

        Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-recommended-fees)*

        Endpoint: `GET /api/v1/fees/recommended`"""
        return self.get_json('/api/v1/fees/recommended')

    def get_precise_fees(self) -> PreciseRecommendedFees:
        """Recommended fee rates (precise).

        The fee rate to pay for a transaction to confirm in the next block, within half an hour or within an hour, in sat/vB (satoshis per virtual byte) to three decimals. The fields are those of `GET /api/v1/fees/recommended`, but, as mempool.space does it, `fastestFee` has 0.5 sat/vB added and is at least 1, and `halfHourFee` has 0.25 added and is at least 0.5; the others can be under 1 sat/vB. `hourFee` is no promise of an hour: it is worked out from the middle rates of the next three projected blocks, and is lower when they aren't full. From 19 November to 17 December 2026 it was enough for a block within the hour 70.6% of the time; the one of `GET /api/v1/fees/recommended`, never under 1 and most often the higher of the two, 82.8%.

        Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-recommended-fees-precise)*

        Endpoint: `GET /api/v1/fees/precise`"""
        return self.get_json('/api/v1/fees/precise')

    def get_fee_estimates(self) -> FeeEstimates:
        """Fee estimates by blocks to wait.

        The fee rate to pay, in sat/vB (satoshis per virtual byte), by how many blocks a payment can wait: 1 to 25, 144 (about a day), 504 (about three and a half days) and 1008 (about a week). None of them is a promise. The form is Esplora's, for wallets and libraries written for it. The rates are those of `GET /api/v1/fees/precise`, shared out over the blocks: 1 and 2 are its `fastestFee`, 3 to 5 its `halfHourFee`, 6 to 25 its `hourFee`, 144 and 504 its `economyFee`, 1008 its `minimumFee`. A far target is no forecast: it says what is low now, down to the least the mempool takes, and can be too little if fees rise while the payment waits. `GET /api/fees/now` has prices of its own, and says how often those were enough.

        Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.

        *[Esplora docs](https://github.com/Blockstream/esplora/blob/master/API.md#get-fee-estimates)*

        Endpoint: `GET /api/fee-estimates`"""
        return self.get_json('/api/fee-estimates')

    def get_fees_now(self) -> FeesNow:
        """What to pay now, and how soon each fee rate would get into a block.

        What to pay for a place in a block now: `within_hour` for the next hour, `within_day` when a day is soon enough, each in sat/vB with how often it was enough lately. `rates` then says what any other fee rate gets.

        `within_hour` is just over the rate in the middle of the next block's room, and never under what half of the last 48 blocks took; while less than half a block waits, those 48 alone say it. `within_day` is just over what one in four of those blocks took, so never more. What a block took is the rate its cheapest tenth paid at most. The `Bitview-Height` header is the last of those blocks. Neither is a promise: `in_time` is the share of past minutes, over the last four weeks, at which a block took as little as the price said then, in time, and `minutes_counted` is how many minutes that rests on. Minutes close together share the same blocks: over a single day the share swings by some ten points. When fees climb fast, both miss more often than `in_time` says. `in_time` is null until 1,440 minutes are counted. For the hour these are minutes the server followed the mempool in, so a new server says null for its first day.

        `rates` is what a payment of 140 vbytes made now would get, at each of up to a few dozen fee rates, the dearest first: the projected block it would stand in, what is ahead of it, and in how many minutes it should be in a block. A larger payment waits a little longer. `GET /api/tx/{txid}/progress` says the same of a payment that already waits; one made now stands behind all who pay the same, one that waits behind half of them.

        The rates are chosen from the mempool. They lie closest together near the front of the queue, where little is ahead, and where the payments at one rate by themselves fill a large stretch of the queue, that rate and the one 0.001 sat/vB above it each have a row. For a rate between two, take the cheaper one's row: it gets that or better. The last is the least the server's node takes.

        `minutes` is a range, `early` to `late`, then the `likely` time. It is given for the next three blocks only (`block` 0 to 2), and null there too when the range would be over 6 hours wide. If it is null on the first row, no time can be told for now: the server hasn't followed the mempool for the whole of the last hour, because it has just started or its node stopped answering for a while. `late` is a stricter mark than `within_hour`: a row at that price can say over 60 minutes. `GET /api/tx/{txid}/progress` says how often such times were right and where they are weakest.

        For the moment between a new block and the mempool following it, the answer is a 503 with the code `state_updating`: ask again a second later. It is the same until a server just started has its first mempool.

        Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.

        Endpoint: `GET /api/fees/now`"""
        return self.get_json('/api/fees/now')

    def get_usual_fees(self) -> UsualFees:
        """Usual fees by hour and day.

        When it has usually been cheaper to pay for a place in a block, by hour of the day and for Sunday against the other days, in UTC. Each figure is the median, over the blocks found then in the last 8 weeks of whole days, of the low end of what a block took (`tx_effective_fee_rate_low_estimate`, in sat/vB); it changes once a day. The figures rank the hours and aren't rates to pay: of the payments waiting at a block's low end or up to 10% over it, only about 60% were in that block. `GET /api/fees/now` says what to pay now. Usually cheaper, never a promise: on the blocks since 2017, waiting from the afternoon (15:00 to 19:00) for the usually cheapest hour cost 37% less in all, though about one in four who waited paid more, and waiting from the night saved little. The other days are one figure because no order among them has held.

        Endpoint: `GET /api/fees/usual`"""
        return self.get_json('/api/fees/usual')

    def get_mempool(self) -> MempoolInfo:
        """Mempool statistics.

        Current mempool backlog: transaction count, total virtual size, total fees, and fee histogram.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool)*

        Endpoint: `GET /api/mempool`"""
        return self.get_json('/api/mempool')

    def get_mempool_txids(self) -> List[Txid]:
        """Mempool transaction IDs.

        The IDs of all the transactions in the mempool, waiting to be mined.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-transaction-ids)*

        Endpoint: `GET /api/mempool/txids`"""
        return self.get_json('/api/mempool/txids')

    def get_mempool_recent(self) -> List[MempoolTxSummary]:
        """Recent mempool transactions.

        The last 10 transactions to enter the mempool. Each `value` is the sum of the inputs (outputs plus `fee`).

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-recent)*

        Endpoint: `GET /api/mempool/recent`"""
        return self.get_json('/api/mempool/recent')

    def get_replacements(self) -> List[ReplacementNode]:
        """Recent RBF replacements.

        The latest transactions replaced, while waiting to be mined, by a version paying more (RBF, replace-by-fee), up to 25. Each comes as the tree of its versions, in the shape of `replacements` in `GET /api/v1/tx/{txid}/rbf`.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-replacements)*

        Endpoint: `GET /api/v1/replacements`"""
        return self.get_json('/api/v1/replacements')

    def get_fullrbf_replacements(self) -> List[ReplacementNode]:
        """Recent full-RBF replacements.

        The latest replacements (RBF, replace-by-fee) of a transaction that hadn't signalled it could be replaced, up to 25. They are the trees of `GET /api/v1/replacements` where at least one replaced version hadn't (full RBF), in the same shape.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-fullrbf-replacements)*

        Endpoint: `GET /api/v1/fullrbf/replacements`"""
        return self.get_json('/api/v1/fullrbf/replacements')

    def get_mempool_block(self, index: MempoolBlockIndex) -> MempoolBlockContent:
        """Projected mempool block.

        One of the next blocks as projected from the mempool, with its statistics and its transactions in block order. Each transaction is in esplora's light shape as `GET /api/mempool/recent` lists them (`txid`, `fee`, `vsize`, `value`, here the sum of the outputs: the whole body is at `GET /api/tx/{txid}`), with `value_returned` beside: the part of `value` that goes back to an address the transaction was spent from, so most likely change, or somebody paying themselves. Change sent to a fresh address can't be told apart and counts as sent. `value_returned` is left out while an output the transaction spends isn't known yet. `index` is the block's position in `GET /api/v1/fees/mempool-blocks`: 0 is the next block, packed by Bitview as the rest are. The last one answers 404 while it holds more than a block (what's left of a busy mempool: only its stats are served), as does a block past the projection. The returned `hash` is an opaque content token: poll `GET /api/mempool-blocks/{index}/diff/{since}` with it as `since` to follow changes instead of refetching the block.

        Endpoint: `GET /api/mempool-blocks/{index}`"""
        return self.get_json(f'/api/mempool-blocks/{_segment(index)}')

    def get_mempool_block_diff(self, index: MempoolBlockIndex, since: MempoolBlockHash) -> MempoolBlockDiff:
        """Projected mempool block changes.

        What changed in one of the next blocks projected from the mempool since the copy you hold, whose `hash` you pass as `since`. `order` is the new block in order: each entry is either `[start, count]`, the client's transactions `start..start + count` kept in order, or a transaction in the same light shape as the block's, to place there, replacing what was known of its txid. Walk `order` once to rebuild, replace the cached `stats` with the response's, and evict what was cached for the txids in `removed`. Use the response `hash` as the next `since`; with `If-None-Match` an unchanged block answers 304. A `since` this server doesn't hold (aged out, another server's, or from before a restart) is answered from no copy, with `since` `"0"`: every entry is new and `removed` is empty, so replace the copy and drop what was cached for txids not in `order`. If the block's answer had a `bitview-origin` header, several servers share this address: ask for the changes at the URL it names, the server that holds your copy.

        Endpoint: `GET /api/mempool-blocks/{index}/diff/{since}`"""
        return self.get_json(f'/api/mempool-blocks/{_segment(index)}/diff/{_segment(since)}')

    def get_mempool_queue(self) -> List[MempoolQueueStep]:
        """Payments in the next seven blocks and who signed them.

        Every payment waiting in the next seven blocks, block by block, and everybody who signed one, as a list of one step from nothing: `GET /api/mempool/queue/diff/{since}` then gives the steps after it, a new one every 5 seconds, so ask for this once and follow. A payment is known by its number, not its ID: `GET /api/mempool/queue/{version}/{payment}` turns one into the other. A person is a key that signed: one in the script, or handed in beside it, for which a signature in the payment holds. Of a 2-of-3 those are the two who signed. The first who signs for a script's address (`3…` or a long `bc1q…`) is that address instead: so two keys can be one person, and one key several. No key or address is told, only what a picture of somebody needs: the last two bytes of what the key's own address carries, or that script's, how old the address is that they signed for, and how many coins it still holds. A payment is told once that was looked up for everybody who signed it: at once nearly always, and some steps later after a start with a very full mempool. The same two bytes are the same key or address, or chance, never proof of the same person. One to two megabytes, a tenth of it or less where a proxy compresses it.

        Endpoint: `GET /api/mempool/queue`"""
        return self.get_json('/api/mempool/queue')

    def get_mempool_queue_diff(self, since: str) -> List[MempoolQueueStep]:
        """Changes to the payments in the next seven blocks.

        Every step after the one you hold, oldest first; pass its `to` as `since`. An empty list if there is none yet, with `304` for `If-None-Match`. There is a new one every 5 seconds, if anything changed. On mainnet something always does: no step for more than 30 seconds means that this server has lost its node or is behind the chain, and what you hold grows old. The last 60 are kept: for an older `since`, another server's or one from before a restart, the answer is the one step of `GET /api/mempool/queue`, which has no `from` and replaces all you hold. After each step compare its `sum` with yours: if they differ, ask for the whole again. `behind` as `since` gives all who wait behind the seventh block, those that look alike in one pile, as one step from nothing whose `to` begins with `behind`: go on with that. What follows `behind-` is the `to` of the queue at the same moment. Some of the queue's steps have none there, more of them the more wait. If the answer had a `bitview-origin` header, several servers share this address: go on at the URL it names, as numbers and versions are one server's own.

        Endpoint: `GET /api/mempool/queue/diff/{since}`"""
        return self.get_json(f'/api/mempool/queue/diff/{_segment(since)}')

    def get_mempool_queue_payment(self, version: str, payment: NumberOrTxid) -> MempoolQueuePayment:
        """Payment by its number in the queue, or its ID.

        A payment of the queue by its `number` in the version you hold (the `to` of your last step), or by its transaction ID: both, to turn one into the other. Of a pile behind the seventh block only the one that came first is known. `404` if that version has no such payment, and once three newer ones are out: take the steps since, then ask with the number it has now. The version just before a step with `found` is answered until two more such steps are out after that one, as a payment that left with a block has no newer number.

        Endpoint: `GET /api/mempool/queue/{version}/{payment}`"""
        return self.get_json(f'/api/mempool/queue/{_segment(version)}/{_segment(payment)}')

    def get_block_template(self) -> BlockTemplate:
        """Next block template.

        A template for the next block, ready for a miner to complete (BIP 22), built by Bitview from the mempool. Its transactions are projected block 0's in its order, as `GET /api/mempool-blocks/0` serves them, every parent before its children. It holds `version`, `previousblockhash`, `transactions` (each with `data`, `txid`, `hash`, `depends`, `fee`, `sigops`, `weight`), `coinbasevalue` (the subsidy plus the transactions' fees), `target`, `bits`, `curtime`, `mintime` (the tip's median time past plus one, raised by BIP 94 and BIP 54 at a retarget's edges, as Bitcoin Core computes it), `height`, `default_witness_commitment` and the rest, the format pools and mining software read. A complete block once a miner adds a coinbase paying `coinbasevalue` and carrying `default_witness_commitment`. Built once per projection of block 0 and dated as the request arrives (`curtime`), always on the current tip: `503` for the moment after a new block, until block 0 is projected on it. Bitcoin Core doesn't validate it first: check it as any template from a third party. Only on mainnet and regtest: 404 elsewhere.

        *[BIP 22](https://github.com/bitcoin/bips/blob/master/bip-0022.mediawiki)*

        Endpoint: `GET /api/block-template`"""
        return self.get_json('/api/block-template')

    def get_txid_by_index(self, index: TxIndex) -> Txid:
        """Txid by index.

        The ID of the transaction at a position in the whole chain's order (0 is the first ever), as plain text.

        Endpoint: `GET /api/tx-index/{index}`"""
        return self.get_text(f'/api/tx-index/{_segment(index)}')

    def get_kind_txs(self, kind: str, *, start: Optional[int] = None, end: Optional[int] = None) -> KindTxs:
        """Transactions of a kind.

        The confirmed transactions of one kind, such as `coinjoin` or `inscription`, in full, up to 25 at a time. They are numbered from the oldest: `start` to `end` as in a series, the latest 25 without them. A kind is any the series both flag on each transaction (`has_{kind}` or `is_{kind}`, by `tx_index`) and count (`{kind}_tx_count_cumulative`, by `height`), such as `post_quantum_script`, `p2pk`, `inscription` or `coinjoin`; an unknown one answers 404, with a message that lists every kind. That count is also each block's place in the list: a block's transactions are numbered from the count through the block before it to its own.

        Endpoint: `GET /api/txs/kind/{kind}`"""
        params: List[Tuple[str, Any]] = []
        if start is not None: params.append(('start', start))
        if end is not None: params.append(('end', end))
        query = urlencode(params)
        path = f'/api/txs/kind/{_segment(kind)}{"?" + query if query else ""}'
        return self.get_json(path)

    def get_cpfp(self, txid: Txid) -> Cpfp:
        """CPFP info.

        A transaction's ancestors and descendants, waiting with it or mined in its block, and the effective fee rate they give it (CPFP, child pays for parent: a child paying more lifts its parent). A mempool transaction answers its live package; a confirmed one its package among its block's transactions; an unknown transaction, or a confirmed one without relatives in its block, `{"ancestors":[]}`.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-children-pay-for-parent)*

        Endpoint: `GET /api/v1/cpfp/{txid}`"""
        return self.get_json(f'/api/v1/cpfp/{_segment(txid)}')

    def get_tx_rbf(self, txid: Txid) -> RbfResponse:
        """RBF replacement history.

        The versions of a transaction that replaced one another before confirming (RBF, replace-by-fee), as a tree. Both `replacements` and `replaces` are null when the server knows of no replacement within the time it keeps them. A history past 63 versions or 4,096 transactions comes cut to its newest part, its root marked `"truncated": true`.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-rbf-history)*

        Endpoint: `GET /api/v1/tx/{txid}/rbf`"""
        return self.get_json(f'/api/v1/tx/{_segment(txid)}/rbf')

    def get_tx(self, txid: Txid) -> Transaction:
        """Transaction information.

        Full details of a transaction by txid: inputs, outputs, fee, size, and confirmation status.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction)*

        Endpoint: `GET /api/tx/{txid}`"""
        return self.get_json(f'/api/tx/{_segment(txid)}')

    def get_tx_hex(self, txid: Txid) -> Hex:
        """Transaction hex.

        The raw transaction, as hex text.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-hex)*

        Endpoint: `GET /api/tx/{txid}/hex`"""
        return self.get_text(f'/api/tx/{_segment(txid)}/hex')

    def get_tx_merkleblock_proof(self, txid: Txid) -> Hex:
        """Transaction merkleblock proof.

        Proof that a transaction is in its block, as a `merkleblock` message in hex (BIP 37).

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-merkleblock-proof)*

        Endpoint: `GET /api/tx/{txid}/merkleblock-proof`"""
        return self.get_text(f'/api/tx/{_segment(txid)}/merkleblock-proof')

    def get_tx_merkle_proof(self, txid: Txid) -> MerkleProof:
        """Transaction merkle proof.

        Proof that a confirmed transaction is in its block: the hashes that link it to the block's merkle root. With them come the block's height and the transaction's position in it.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-merkle-proof)*

        Endpoint: `GET /api/tx/{txid}/merkle-proof`"""
        return self.get_json(f'/api/tx/{_segment(txid)}/merkle-proof')

    def get_tx_outspend(self, txid: Txid, vout: Vout) -> TxOutspend:
        """Output spend status.

        Whether one output of a transaction has been spent and, if so, by which transaction. An output no known transaction holds is unspent.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspend)*

        Endpoint: `GET /api/tx/{txid}/outspend/{vout}`"""
        return self.get_json(f'/api/tx/{_segment(txid)}/outspend/{_segment(vout)}')

    def get_tx_outspends(self, txid: Txid) -> List[TxOutspend]:
        """All output spend statuses.

        Whether each of a transaction's outputs has been spent and, if so, by which transaction, in output order.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspends)*

        Endpoint: `GET /api/tx/{txid}/outspends`"""
        return self.get_json(f'/api/tx/{_segment(txid)}/outspends')

    def get_transaction_progress(self, txid: Txid) -> TxProgress:
        """Where a payment stands.

        Whether a payment waits, is in a block, was replaced or was dropped, and what that means for it: its place in the line, when it should be in a block, what a new version of it would have to pay, the block it is in, or what replaced it.

        `minutes` is a range first, `early` to `late`, then the `likely` time. It is given for the next three blocks only (`position.block` 0 to 2): further back there is just the place. Of 21,000 payments first seen from 4 to 17 December 2026, 78% were given a time, and 88% of those were in a block within it; most of the rest came later or never. The other 22% stood further back, or their range was over 6 hours wide. Asked while they wait, the times hold less often: of all that waited in the next three blocks at any hour from 4 to 16 December 2026, however long already, 61% were given a time, and 79% of those were in a block within it. A payment that ten blocks have passed over, taking others as cheap or cheaper, is given none: a time told then was wrong more often than right. It can still be mined. The times are weakest for payments under 0.21 sat/vB that stand in the second or third block: 76% of those were in a block within theirs. Those days held no jam. None is given either until the server has followed the mempool for an hour.

        `fee` and the amounts in `bump` are whole fees in sats, not rates: over `vsize` they are sat/vB. Only whoever sent the payment can make a new version.

        The chain comes first: a payment replaced in the mempool but mined after all is `mined`. One this server hasn't seen yet, or no longer remembers, is `unknown`: it remembers a payment for an hour after it left the mempool, and a replaced one for a day after its last version did.

        Endpoint: `GET /api/tx/{txid}/progress`"""
        return self.get_json(f'/api/tx/{_segment(txid)}/progress')

    def get_txs_outspends(self, *, txids: str) -> List[List[TxOutspend]]:
        """Output spend statuses of several transactions.

        Whether each output of up to 50 transactions has been spent and, if so, by which transaction: one array per transaction, in the order asked, each as `GET /api/tx/{txid}/outspends` answers it. A transaction not found, or a value that isn't a transaction ID, gets an empty array. Together they may have 50000 outputs.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspends)*

        Endpoint: `GET /api/txs/outspends`"""
        params: List[Tuple[str, Any]] = []
        params.append(('txids', txids))
        query = urlencode(params)
        path = f'/api/txs/outspends{"?" + query if query else ""}'
        return self.get_json(path)

    def get_tx_raw(self, txid: Txid) -> bytes:
        """Transaction raw.

        The raw transaction, as binary data.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-raw)*

        Endpoint: `GET /api/tx/{txid}/raw`"""
        return self.get(f'/api/tx/{_segment(txid)}/raw')

    def get_tx_status(self, txid: Txid) -> TxStatus:
        """Transaction status.

        Whether a transaction is confirmed and, if so, its block's height, hash and time. A transaction not in the chain, pending or unknown, is `{"confirmed":false}`.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-status)*

        Endpoint: `GET /api/tx/{txid}/status`"""
        return self.get_json(f'/api/tx/{_segment(txid)}/status')

    def get_transaction_times(self, *, txids: List[Txid]) -> List[Timestamp]:
        """Transaction first-seen times.

        When each of the given transactions was first seen in the mempool, as UNIX times in seconds, in the order asked. Known for those in the mempool and those that recently left it other than by replacement (mined ones included); 0 otherwise.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-times)*

        Endpoint: `GET /api/v1/transaction-times`"""
        params: List[Tuple[str, Any]] = []
        for _v in txids: params.append(('txId[]', _v))
        query = urlencode(params)
        path = f'/api/v1/transaction-times{"?" + query if query else ""}'
        return self.get_json(path)

    def post_tx(self, body: str) -> Txid:
        """Broadcast transaction.

        Sends a signed transaction to the Bitcoin network, through the server's node, and answers its ID as plain text. The body is the raw transaction as hexadecimal text (at most 800000 request bytes, including whitespace: a standard transaction's largest size). No responses are cached. Cancellation or a transport error after dispatch may leave the submission outcome unknown; do not automatically retry.

        *[Mempool.space docs](https://mempool.space/docs/api/rest#post-transaction)*

        Endpoint: `POST /api/tx`"""
        return self.post_text('/api/tx', body, 'text/plain; charset=utf-8')

    def get_oldest_coins(self) -> OldestCoins:
        """The oldest coin that moved each day.

        For every UTC day since 1 January 2009, the oldest coin that moved: the block it moved in, the block it had last moved in and when, how much it held, and how much of that had never moved since it was mined (all or nothing). A coin is a transaction output, and the oldest is the one created first. Entries line up with the series at `day1`; the last is today's so far, and the `Bitview-Height` header is the last block read. The largest gap between the two blocks is, to within a day, the longest any coin was ever still. How much moved each day by age is in the `age_*_transfer_volume` series.

        Endpoint: `GET /api/old-coins/days`"""
        return self.get_json('/api/old-coins/days')

    def get_old_coins_latest(self, age: str) -> OldCoins:
        """Old coins that moved lately.

        The coins that moved in the past 24 hours (the blocks the `_24h` series cover) after staying still for at least an age. The layout is that of `GET /api/old-coins/{age}/{date}`.

        Endpoint: `GET /api/old-coins/{age}`"""
        return self.get_json(f'/api/old-coins/{_segment(age)}')

    def get_old_coins(self, age: str, date: Date) -> OldCoins:
        """Old coins that moved on a day.

        The coins that moved on a UTC day after staying still for at least an age, such as 10 years, by the block each had last moved in. An entry is the coins that had come in with one block and moved that day, in whichever payments; `origins` counts them. `longest` has the 100 oldest, oldest first; when `origins` is more, the rest are left out. `largest_by_month` has the largest of each month they had last moved in, oldest month first. `value` and `coins` are the totals of every entry, listed or not, and equal the sums of the day's `age_*` series from that age up.

        Each entry says how much of it had never moved since it was mined (the block's coinbase), and what it was worth in US dollars then and on moving (null before the first price). A coin is a transaction output. One made and spent on the same day counts if it was still for the age asked, at `0` even within one block; bitcoin that moves twice counts each time.

        The ages are `0`, `1h`, `1d`, `1w`, `1m`, `2m`, `3m`, `4m`, `5m`, `6m`, `9m`, `1y`, `18m`, `2y`, `3y`, `4y`, `5y`, `6y`, `7y`, `8y`, `10y`, `12y`, `15y`, in years of 365 days. Days and ages are on the running maximum of block times, as in the series, since a block can be dated before the one it follows; `last_moved_time` is the block's own date. For a day not over, `last` is the latest block. The chain shows that coins moved, not who moved them or why, nor that they were sold. 404 for a day without a block yet.

        Endpoint: `GET /api/old-coins/{age}/{date}`"""
        return self.get_json(f'/api/old-coins/{_segment(age)}/{_segment(date)}')

    def get_day_txs(self, date: Date) -> DayTxs:
        """A day's transactions.

        What a UTC day's transactions were for and what they sent at most: totals of four kinds (tokens, inscriptions, other `OP_RETURN` data, plain ones), an even sample of up to 4,000, and the 150 whose `sent_least` is largest, each with the others of them it spends from. `sent` is an upper limit: all that didn't go back to an address the transaction spent from, so change to a new address counts too, as the chain doesn't tell it from a payment. It can be most of the figure. Only where several people spend in one transaction can it be too low: what comes back to any address spent from is left out, also when another of them paid it. `sent_least` is a careful low figure: if at most a hundredth of what addresses received came back and two or more others got something, the largest share is left out too, as it may be the sender's change. It isn't a guarantee, as the chain doesn't say who owns an address. `all_to_one_address` marks those that sent everything to one address: the sender may be moving their own.

        Days are on the running maximum of block times, as in the series by day, so a block's own `time` can fall in the day before, or be earlier than the block before it. A closed day always gives the same rows; while a day isn't over, `last` is the latest block and the sample changes with each one. Coinbases are left out. Each kind is counted after the ones before it, so `inscription` and `op_return` can be below `inscription_tx_count` and `op_return_tx_count`, which counts coinbases too, while `plain` equals `plain_tx_count` over the day. Planned for January 2027: the kind `inscription` splits into `inscription_token` (an inscription that is text with the keys `p` and `tick`, as BRC-20's are) and `inscription_other`, and `inscription` goes away. 404 for a day without a block yet.

        Endpoint: `GET /api/txs/day/{date}`"""
        return self.get_json(f'/api/txs/day/{_segment(date)}')

    def get_utxo_set_latest(self, *, index: Optional[Index] = None) -> UtxoSet:
        """Latest UTXO set.

        What is still unspent of each block's outputs (the UTXO set), how many and how much bitcoin, as of the latest block. The layout is that of `GET /api/utxo-set/{point}`. `?index=day1` gives it by the UTC day the coins last moved, each day named in `origins.date`, about 200 KB instead of 12.6 MB.

        Endpoint: `GET /api/utxo-set`"""
        params: List[Tuple[str, Any]] = []
        if index is not None: params.append(('index', index))
        query = urlencode(params)
        path = f'/api/utxo-set{"?" + query if query else ""}'
        return self.get_json(path)

    def get_utxo_set(self, point: HeightOrDate, *, index: Optional[Index] = None) -> UtxoSet:
        """UTXO set at block height or date.

        What was still unspent of each block's outputs (the UTXO set), how many and how much bitcoin, after a given block or day. The point is a block (`840000`) or a UTC day (`YYYY-MM-DD`), read after its last published block. Returns `{ height, hash, date, count, supply, origins }`; entry `i` of `origins.count` and `origins.supply` (BTC) is what remains unspent of block `i`'s outputs: about 12.6 MB. With `index`, entry `i` is what remains of the outputs created in period `i` instead, 0 for a period without any, and entry `i` of `origins.date` is that period's first day (UTC): at `day1` (about 200 KB), 1 January 2009 first, two days before the first block, and last the point's own day so far. Epochs are numbered from 0 and have no `date`, nor do periods shorter than a day, counted from 1 January 2009, 00:00 UTC. Two dates at the same `index` show what a rise or fall is made of: between 22 December 2024 and 23 December 2026 the set fell from 188.0 to 161.0 million outputs. At `year1`, those made in 2023 and 2024 fell by 63.2 million, those of earlier years by 8.1 million, and 44.3 million made in 2025 and 2026 are still there.

        Endpoint: `GET /api/utxo-set/{point}`"""
        params: List[Tuple[str, Any]] = []
        if index is not None: params.append(('index', index))
        query = urlencode(params)
        path = f'/api/utxo-set/{_segment(point)}{"?" + query if query else ""}'
        return self.get_json(path)

    def get_utxo_set_diff(self, point: HeightOrDate) -> UtxoSetDiff:
        """UTXO set changes of a block or date.

        The outputs a block or a UTC day created and spent: what it changed in the UTXO set, the outputs still unspent. The point is a block (`840000`) or a day's published blocks (`YYYY-MM-DD`). Returns `{ first, last, hash, date, created, spent }`: `created` has one row per block, `spent` one row per creation height, each as columnar `height`, `count` and `supply` (BTC). The set after block `first - 1` plus `created` minus `spent` is the set after block `last`.

        Endpoint: `GET /api/utxo-set/{point}/diff`"""
        return self.get_json(f'/api/utxo-set/{_segment(point)}/diff')

    def get_utxo_set_flows(self, point: HeightOrDate) -> UtxoSetFlows:
        """Where the coins of a block or date went, by type.

        Which types of output (such as Taproot) the spent coins came from and which they went to, the same type included, for a block (`840000`) or a UTC day (`YYYY-MM-DD`), in BTC. Do coins leave Taproot, and for what? What went back to an address it was spent from is apart, in `returned`, and is often most of the money. Change sent to a new address can't be told from a payment, so it counts in `to`. Fees have a line of their own, and `coinbase` is what miners were paid.

        A payment of several types of input doesn't say which of them paid which output: what each gives is shared among all it pays, in proportion. A type's `spent` is its `*_transfer_volume`. Its `*_output_value` is its own `returned`, plus every type's `to` for it, plus `coinbase` for it (`op_return_value` for `op_return`). A closed day always gives the same answer; the last day is its blocks so far.

        Endpoint: `GET /api/utxo-set/{point}/flows`"""
        return self.get_json(f'/api/utxo-set/{_segment(point)}/flows')

    def get_coins(self, *, where: str, at: Optional[HeightOrDate] = None) -> Coins:
        """Coins that match a rule.

        How much bitcoin matches a rule of your own, by when it last moved and the price then, at any block or day. A rule compares, for each coin still unspent, `age` (days since the coin last moved), `paid` (the dollar price of a bitcoin when it last moved), `price` (the dollar price at the block asked about), `block` (the height it last moved at). `age >= 210 and paid > 2 * price` is the coins that haven't moved for 210 days and are worth less than half of what was paid. In profit is `paid < price`, in loss `paid > price`, every coin `age >= 0`. `paid` is 0 for coins that last moved before the first price, 16 August 2010. It is a formula as `GET /api/series/compute` takes: numbers, `+ - * / ^`, comparisons `< > <= >= == !=`, `and`, `or`, parentheses, `abs`, `log`, `log10`, `sqrt`, `exp`, `min(a, b)`, `max(a, b)` and `mod(a, b)`. Returns the rule and the block with the matching BTC, its share of all bitcoin, the average price paid, its cost, worth and profit in dollars, the number of outputs, and `undecided_btc`: the BTC the rule has no answer for, such as where it divides by a price of 0, in none of the sums. For a share of a group, ask twice and divide. To see how much of an old group has moved since, ask for the same blocks at two dates: `block <= 209581` is the bitcoin that had lain still for five years on 25 November 2017, 2,807,015 BTC `at=2017-11-25` and 2,373,382 `at=2026-12-23`, so 433,634 (15.4%) moved in between. Moving proves a coin wasn't lost; lying still proves nothing. A rule takes 1000 bytes, 10 levels of nesting and a cost of 32 a coin, where each number, field and operation costs 1 except ^ 16, mod 5, exp 8, log 6, log10 6, sma 4, median 4.

        Endpoint: `GET /api/coins`"""
        params: List[Tuple[str, Any]] = []
        params.append(('where', where))
        if at is not None: params.append(('at', at))
        query = urlencode(params)
        path = f'/api/coins{"?" + query if query else ""}'
        return self.get_json(path)

    def get_blindbit_info(self) -> BlindbitInfo:
        """Server info.

        What this silent payments server covers: its network, its last indexed block and the kinds of tweaks it serves. The kinds are the full index and cut-through (without fully spent transactions), both taking a dust limit.

        Endpoint: `GET /blindbit/mainnet/info`"""
        return self.get_json('/blindbit/mainnet/info')

    def get_blindbit_block_height(self) -> BlindbitBlockHeight:
        """Last indexed block.

        The height of the last indexed block.

        Endpoint: `GET /blindbit/mainnet/block-height`"""
        return self.get_json('/blindbit/mainnet/block-height')

    def get_blindbit_block_hash(self, height: Height) -> BlindbitBlockHash:
        """Block hash.

        The hash of the block at a height.

        Endpoint: `GET /blindbit/mainnet/block-hash/{height}`"""
        return self.get_json(f'/blindbit/mainnet/block-hash/{_segment(height)}')

    def get_blindbit_tweak_index(self, height: Height, *, dustLimit: Optional[int] = None) -> List[Tweak]:
        """Tweak index.

        What a light wallet needs to find silent payments in a block: one public value (a tweak) for each transaction that could hold one. Those are the block's eligible transactions with a Taproot output of at least `dustLimit` sats; tweaks are compressed points in hex, in block order. A light wallet multiplies each by its scan key and tests the resulting output keys against the block's new outputs (`GET /blindbit/mainnet/filter/{kind}/{height}`, kind `new-utxos`). `dustLimit` is optional and takes any value, as BlindBit takes it (0 when left out), but transactions whose Taproot outputs all hold less than 600 sats aren't held, so any limit below 600 answers as 600.

        Endpoint: `GET /blindbit/mainnet/tweak-index/{height}`"""
        params: List[Tuple[str, Any]] = []
        if dustLimit is not None: params.append(('dustLimit', dustLimit))
        query = urlencode(params)
        path = f'/blindbit/mainnet/tweak-index/{_segment(height)}{"?" + query if query else ""}'
        return self.get_json(path)

    def get_blindbit_tweaks(self, height: Height, *, dustLimit: Optional[int] = None) -> List[Tweak]:
        """Cut-through tweaks.

        The tweaks of a block's transactions that may still hold an unspent silent payment, leaving out the fully spent ones. They are those of `GET /blindbit/mainnet/tweak-index/{height}` whose transaction still has an unspent Taproot output of at least `dustLimit` sats, as of the last indexed block: what a wallet restoring its balance alone scans. The wallet's limit applies to unspent outputs even below 600 sats.

        Endpoint: `GET /blindbit/mainnet/tweaks/{height}`"""
        params: List[Tuple[str, Any]] = []
        if dustLimit is not None: params.append(('dustLimit', dustLimit))
        query = urlencode(params)
        path = f'/blindbit/mainnet/tweaks/{_segment(height)}{"?" + query if query else ""}'
        return self.get_json(path)

    def get_blindbit_filter(self, kind: BlindbitFilterKind, height: Height) -> BlindbitFilter:
        """Block filter.

        A compact filter that tells a wallet whether a block may pay to or spend one of the wallet's own Taproot outputs, without downloading the block. It is a BIP158 Golomb-coded set (P = 19, M = 784,931, keyed by the block hash) of the block's new Taproot output keys (`new-utxos`, the x-only keys) or of its spends of Taproot outputs (`spent`, hashed as in `GET /blindbit/mainnet/spent-index/{height}`). Repeated elements count once, as in BIP158 (BlindBit repeats them), which leaves every membership test's answer the same.

        Endpoint: `GET /blindbit/mainnet/filter/{kind}/{height}`"""
        return self.get_json(f'/blindbit/mainnet/filter/{_segment(kind)}/{_segment(height)}')

    def get_blindbit_spent_index(self, height: Height) -> BlindbitSpentIndex:
        """Spent index.

        Short hashes of the Taproot outputs a block spends, so a wallet can tell whether any was its own. Each is the first 8 bytes of `sha256(txid ‖ vout ‖ block hash)` in hex (the txid and this block's hash in internal byte order, the vout little-endian): a wallet hashes its own outpoints to find which this block spends. Always an object, even when empty (BlindBit then answers `[]`, which spdk can't read).

        Endpoint: `GET /blindbit/mainnet/spent-index/{height}`"""
        return self.get_json(f'/blindbit/mainnet/spent-index/{_segment(height)}')

    def get_blindbit_utxos(self, height: Height) -> List[BlindbitUtxo]:
        """Taproot outputs.

        The Taproot outputs of a block's transactions that could hold a silent payment, each marked spent or not. The transactions are those `GET /blindbit/mainnet/tweak-index/{height}` lists, in block order; spent is as of the last indexed block. `block_height` and `timestamp` are the block's (BlindBit sends 0 for the height, and for the time of spent outputs). An output whose key isn't a point on the curve is left out: it can't be a payment, and spdk refuses a whole block over one.

        Endpoint: `GET /blindbit/mainnet/utxos/{height}`"""
        return self.get_json(f'/blindbit/mainnet/utxos/{_segment(height)}')

    def post_blindbit_forward_tx(self, body: ForwardTx) -> Txid:
        """Broadcast transaction.

        Sends a signed transaction to the Bitcoin network through the server's node, as `POST /api/tx` does. The body is `{"data": "<hex>"}`, the raw transaction in hex; the answer is its txid as a JSON string. No responses are cached.

        Endpoint: `POST /blindbit/mainnet/forward-tx`"""
        return self.post_json('/blindbit/mainnet/forward-tx', json.dumps(body), 'application/json')

    def get_live_price(self) -> Optional[Dollars]:
        """Live BTC/USD price.

        The current price of one bitcoin in US dollars, as a number alone, derived from the chain's own payments with no exchange data. It comes from the round-dollar amounts among the outputs of the oracle's recent blocks, with the mempool's outputs blended in when available, to the cent: `price` of `GET /api/oracle/live`. Confirmed per-height history is available at `GET /api/series/price/height`. Not found before the oracle's first prices; null on a chain without prices, as off mainnet. It rests on the payments of the last 12 blocks, the newest counting most (the mempool's waiting ones take the oldest block's place), so after a sudden jump it can trail the exchanges by a few percent for 20 minutes or more.

        Endpoint: `GET /api/oracle/price`"""
        return self.get_json('/api/oracle/price')

    def get_oracle_live(self) -> OracleBlock:
        """The oracle now.

        How Bitview's price oracle reads the chain right now: the payments it counts, the prices it considers and the one it picks. It reads as `GET /api/oracle/blocks/{height}` reads a block: with the mempool's outputs blended in as the next block (`mempool` true, `height` the next block's, `outputs` the mempool's), its search from the tip's answer, `price` the live price; without a mempool at the tip, the tip block's own. One snapshot: its parts never from two moments, `hash` the confirmed tip it was read at. Its `price` rests on payments made over several blocks, so after a sudden jump it can trail the exchanges by a few percent for 20 minutes or more. Not found before the oracle's first prices, nor until the chain is past height 508,000.

        Endpoint: `GET /api/oracle/live`"""
        return self.get_json('/api/oracle/live')

    def get_oracle_block(self, height: Height) -> OracleBlock:
        """The oracle at a block.

        How Bitview's price oracle found the price at a confirmed block: the payments it counted, the prices it considered and the one it picked. Blocks after height 508,000 are served. The answer holds what it counted (the smoothed histogram of the payments of the block and the 11 before it, by amount on its log scale; the block's outputs as its filter judged them, each skipped one under the first rule that skips it), where it looked (every candidate bin in its window, 12 below the block before's answer to 11 above, with its score), what it found (the bin it picked and its price) and how well its stencil fits around that answer (every bin within 120 of it, with its score), with the stencil's 19 round-dollar amounts. Bins: 200 a decade, a bin `round(log10(sats) * 200)`; as where $100 lands, a bin is the price `10^(10 - bin / 200)` dollars. A settled block's never changes.

        Endpoint: `GET /api/oracle/blocks/{height}`"""
        return self.get_json(f'/api/oracle/blocks/{_segment(height)}')

    def get_oracle_payments(self, start: Height) -> OraclePayments:
        """The oracle's payments, 144 blocks at a time.

        The payments behind the oracle's prices, for 144 blocks from `start`, counted by the bitcoin price each would imply if it were a round dollar amount. `start` is a multiple of 144 (any other is a bad request) from 508,032 on (earlier ones are out of range). For each block, its payments as the oracle filters them, each read as each of its 19 round-dollar amounts ($1 to $10,000) at its exact amount in sats, counted by the price each reading implies, in buckets a tenth of a bin wide (0.115% of price) over the block's search window: finer than the oracle's bins, the evidence behind its prices. The chunk at the tip holds its blocks so far, `hash` its last block's; a whole, settled chunk never changes.

        Endpoint: `GET /api/oracle/payments/{start}`"""
        return self.get_json(f'/api/oracle/payments/{_segment(start)}')

    def get_openapi(self) -> Any:
        """OpenAPI specification.

        Full OpenAPI 3.1 specification for this API. Build tools from this document.

        Endpoint: `GET /openapi.json`"""
        return self.get_json('/openapi.json')

    def get_api(self) -> Any:
        """Compact API summary.

        Compact custom summary of the OpenAPI specification for LLM reading: types instead of schemas, `returns` instead of responses, no examples; parameters keep their enum, default and bounds. Not valid OpenAPI: build tools from `GET /openapi.json`.

        Endpoint: `GET /api.json`"""
        return self.get_json('/api.json')
