# For agents

Bitview reads a Bitcoin node and serves what it computes: series, blocks, addresses, the mempool. Rust in `crates/`,
plain JavaScript in `website/`.

**Never run Bitview from this repository on a data folder someone keeps** (`~/.bitview` by default), even when nothing is
running on it: a version that stores data differently, or has other plugins, erases what it doesn't recognise and syncs
again. Pass `--bitviewdir` with a folder of your own.

## Read first

- [How it fits together](docs/ARCHITECTURE.md): where to start for what you want, and what is on purpose.
- [Contributing](docs/CONTRIBUTING.md): what a change must bring, adding a series, finding where a number is computed.
- The README of the crate you change.

## Check, narrowest first

```bash
cargo check -p bitview_server       # the crate you changed
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo bindgen                       # after a series, a route or an answer changed; commit what it writes
```

Then [the test chain](docs/CONTRIBUTING.md#the-check-a-change-must-pass), which needs `bitcoind` and bun.

## Rules

- Generated files are never edited by hand: `cargo bindgen` writes them.
- No new outside crate, and no version bump that brings one in, without asking first.
- `pub` is for what another crate uses; what only its own crate uses is private or `pub(crate)`.
- A name or a number that is served stays as it is unless changing it is the task. Then the change says so.
- What a change makes unused goes with it.
- Comments say why. The code says what.
