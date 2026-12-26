# Unsafe usage

Under `table/`, every `unsafe` block carries
`#[expect(unsafe_code, reason = ...)]`. With the invariant each relies on:

- `table/util.rs` `compare_prefixed_slice`: unchecked sub-slices of `prefix`
  and `needle`, bounded by `max_pfx_len = min(prefix.len(), needle.len())`.
- `table/filter/bit_array/builder.rs` `enable_bit`: unchecked byte write; the
  Bloom builder reduces every bit index modulo its own bit count.
- `file.rs`, without the attribute: `fcntl` and `pread` on a file that stays open for the call, within the buffer's
  length; its bytes are handed out only once `check_read` found all of them read.
- `byteview/mod.rs`, from upstream byteview and without the attribute: bytes
  inline or in a shared, reference-counted allocation, told apart by the length;
  an allocation is written only before its one owner hands it out.

Block decoding has no unchecked access. Blocks are not checksummed, so on-disk
bytes are untrusted: `Block::from_file`/`from_reader` validate the trailer,
binary index layout and restart pointers of every item block once, on load
(`Trailer::validate`, an `InvalidTrailer` error), and record extents decoded
from varints are bounds-checked when sliced, so a corrupt record panics
instead of reading out of bounds.

## Checks

```bash
cargo clippy -p bitview_lsm_tree --all-targets --all-features -- -D warnings
```
