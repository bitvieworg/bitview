# statedb

UTXO state aggregated by creation height: `height -> { sats, count }`. This is
not an outpoint database. It stores no prices, cohorts, or derived analytics and
depends on neither vecdb nor another Bitview crate.

Inputs writes grouped `Spends` while resolving input values. Outputs writes
`Creations` while scanning new outputs, excluding unspendable outputs and keeping
historical overwrite corrections separate from actual spends. UTXO Set joins
these two contributions, checks their block hashes, updates the canonical `State`,
and publishes snapshots plus global supply/count. Neither producer rescans outputs.

Height arguments are exclusive prefixes: `reader.state_at(700_001)` returns the
state after block 700,000. Every history starts at genesis.

## Read and update paths

- `Cursor` borrows the consumer's state and reads sequentially in windows bounded
  by 128 blocks and 1 MiB per producer. Each window also holds the previous
  record, and one larger record may exceed the window limit. It reads adjacent index entries and payloads together; readers never copy
  the full producer index.
- `BlockDiff` borrows the block's decoded spend columns. Its cloneable iterators expose actual
  `spent()` rows or all `removed()` rows, including an overwrite correction. No row is copied. The
  view remains valid until the cursor advances again.
- State application trusts rows the producers validated: removals, their recorded
  total and overflow are debug assertions. Framing, I/O and producer-identity errors
  stop a block before it touches the state. Each block must continue the state's
  chain (its spends parent hash equals the state hash, both read in one window), so
  a reader racing a rewind errors instead of applying another chain's rows. Same-block spends follow creation, and
  zero-sat outputs retain their counts.
- Snapshot opening reads identity only. Restores pick snapshots by indexed height before opening
  any, and take the nearest, below or above. The blocks between are summed per origin on two
  threads while the snapshot decompresses, then added to it: applied to one below, taken back from
  one above. The newest state is in memory, and serves like a snapshot; a reader at it borrows it.
- The writer keeps its state between updates. Producer versions, prefix and block hashes decide
  whether it can be reused; a failed update discards it, and the next one restores from the last
  full snapshot.
- `advance` leaves readers with the state of the last publication; `History::publish` hands them
  the new one, once its blocks are published, and leaves the writer a copy to go on in, so that no
  block waits for it. Two states stay in memory.

`History` owns reconstruction and the snapshots. `Reader` exposes one
immutable prefix, `state_at`, `cursor`, `diffs`, and identity checks
for reusable analytical state. `View` opens read-only files for queries: retained
snapshots are only appended and their index replaced by rename, so an open view never sees a
write. The caller keeps producers from rewinding below what it reads. Each plugin owns its complete
`ComputePlugin::compute_state()` update with read-only dependencies.

## Storage

The three stores are opened from their owning plugin roots: Inputs provides
`plugins/inputs/` for `spends/`, Outputs provides `plugins/outputs/` for
`creations/`, and UTXO Set provides `plugins/utxo_set/` for
`snapshots/`. Readers accept these three roots separately.

Each producer owns `data`, `index`, `commit`, and a writer-lock file. The manifest
publishes its version, record count and data end. Unpublished tails are
excluded from reads and discarded by a writer on reopen. A failed modifying
write invalidates that writer until reopen.

Periodic full states use `snapshots/data` plus `snapshots/pages`, like a paged
vector with variable-size pages; the compact page index stores exclusive heights
and offsets and is replaced by rename. Periodic snapshots are permanent (rewinds
discard descendants) and compress dense sats and count columns separately with
PCO. The interval is 1,000 blocks (`SNAPSHOT_INTERVAL`).

The newest state is never written: a start restores it from the last snapshot and the fewer than
`SNAPSHOT_INTERVAL` blocks after it. The files earlier releases kept it in (`tip`, `prev`,
`tips.<n>`) are removed when a writer opens the store.

Periodic snapshots are published as they finish. If a block or callback fails before another
write, the last completed one remains readable and can be reopened. Failures during file
modification invalidate the snapshot writer.

All fixed-width integers are little-endian. The format has **no checksums**:
record framing, bounds and producer identities are checked on read, while replay
arithmetic and state invariants are debug assertions.

| Record | Layout |
| --- | --- |
| Spend | Block hash (32 bytes), total sats/count (two u64), row count u32, then three length-prefixed PCO columns: origins (as gaps, u32), counts u64, sats u64 |
| Creation | Block hash (32 bytes), new sats/count (two u64), optional overwrite: origin u32, sats/count u64 |
| Producer index | Exclusive payload end u64: 8 bytes per block |
| Commit | `ORIGIN03`, version, start height (always 0), record count, data end: 40 bytes |
| Snapshot page index | `STAPAGE5` (snapshots at PCO level 8), one latest-retention byte, then height u32 and exclusive payload end u64 per page |
| Periodic snapshot | `STATEP04`, exclusive height, block hash, two producer versions, compressed sats length; payload |

Snapshot headers occupy 72 bytes. Periodic payloads contain two dense u64
streams using PCO level 8, Classic mode, and no delta transform. Creation height
is implicit.
Spend counts are bounded by u32 per origin per block; state and aggregate counts
remain u64.

## Persistence contract

The owner **locks exit, writes, then unlocks exit**, using the project's exit guard
across the complete update. statedb installs no shutdown handler and owns no
application exit lock. Crashes, forced termination and power loss are unsupported;
there is no crash-recovery protocol or compatibility reader.

Stores in an unsupported format must be rebuilt.

Spend rows are packed at a lower PCO level than snapshots: a request decodes up to a few hundred
of their records and one snapshot.
