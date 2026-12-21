# Vendored libsecp256k1 for `bitview_secp256k1_sys`

Pinned upstream crate: `secp256k1-sys 0.10.1`
crates.io sha256: `d4387882333d3aa8cb20530a17c69a3752e97837832f34f6dccc760e715001d9`

This crate vendors only the core C headers and sources of `libsecp256k1` needed to compile
`secp256k1.c`, `precomputed_ecmult.c`, and `precomputed_ecmult_gen.c` (MIT license in
`depend/secp256k1/COPYING`), plus Bitview's `bitview_batch_impl.h` extension (included via one
`#include "bitview_batch_impl.h"` line at the end of `secp256k1.c`). Unused upstream modules
(`ecdh`, `ellswift`, `extrakeys`, `recovery`, `schnorrsig`), `contrib/lax_der_parsing.c`, tests,
benchmarks, and build scripts are omitted.

## Symbol prefix rule

Every C symbol prefixed by upstream `secp256k1-sys` with `rustsecp256k1_v0_10_0_` is renamed to
`brksecp256k1_` across `depend/secp256k1/`, including `bitview_batch_impl.h`, so `libbrksecp256k1.a`
links cleanly alongside upstream `secp256k1-sys` with zero symbol collisions.

## Files kept from `depend/secp256k1/`

- `COPYING`
- `include/secp256k1.h`, `include/secp256k1_preallocated.h`
- `src/assumptions.h`, `src/checkmem.h`, `src/selftest.h`, `src/util.h`
- `src/ecdsa.h`, `src/ecdsa_impl.h`, `src/eckey.h`, `src/eckey_impl.h`
- `src/ecmult.h`, `src/ecmult_impl.h`, `src/ecmult_const.h`, `src/ecmult_const_impl.h`,
  `src/ecmult_gen.h`, `src/ecmult_gen_impl.h`
- `src/field.h`, `src/field_impl.h`, `src/field_10x26.h`, `src/field_10x26_impl.h`,
  `src/field_5x52.h`, `src/field_5x52_impl.h`, `src/field_5x52_int128_impl.h`
- `src/group.h`, `src/group_impl.h`, `src/hash.h`, `src/hash_impl.h`
- `src/int128.h`, `src/int128_impl.h`, `src/int128_native.h`, `src/int128_native_impl.h`,
  `src/int128_struct.h`, `src/int128_struct_impl.h`
- `src/modinv32.h`, `src/modinv32_impl.h`, `src/modinv64.h`, `src/modinv64_impl.h`
- `src/precomputed_ecmult.c`, `src/precomputed_ecmult.h`,
  `src/precomputed_ecmult_gen.c`, `src/precomputed_ecmult_gen.h`
- `src/scalar.h`, `src/scalar_impl.h`, `src/scalar_4x64.h`, `src/scalar_4x64_impl.h`,
  `src/scalar_8x32.h`, `src/scalar_8x32_impl.h`, `src/scalar_low.h`, `src/scalar_low_impl.h`
- `src/scratch.h`, `src/scratch_impl.h`
- `src/secp256k1.c` (with `#include "bitview_batch_impl.h"` appended at the end)
- `src/bitview_batch_impl.h` (Bitview extension: batched affine inversion + 5-bit GLV comb cache)

## Re-applying on an upstream upgrade

1. Copy the listed files above from the new `secp256k1-sys` release's `depend/secp256k1/` into
   `depend/secp256k1/` (keeping `src/bitview_batch_impl.h`).
2. Append `#include "bitview_batch_impl.h"` to the end of `depend/secp256k1/src/secp256k1.c`, and
   replace the upstream versioned prefix (`rustsecp256k1_v<X>_<Y>_<Z>_`) with `brksecp256k1_`
   across all files in `depend/secp256k1/`.
3. Verify zero leftover upstream symbol prefixes under `depend/secp256k1/` and `src/`, update the
   pinned version and sha256 in this file, and run BIP-352 test vectors plus mainnet parity.
