use std::{
    env,
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

use flate2::{Compression, write::GzEncoder};

mod media;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let site = manifest_dir.join("website");
    let mut entries = Vec::new();
    collect(&site, &site, &mut entries);
    for &(folder, files) in media::MEDIA {
        let before = entries.len();
        collect(Path::new(folder), Path::new(folder), &mut entries);
        assert_eq!(entries.len() - before, files, "{folder} doesn't hold the files that were packed in it");
    }
    // (Cargo writes that file into a crate it packs.)
    assert!(
        !media::MEDIA.is_empty() || !manifest_dir.join("Cargo.toml.orig").exists(),
        "bitview_website was published without its pictures and films: scripts/rust-publish.sh publishes it with them"
    );
    entries.sort_unstable();
    if let Some(twice) = entries.windows(2).find(|pair| pair[0].0 == pair[1].0) {
        panic!("{} is there twice: {} and {}", twice[0].0, twice[0].1.display(), twice[1].1.display());
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let blob_path = out_dir.join("assets.bin");
    let mut blob = BufWriter::new(
        File::create(&blob_path)
            .unwrap_or_else(|e| panic!("failed to create {}: {e}", blob_path.display())),
    );
    let mut offset: u32 = 0;

    let rs_path = out_dir.join("embedded.rs");
    let mut rs = BufWriter::new(
        File::create(&rs_path)
            .unwrap_or_else(|e| panic!("failed to create {}: {e}", rs_path.display())),
    );
    writeln!(rs, "&[").unwrap();

    for (rel, full) in entries {
        let raw = fs::read(&full)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", full.display()));
        let (payload, compressed) = if should_compress(Path::new(&rel)) {
            let gz = gzip(&raw);
            if gz.len() < raw.len() { (gz, true) } else { (raw, false) }
        } else {
            (raw, false)
        };
        let len = u32::try_from(payload.len()).expect("embedded asset exceeds 4 GiB");
        let end = offset
            .checked_add(len)
            .expect("embedded website exceeds 4 GiB");
        blob.write_all(&payload)
            .unwrap_or_else(|e| panic!("failed to write {}: {e}", blob_path.display()));
        writeln!(
            rs,
            "    EmbeddedFile {{ path: {rel:?}, start: {offset}, end: {end}, \
             compressed: {compressed} }},",
        )
        .unwrap();
        offset = end;
    }

    writeln!(rs, "]").unwrap();
    blob.flush().unwrap();
    rs.flush().unwrap();
}

fn collect(root: &Path, dir: &Path, entries: &mut Vec<(String, PathBuf)>) {
    let canonical = dir
        .canonicalize()
        .unwrap_or_else(|e| panic!("failed to resolve {}: {e}", dir.display()));
    println!("cargo::rerun-if-changed={}", canonical.display());

    let mut children: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("failed to read dir {}: {e}", dir.display()))
        .map(|entry| {
            entry
                .unwrap_or_else(|e| panic!("failed to read entry in {}: {e}", dir.display()))
                .path()
        })
        .collect();
    children.sort_unstable();

    for child in children {
        if child.is_dir() {
            if child
                .symlink_metadata()
                .is_ok_and(|meta| meta.file_type().is_symlink())
            {
                println!("cargo::rerun-if-changed={}", child.display());
            }
            collect(root, &child, entries);
        } else if child.is_file() {
            let target = child
                .canonicalize()
                .unwrap_or_else(|e| panic!("failed to resolve {}: {e}", child.display()));
            println!("cargo::rerun-if-changed={}", target.display());
            if target != child {
                println!("cargo::rerun-if-changed={}", child.display());
            }
            let rel = child
                .strip_prefix(root)
                .expect("collected file lies under website root")
                .to_str()
                .unwrap_or_else(|| panic!("non-UTF-8 website path: {}", child.display()))
                .replace('\\', "/");
            entries.push((rel, target));
        } else {
            panic!("\"{}\" is neither a file nor a directory", child.display());
        }
    }
}

fn should_compress(path: &Path) -> bool {
    !matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("gz" | "br" | "png" | "jpg" | "jpeg" | "webp" | "woff2" | "ico" | "wasm")
    )
}

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}
