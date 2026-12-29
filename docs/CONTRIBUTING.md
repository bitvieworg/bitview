# Contributing

Bug reports, wrong numbers and fixes are all welcome. A security problem goes through [a private report](./SECURITY.md)
instead.

## Build and run

Install [Rust](https://rustup.rs), then:

```bash
git clone --branch next --filter=blob:none https://github.com/bitvieworg/bitview
cd bitview
cargo check --workspace
```

`--filter=blob:none` leaves out old versions of files until you ask for one: a much smaller download.

[How it fits together](./ARCHITECTURE.md) shows what each part does. The check below needs no synced node. To run
Bitview on the real chain, see what it needs in [Run your own](./README.md#run-your-own), then start your copy with
`cargo prod`. Give it a data folder of its own (`cargo prod -- --bitviewdir /path/to/folder`) if you already run
Bitview: a version that stores data differently erases the old data and syncs again.

The site is built into the program, so a changed page shows after a rebuild.

## The check a change must pass

It starts a private Bitcoin test chain, syncs Bitview on it from zero, asks every read route, restarts, and compares the
results with Bitcoin Core's. It needs [bun](https://bun.sh) and `bitcoind` on your `PATH`:

```bash
cargo build --profile regtest -p bitviewd
bun scripts/regtest-gate.mjs target/regtest/bitviewd
```

It ends with `PASS`, or names what failed and keeps the logs. The test chain has no prices, so say how you checked a
change to a price or to anything computed from one.

## What else a change must bring

| If you changed | Also |
|---|---|
| Anything a user can notice | Add a line to [the changelog](./CHANGELOG.md), under Unreleased. A public name of a crate that goes is named there, with what replaces it |
| A series, a route or an answer's fields | Run `cargo bindgen` and commit what it rewrites: the clients, the command line, the assistants' guides. Never edit those files by hand; the lists are `GENERATED_OUTPUTS` and `HAND_WRITTEN` (filled in place) in [`bindgen.rs`](../crates/bitview_devtools/src/bin/bindgen.rs) |
| What Bitview says it is | Edit [`description.rs`](../crates/bitview_catalog/src/description.rs), run `cargo bindgen` and commit what it rewrites: Home, About's heading and the READMEs and manifests among them. About's share card shows the heading: `bun scripts/home.mjs --pictures --only about` |
| What an answer holds | Check [how long it may be cached](../crates/bitview_server/README.md#caching): one declared settled stays in a CDN until the next release. If an assistant's tool gives that answer, update its description in [`designed.rs`](../crates/bitview_server/src/mcp/designed.rs) by hand |
| What a plugin stores, or how it computes it | Raise the version its `import` gives that series, so that old data is computed again. The version in `STORAGE` (`lib.rs`) does it for the whole plugin |

### Adding a series

1. Look for it first: `https://bitview.space/api/series/search?q=price`.
2. Choose the plugin that already reads what you need. Each plugin crate is laid out [the same way](../crates/bitview_plugin/README.md#plugin-layout).
3. Take a shape from [`bitview_vecs`](../crates/bitview_vecs/README.md#layout). What can be read from stored data is computed when it's asked for, and not stored too.
4. A day's or a month's value covers that whole period. Amounts add up. A ratio of two amounts is the period's total over
   its other total, never the mean of its blocks' ratios: `PeriodSums` in `bitview_vecs` gives each total by period. What
   simply holds at a block (a price, a supply, a trailing window) is the value at the period's last block.
5. Say in the field's doc comment what the number is. How blocks make a day is a word
   ([all seven](../crates/bitview_traversable/src/period.rs)): `Total` for amounts that add up, `State` for what holds
   at a block, `Whole` for what is worked out over the whole period, such as a ratio or a median. Most shapes take it in
   their type (`PerBlock<T, State, M>`), and a field without such a shape takes `#[traversable(period = State)]`.
   [The `Traversable` derive](../crates/bitview_traversable_derive/README.md) turns the field into the series and its
   description.
6. Run `cargo bindgen`.
7. If it can be drawn by date, put it in one of Studio's charts (`website/studio/presets.js`). If `chain-statistics.js`
   beside it already works the number out from others, your series takes that formula's place. Then run
   `bun scripts/studio-seo.mjs` with your copy running and synced on the real chain. If you have none, say so in the pull
   request.

### Finding where a number is computed

Most series' names are put together when Bitview starts, so searching the code for one often finds nothing. The
repository has a list to browse:

```bash
grep sopr plugins/bitview/skills/bitview/references/series.md
```

`holders.all.realized` is a place in the tree of series. The first word is the plugin, `bitview_plugin_holders`, and the
others are mostly its fields: search that crate for `sopr`. Endings such as `_24h` and `_delta` come from the shapes in
`bitview_vecs`.

The list is partial: a branch shows its first five series, a family its first member. For the exact place of any series,
run `cargo api`, which needs no node, then `grep '^lth_sopr_24h' snapshots/client-paths.tsv`: the second column is its
place in the tree.

`snapshots/` stays on your computer. With one made before your change, `cargo api -- --check` after it prints which
series and routes you added, moved or removed.

## What makes a change easy to accept

- It starts from `next` and its pull request targets `next`. `main` is what has been released.
- It does one thing, and it's small. Open an issue before a big one.
- It says what was wrong and how you saw it: a request and its answer, a block, a transaction.
- If it's about speed or memory, it gives the numbers before and after, and the machine.
- If it changes a number, it shows the right one from Bitcoin Core for at least one block.
- It removes what it makes unused.

## What to ask about first

- **A new outside crate or package.** Bitview keeps these few, and a change that adds one without asking won't be merged.
- **A new metric, or a new name for one.** Names are kept once released.
- **Data from anywhere but the chain.**

## Where to ask

[Issues](https://github.com/bitvieworg/bitview/issues) for a bug or an idea, [Discord](https://discord.gg/WACpShCB7M)
for a question.
