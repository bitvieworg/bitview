//! Builds the vendored libsecp256k1 core (see UPSTREAM.md) with Bitview's batched affine
//! inversion and GLV comb-cache extensions under the `brksecp256k1_` symbol prefix.

fn main() {
    println!("cargo:rerun-if-changed=depend/secp256k1");

    cc::Build::new()
        .include("depend/secp256k1")
        .include("depend/secp256k1/include")
        .include("depend/secp256k1/src")
        .flag_if_supported("-Wno-unused-function")
        .flag_if_supported("-Wno-unused-parameter")
        .define("SECP256K1_API", Some(""))
        .define("USE_EXTERNAL_DEFAULT_CALLBACKS", Some("1"))
        .define("ECMULT_WINDOW_SIZE", Some("4"))
        .define("ECMULT_GEN_PREC_BITS", Some("2"))
        .define("printf(...)", Some(""))
        .file("depend/secp256k1/src/precomputed_ecmult_gen.c")
        .file("depend/secp256k1/src/precomputed_ecmult.c")
        .file("depend/secp256k1/src/secp256k1.c")
        .compile("libbrksecp256k1.a");
}
