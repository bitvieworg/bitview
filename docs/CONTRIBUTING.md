# Contributing

Bug reports, wrong numbers and fixes are all welcome. A security problem goes through [a private report](./SECURITY.md)
instead.

## Build and run

Install [Rust](https://rustup.rs), then:

```bash
git clone --branch next https://github.com/bitvieworg/bitview
cd bitview
cargo check --workspace
```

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

If you changed the API or a metric, also run `cargo api` and `cargo bindgen`, and commit the files they rewrite.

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
