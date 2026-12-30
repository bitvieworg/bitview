# bitview_mempool

Live Bitcoin mempool state, projected blocks, and fee recommendations.

`audit` records this server's live block expectation. Pin `ReadOnlyMempool::capture_audit` when
the node first reports a new tip; publish the chain update before comparing with the exact
candidate and committing through `AuditStore`. The candidate is the block's indexed rows, with
what the transactions the captured pool lacks spend, read from their bytes. Capture and
comparison use no Bitcoin RPC or template checker. A capture must extend its published anchor
and come from a successful observation at most 15 seconds old. Unchanged successful cycles
refresh that monotonic age; failed cycles do not, and an explicit Core reload revokes
availability.

Audits retain only the four summary numbers and classified difference lists, never whole
templates or matched transactions. The summary and difference share one exit-guarded ingestion;
the first committed observation wins. An audit imported from another server's file is kept beside
this server's own, with its observer's name, and shown for a block that has none of its own. Hash
summaries survive reorgs. Mined differences use block positions, so fresh detail rendering needs a
pin of the requested canonical block. Blocks missed during startup or catch-up are audited only by
import: `AuditStore::import` takes a waiting file, whose format `bitview_query` reads and writes
(`api/audit_file.rs`).

`Mempool` is the single private writer: it polls Bitcoin Core, applies transaction additions
and removals, resolves confirmed prevouts, rebuilds the projection, and publishes one immutable
`ReadOnlyState` per completed observation. Readers hold a `ReadOnlyMempool` handle and load one
publication per query.

## Run the driver

```rust,ignore
let mut mempool = Mempool::new(&rpc_client);
// Optional: the graveyard (RBF trees, removal reasons, first sightings) outlives restarts.
let graveyard = mempool.keep_graveyard(data_dir.join("mempool").join("graveyard"), &exit);
exit.register_cleanup(move || graveyard.save());
let reader = mempool.read_only_clone();
let chain = mempool.chain_waker();

std::thread::spawn(move || mempool.start_with(resolver, published_tip, tip_facts));

// Per query: one publication, kept for the whole read.
let state = reader.load();
let (fees_json, etag) = state.fees_json()?;
let projected_blocks = state.block_stats()?;
```

`start_with` runs one update cycle per second and does not return. `resolver` supplies
confirmed prevouts (Bitview resolves them from its own indexer), and `published_tip` the chain
tip readers pair the pool with: a pool is published only at that tip. `tip_facts` says what the
next block's template needs of a published tip (its height, header and times). A cycle at a tip the chain
hasn't published yet is withheld, and goes out the moment the chain publishes it and calls
`chain.published()` (a cycle starts at once if none was).

`keep_graveyard` reads the graveyard back (each tombstone buried when it was, however long ago,
what a body determines derived from it, a file that doesn't read set aside), and the first
publication removes the file. `middles` beside it (below) stays: each row names its minute, so an
older file is short of the last ones, never wrong. `GraveyardSaver::save` writes the last publication's at shutdown,
the pool with it, once `exit` is closed: a clean restart finds every replacement tree, and a run
that dies without saving leaves an empty graveyard, never an old one.

A payment is given no landing time until the pool has been followed for an hour with no gap over 5
minutes: the pace of arrivals counts those already mined. A clean restart shorter than that is no
gap; a crash starts the hour again. So does a node that comes back without its pool, and none is
given once it hasn't answered for 5 minutes.

`tick` drives one cycle manually, published at the node's tip; it resolves confirmed prevouts
from the node's UTXO set (`gettxout`, the mempool's spends not counted), so no `txindex` is
needed.

Failed polls leave the last publication in place. A cycle takes one listing and fetches missing
entries and bodies in batches of 2,000. The next cycle reuses completed pairs still on its listing.
A cycle that newly misses a listed transaction's pair publishes nothing, so a replacement chain
caught mid-fetch settles on the next listing, but never two cycles in a row: otherwise a cycle
publishes without its misses and their descendants, which enter once paired, and one missed in two
cycles in a row is logged once. Under steady churn (a new miss every cycle) publication goes out
every other cycle, and a transaction a chain replaced on a cycle right after a hold, buried then,
stays vanished.
Unread blocks are retried before fetching bodies, ten cycles at most: what the unread blocks
mined then reads vanished.

Restored pending records are trusted while Core still lists their txids. A same-txid witness swap
during downtime is accepted without refreshing the restored body.

## The record of each minute

`ReadOnlyMempool::keep_minutes`, run on a thread of its own, writes the pool's totals down once a minute:
how many wait, what came in, the fees, the rate in the middle of the next block and how much waits at each
level of rates. `src/minutes.rs` says the files' layout.

## Read API

On a loaded `ReadOnlyState`:

- `info_json`, `txids_json`/`txids_hash`, `recent_json` and `transaction_times_with_hash` need a
  completed pool observation and return `StateUpdating` before the first one.
- `fees_json`, `precise_fees`/`precise_fees_json`, `fee_estimates_json`, `block_stats` and
  `mempool_blocks_json` expose recommendations and projected-block statistics. They say what to pay
  now, so they return `StateUpdating` before the first projection and once the node has given no pool
  for five minutes. The bodies are serialized once per projection, with their hash, but
  `fee_estimates_json`'s, made at each call.
- `mempool_block_source` captures a projected block with its transactions in block order (block
  0's packed as the others are); `resolve_mempool_block_diff` captures a block's
  changes since a recent hash of it. Both build serializable views over the shared bodies,
  without copying them. Every projected block is served but a last one holding more than a block
  (what's left of a busy mempool, mempool.space's catch-all): that one has only its statistics.
- `transaction` and the outspend reads take the caller's full chain-tip hash and require
  a publication at that tip. `transaction` shares an immutable pending body; an input not
  resolved yet has a null prevout (Esplora's form for a coinbase input) until a later
  publication fills it.
- `cpfp_info` reads the publication's own graph, at the caller's tip (`StateUpdating` for a
  transaction whose own inputs are still resolving).
- `standing` says whether a transaction the chain doesn't hold waits, was replaced or left
  (`StateUpdating` for one the reader's newer blocks touch), and `outlook` what a waiting one can
  expect: its place in the order the projected blocks take the pool, when it should be in a block,
  and what a new version of it would have to pay. `rates_now` says the place and the time a payment
  made now would get at each of up to a few dozen fee rates. All are worked out per request.
- `middles` is the rate in the middle of the next block, once a minute for the last four weeks: what a
  price said back then is judged from. It is saved beside the graveyard, in a file of its own.
- `addr_stats`, `addr_pending_utxos`, `addr_txs`, `addr_has_tx` and `is_pending` read through a
  `PendingView`: `view_at(tip)` for a reader at the pool's tip, or `view_behind` for one a few
  blocks past it, or on a chain a reorg left the pool's branch for (past the newest of `ancestry()`
  that chain holds): the pool without what the reader's blocks past that one mined, conflicted, or
  descend from a conflicted one. Past a left branch, `in_limbo` tells what only that branch mined
  and what the pool holds spending from it: in no view, unknown until the pool follows. A transaction folds into the address view as far as it is known: its outputs
  on arrival, each input once its prevout resolves (a pooled parent's once that parent is
  pooled, so never a spend without the output it spends). An address's unspent outputs follow
  the outpoints, known before: while an input resolves, its stats can lag its UTXO list.
- `rbf_for_tx` and `recent_replacements_json` expose replacement relationships at the caller's
  tip. Direct input conflicts form the tree. Descendants evicted with a replaced parent keep their
  removal reason. A tree holds 4,096 transactions at most; a listed one, 163 (the listing holds about what
  one tree may), past which it comes cut (`truncated`). The recent trees are walked once per
  graveyard revision (twice mempool.space's 25, spares for those the caller's chain can't serve yet),
  and the listing, as the caller enriches it, is encoded once per publication and reader tip.

## Projection and fee tiers

Every projected block, block 0 included, comes from one packer. Every dependency component (edges
from each body's inputs as the pool stands at each rebuild) is linearized once, whole, in one order
whichever member a walk starts from (`bitview_cpfp`: optimal up to 64 members); its chunks are the
members' CPFP chunks, whose feerates CPFP serves unrounded and the packer keeps in milli-sat/vB. Blocks are packed ranked by the node's signed modified fees
(`getprioritisedtransactions`): whole chunks by descending feerate, in dependency order, within
Core's default weight and sigop budgets (3,992,000 WU and 79,600 sigops of transactions; a
candidate tested at its actual weight, the block counting actual weight); after every virtual
block, partially consumed components split into their residual components and are linearized
again without consumed members. A chunk that doesn't fit waits for the next block, and so does
each later chunk that depends on it; every other chunk is still tried, to the end of the pool
(Core's block assembler skips the rest of the cluster and stops after 1,000 misses in a row, so
its blocks' tails hold less). Then each chunk that missed, in rank order, takes the place of the
newest chunks taken when they pay less in all than it does and dropping them makes room: feerate
order alone leaves a large chunk's room to smaller ones worth less, and dropping the newest never
strands a child, always taken after its parents. One no block can hold waits for the last. Up to
eight blocks in all, mempool.space's count, the last a catch-all; empty trailing blocks are not
projected.
Priority metadata is observed independently of membership. A failed priority RPC or parse retains
the last valid ranking map with a warning while other data updates; an unsupported method uses
base-fee compatibility. Paid rates and totals always use base fees. Block 0 is also served as the
next block's template (`/api/block-template`, BIP 22), built once per publication and dated per
request (`curtime`). Debug builds ask Core whether each published template, as a request is
served it, makes a valid block (`getblocktemplate` proposal mode) and log one it rejects as an
error; release builds ask Core nothing. Each projected member's fee statistics use the feerate it
was packed at, and every
effective feerate is fee over the sigop-adjusted weight's exact quarter (Core's chunk feerates,
mempool.space's effective ones); a block's `blockVSize` is its weight over 4. Maps keyed by addresses,
txids or outpoints use std's SipHash, keyed per process, so crafted keys cannot collide them.

`PreciseRecommendedFees` ports mempool.space's `getPreciseRecommendedFee` over the first three
projected blocks and Core's live `mempoolminfee`: a partially full final block tapers its tier
toward the minimum fee, and every tier stays at or above `minimum_fee`. `RecommendedFees` ports
its `getRecommendedFee`: the same tiers in whole sat/vB, without the precise variant's priority
offsets.

## Consistency

Each publication pairs one membership observation with the graph built from it. Each poll
brackets its fetch and prevout resolution with best-block hashes; an observation whose tip moved
is not published. Membership (address balances and pages, lookups) and the projection use the
same listing and paired bodies. Core samples the calls in a JSON-RPC batch separately.
