# bitview_byteview

Bitview's immutable byte slice. Its Rust library name remains `byteview`.

Values up to 12 bytes on 64-bit targets are stored directly in the 16-byte
view. Larger values and their subslices share one reference-counted allocation.
This keeps Bitview's small database keys allocation-free while allowing decoded
table blocks to expose cheap owned subslices.

This is a specialized fork of
[`byteview`](https://github.com/fjall-rs/byteview), maintained for the
[Bitview](https://bitview.space).
