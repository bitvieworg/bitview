# bitview_lsm_tree

Bitview's table-only log-structured merge tree. Its Rust library name remains
`lsm_tree`.

The crate accepts strictly sorted batches, writes them directly to immutable
tables, and atomically publishes the latest table layout. A `ReadView` pins one
published layout for reads: later ingestions and compactions stay invisible to
it, and its tables stay on disk while it lives (drop views before reopening the
tree). It intentionally has no memtable, write-ahead journal, transactions,
sequence-number snapshots, or generic compaction-policy API; Bitview supplies the
only writer (one ingestion at a time per tree) and uses fixed leveled
compaction.

This is a specialized fork of
[`lsm-tree`](https://github.com/fjall-rs/lsm-tree), maintained for the
[Bitview](https://bitview.space).

Its byte slice, `Slice` (`src/byteview`), comes from
[`byteview`](https://github.com/fjall-rs/byteview) 0.10.2, Copyright (c) 2024
fjall-rs, MIT OR Apache-2.0.
