# Custom plugin example

A whole Bitview server with one more series, `near_full_block_streak`: how many blocks in a row, up to
each one, are at least 90% full. Every page and endpoint of `bitviewd` stays, and the series is in the
catalog and `/api/series` like any other.

```bash
cargo run --release -p bitview-custom-plugin-example
curl http://localhost:3110/api/series/near_full_block_streak/height/latest
```

## Before you run it

It needs what [`bitviewd`](../../crates/bitviewd/README.md#requirements) needs, and it is one, so it takes
the same data folder and port. **Give it a data folder of its own** (`--bitviewdir /path/to/folder`) unless
you mean to share:

- Each start deletes the data of plugins the program doesn't have. Run plain `bitviewd` on the same
  folder and this plugin's data goes; this program computes it again.
- If the two were built from versions that store something differently, the one that starts erases that
  data and builds it again. For the indexer that is a full sync.

## What is here

- `src/near_full_blocks.rs` is the plugin: what it stores, what it reads (`Extends`), and how a row is
  computed (`ComputePlugin`).
- `src/main.rs` adds it to the default plugins with `bitview::Extended` and runs the result. It also picks
  the allocator, which libraries leave to the program.

For your own series, change the plugin's id, the stored vectors, `Dependencies` and `compute_state`.
`Extended` computes it after the default plugins, only when the chain moved, and publishes it with them.
Start from `indexer.compute_start()`, as here, and a reorg or a stop halfway needs nothing more from you.
To add a second plugin, extend the `Extended`.

## In a package of your own

Copy this folder next to a clone of Bitview, then:

1. In `Cargo.toml`, point each `path` at the clone and add an empty `[workspace]` table.
2. Copy the clone's `[profile.dev]`, `[profile.regtest]` and `[profile.release]` into it. Cargo ignores the profiles of
   dependencies.
3. Copy `Cargo.lock`, `rust-toolchain.toml` and `.cargo/config.toml` from the clone, for the same versions,
   compiler and processor instructions as the server you compare with. Copy them again when you update the
   clone. The `[alias]` commands work in the clone only: leave them out.

Bitview's own check takes your program too. On a private test chain, it syncs from zero, goes through a reorg and a
restart, and requires each series by block to end at the tip. Whether your numbers are right is yours to check. It needs
[bun](https://bun.sh) and `bitcoind` on your `PATH`:

```bash
cargo build --profile regtest
bun ../bitview/scripts/regtest-gate.mjs target/regtest/bitview-custom-plugin-example
```

The plugin API is experimental: an update can stop your plugin compiling.
