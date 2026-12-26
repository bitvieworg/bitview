# Architecture

Bitview's foundation crates read and follow Bitcoin Core; its application layer
turns that data into a typed plugin graph, queries, HTTP APIs, the website, generated clients, and MCP
tools.

```text
Bitcoin Core blk*.dat, RPC --> bitview_reader, bitview_rpc --> Bitview plugin set --> Query
Bitcoin Core mempool --------> bitview_mempool --------------------------------> Query
Query --> REST server --> Website and clients
MCP clients --> REST server (/mcp)
```

## Where to start

| You want to | Start at |
|---|---|
| Follow a block from the node to a series | `index_inner` in [`bitview_plugin_indexer/src/lib.rs`](../crates/bitview_plugin_indexer/src/lib.rs) stores each block. `compute_dependents` in [`bitview_default/src/compute.rs`](../crates/bitview_default/src/compute.rs) then runs the other plugins |
| Follow a request to its answer | [`bitview_server/src/api`](../crates/bitview_server/src/api), a file or a folder for each family of routes. The method a route calls is in [`bitview_query/src/api`](../crates/bitview_query/src/api), or in `src/series.rs` for series: search for its name. The answer's fields are a type in [`bitview_api`](../crates/bitview_api) |
| Find where a served series is computed | [Contributing](./CONTRIBUTING.md#finding-where-a-number-is-computed) |
| Add a series | [Contributing](./CONTRIBUTING.md#adding-a-series) |
| Write a plugin outside this repository | [`examples/custom_plugin`](../examples/custom_plugin), then [`bitview_plugin`](../crates/bitview_plugin) |
| Follow the mempool | [`bitview_mempool`](../crates/bitview_mempool) |

## Layers

Roughly from the bottom up. No crate depends on itself through another. What each one is for is the `description` in its
`Cargo.toml`.

### Storage

- [`rawdb`](../crates/rawdb) keeps named regions in one memory-mapped file, and [`vecdb`](../crates/vecdb) typed
  columns in them: what a series stores is there, and the rest is computed from it when it's asked for.
- [`statedb`](../crates/statedb) keeps, for each block, how many of the coins it created are still
  unspent.
- [`bitview_store`](../crates/bitview_store) keeps the lookups (transaction ids, addresses) in a key-value store.
- `pco`, `fjall` and `lsm-tree` are forks, cut down to what Bitview uses. `lsm-tree` holds the fork of `byteview` too.

### Bitcoin

- [`bitview_primitives`](../crates/bitview_primitives) holds the values everything else speaks in: heights, amounts,
  prices, transactions, addresses.
- [`bitview_rpc`](../crates/bitview_rpc) asks Bitcoin Core, and [`bitview_reader`](../crates/bitview_reader) reads its
  block files.
- [`bitview_mempool`](../crates/bitview_mempool) follows the mempool and projects the next blocks,
  [`bitview_cpfp`](../crates/bitview_cpfp) works out the fee rate each transaction really gets, counted with its
  unconfirmed parents and children, and
  [`bitview_oracle`](../crates/bitview_oracle) reads the price from the chain's own payments.

### Plugins

- [`bitview_plugin`](../crates/bitview_plugin) is the contract: a plugin's identity, storage, dependencies and compute.
- [`bitview_plugin_indexer`](../crates/bitview_plugin_indexer) is the first plugin. It numbers every block, transaction,
  input, output and address in chain order, and all others read those numbers.
- `bitview_plugin_*` crates each compute one family of series.
- They share [`bitview_vecs`](../crates/bitview_vecs) (the shapes of a series: by period, by window, in dollars),
  [`bitview_compute`](../crates/bitview_compute) (the arithmetic), [`bitview_cohort`](../crates/bitview_cohort) (the
  groups of coins, such as those that haven't moved for 150 days), [`bitview_urpd`](../crates/bitview_urpd) (coins by
  the price they last moved at) and [`bitview_distribution`](../crates/bitview_distribution) (what Age,
  Holders, UTXOs, Addresses and others share: the accounting of coins, and the ways through the chain's history).
- [`bitview_traversable`](../crates/bitview_traversable) turns a plugin's fields into the tree of series, and
  [`bitview_catalog`](../crates/bitview_catalog) is that tree as the API and the clients read it.
- [`bitview_default`](../crates/bitview_default) puts Bitview's own plugins together and orders their compute.

### Answers

- [`bitview_query`](../crates/bitview_query) answers questions from the plugins, the mempool and the node.
- [`bitview_api`](../crates/bitview_api) holds the shapes of those answers.
- [`bitview_server`](../crates/bitview_server) serves them over HTTP: routes, OpenAPI, caching, and MCP at `/mcp`.
  [`bitview_website`](../crates/bitview_website) serves the site.
- [`bitview`](../crates/bitview) runs any set of plugins: settings, start, updates, serving.
  [`bitviewd`](../crates/bitviewd) is that with the default set.

### Beside them

- [`bitview_bindgen`](../crates/bitview_bindgen) writes the clients, the command line and the assistants' guides from the
  series tree and the OpenAPI document. [`bitview_devtools`](../crates/bitview_devtools) is what `cargo bindgen` and
  `cargo api` run.
- [`blk`](../crates/blk) and [`mmpl`](../crates/mmpl) are small tools for block files and the mempool.

## On purpose

- Readers never see half an update: every plugin computes a block, then one commit publishes it for all.
- A plugin names what it reads as Rust types. Nothing is looked up by name at run time.
- A plugin owns what is stored and how it's computed. Combining plugins, the mempool and the node is `bitview_query`'s
  work; routes, caching and encoding are `bitview_server`'s.
- `bitview` names no plugin but the indexer, so it runs a set of yours as it runs ours.
- Every series comes from the chain. Prices do too, except those of the first years, from exchange history.
- Everything below `plugins/` can be computed again from the blocks.

## Data flow

Initial sync and later updates read blocks from `blk*.dat` through `bitview_reader`:
the indexer assigns chain-order indexes, and dependent plugins compute their
datasets in dependency order. Once bootstrap completes, the server starts, the
runtime watches the tip through RPC, and `bitview_mempool` maintains mempool state.

On a reorganization, owned plugin state rolls back to the last valid chain state and
is recomputed forward.

## Storage

`~/.bitview/config.toml` is always read from there. The data directory
(`--bitviewdir`) defaults to `~/.bitview/`, with a chain subfolder on any
network but mainnet:

```text
~/.bitview/config.toml
<data directory>/
|-- logs/
|-- mempool/
`-- plugins/
    |-- indexer/
    |-- mappings/
    |-- blocks/
    |-- inputs/
    |   `-- spends/
    |-- outputs/
    |   `-- creations/
    |-- utxo_set/
    |   `-- snapshots/
    `-- ... one directory per active plugin ID
```

The UTXO set history stores are split by owner: Inputs owns `spends/`, Outputs owns
`creations/`, and UTXO Set owns `snapshots/` and its aggregate metrics. This
keeps every persisted file below the plugin that creates it and lets the runtime
clean up inactive plugin roots.

See the [self-hosting requirements and disk usage](../crates/bitviewd/README.md#requirements).

The active composition owns the complete `plugins/` directory. At startup the
runtime removes entries not claimed by an active plugin ID; use a separate
Bitview data directory when preserving data from another composition.
