# rawdb

Non-transactional embedded storage engine with a filesystem-like API.

- Multiple named regions in one file
- Automatic space reclamation via hole punching
- Regions grow and move automatically as needed
- Zero-copy mmap access
- Concurrent reads and writes to independent regions
- Page-aligned allocations (4KB)
- No device syncs: writes live in the OS page cache, which survives soft quits
- Used by [`vecdb`](../vecdb/README.md)

## Install

```bash
cargo add rawdb
```

## Usage

```rust,ignore
let db = Database::open(Path::new("data"))?;
let region = db.create_region_if_needed("blocks")?;
region.write_at(b"hello", 0)?;
let reader = region.create_reader();
assert_eq!(reader.read(0, 5), b"hello");
```

## Sparse files

rawdb relies on **sparse file** support. Files grow via `set_len()` which creates logical size without allocating physical blocks, and `compact()` punches holes to reclaim unused blocks. This means:

- The filesystem must support sparse files (ext4, XFS, APFS, ZFS, Btrfs — most modern filesystems do)
- `du` and `ls -s` show actual disk usage; `ls -l` shows the larger logical size
- Copying with `cp` may "densify" the file unless you use `cp --sparse=always` (Linux) or a sparse-aware tool
- Backups should use sparse-aware tools to avoid inflating archives

## Durability

Each database directory contains a `data` file, a `regions` metadata file and a `tails` file.
Metadata uses fixed 4 KiB slots containing each region's ID, offset, length,
and capacity. These slots are not guaranteed atomic disk writes.
`tails` holds up to 496 bytes beside each region (`Region::write_tail`), those of every fourth
region side by side: small appends to many regions then share a few pages. The region's owner moves them into the region.
A directory copied without it lacks those bytes.

Writes go to the shared file mapping, with two exceptions on macOS, where dirtying a cached page costs far more
than the I/O. Indexed batch writes (`Region::write_indexed`) are patched in page-aligned buffers on a few threads
and written through a second, uncached descriptor (elsewhere, chunks not in memory are first read into the page
cache in parallel, then stored through the mapping). Writes that reach a region's new end (`Region::write_at`,
`Region::truncate_write`) send whole 16 KiB pages strictly inside the write through the uncached descriptor
instead of through the mapping, and invalidate their cached pages; partial edge slices and interior writes use
the mapping. Every write is visible in process immediately and to the next process that opens the database, across
soft quits and process crashes. rawdb never syncs to the device. Freed allocations from moves and removals become reusable immediately.

This is not a transaction or crash-recovery protocol. Kernel panics, power loss and storage removal are out of
scope: they can lose any write the OS had not yet written back and leave inconsistent data or torn metadata.
There is no WAL or checksum-based repair.

On open, rawdb validates metadata sizes, IDs, region bounds, and overlaps before
rebuilding its lookup and allocation structures. Invalid metadata returns an
error; valid-looking data corruption cannot be detected by rawdb.

## Concurrency and lifetimes

- A `Reader`, `with_read_range` callback, or `read_lock` guard keeps its region
  stable. Appends within the region's reservation go past every reader's bounds
  and do not wait; other writes, truncation, and relocation wait for readers.
- Readers expose only their region's logical bytes, and borrow only the bytes
  they read. `read` checks its range; `read_from` returns bytes from an offset
  to the region's end.
- Drop readers before rewriting the same region. `reserve_capacity` can arrange
  capacity before acquiring readers.
- The data file maps a reserved address range once (four times its size at open,
  at least 1 TiB): growing the file inside it never remaps. Growing past it fails
  with `ReservationExhausted`; reopening reserves more.
- Different regions can be written concurrently within the existing mapping.
  Allocation changes are serialized. Compaction excludes mutations,
  while ordinary reads can continue.
- Indexed batch write callbacks must not access the database. Indexed batch
  writes go in no particular order; if a callback panics, the values and chunks
  already written stay written.
- Keep a `Database` alive while using region handles. A `Reader` owns the
  database and region handles needed for its own lifetime. Release metadata and
  read guards before requesting conflicting operations.
- `run_bg` workers own their storage. `sync_bg_tasks` wakes deferred work,
  joins all pending tasks, and returns the first error, including task panics.
  The last owning database handle joins tasks on drop; call `sync_bg_tasks`
  explicitly to observe failures. Background callbacks must not join themselves.

File locks prevent another rawdb instance from opening the same files. External
tools must not modify or truncate those files while the database is open.
