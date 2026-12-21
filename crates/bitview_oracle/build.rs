use std::{
    env,
    fs::File,
    io::{self, Write},
    path::PathBuf,
};

use flate2::{Compression, write::GzEncoder};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let src = manifest_dir.join("src/prices.txt");
    println!("cargo::rerun-if-changed={}", src.display());

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dst = out_dir.join("prices.txt.gz");

    let mut input =
        File::open(&src).unwrap_or_else(|e| panic!("failed to open {}: {e}", src.display()));
    let output =
        File::create(&dst).unwrap_or_else(|e| panic!("failed to create {}: {e}", dst.display()));
    let mut encoder = GzEncoder::new(output, Compression::default());
    io::copy(&mut input, &mut encoder)
        .unwrap_or_else(|e| panic!("failed to compress {}: {e}", src.display()));
    encoder
        .finish()
        .and_then(|mut file| file.flush())
        .unwrap_or_else(|e| panic!("failed to finish {}: {e}", dst.display()));
}
