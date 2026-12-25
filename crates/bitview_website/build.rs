use std::{
    collections::BTreeSet,
    env,
    fs::{self, File},
    io::{BufWriter, Write},
    iter,
    path::{Path, PathBuf},
};

use flate2::{Compression, write::GzEncoder};

/// The most of the site one crate may carry, by what is embedded: packed it comes out from 6% under (pictures and films)
/// to 5% over (text), and crates.io takes 10,485,760 bytes.
const MOST: usize = 9_700_000;

/// A crate the site is packed in, and what its `include` takes of it.
struct Packed {
    name: String,
    globs: Vec<String>,
    bytes: usize,
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let site = manifest_dir.join("website");
    // (Beside this crate where it is, in a checkout: the constant keeps the path it was compiled at, and Cargo doesn't
    // compile it again when the checkout moves or another one shares its target folder.)
    let media = [
        ("bitview_website_media_1", bitview_website_media_1::WEBSITE),
        ("bitview_website_media_2", bitview_website_media_2::WEBSITE),
        ("bitview_website_media_3", bitview_website_media_3::WEBSITE),
        ("bitview_website_media_4", bitview_website_media_4::WEBSITE),
        ("bitview_website_media_5", bitview_website_media_5::WEBSITE),
        ("bitview_website_media_6", bitview_website_media_6::WEBSITE),
        ("bitview_website_media_7", bitview_website_media_7::WEBSITE),
    ]
    .map(|(name, compiled)| {
        let beside = manifest_dir.with_file_name(name).join("website");
        if beside.exists() { beside } else { compiled.into() }
    });
    let mut crates: Vec<Packed> = iter::once(&site)
        .chain(&media)
        .map(|folder| packed(folder.parent().unwrap()))
        .collect();

    // (In the repository all are links to one folder, the whole site; each published crate has its own files, and one
    // published with none has no folder.)
    let roots: BTreeSet<PathBuf> = iter::once(&site)
        .chain(media.iter().filter(|folder| folder.exists()))
        .map(|folder| {
            folder
                .canonicalize()
                .unwrap_or_else(|e| panic!("failed to resolve {}: {e}", folder.display()))
        })
        .collect();
    let mut entries = Vec::new();
    for root in &roots {
        collect(root, root, &mut entries);
    }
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
        let mut holders = crates.iter_mut().filter(|it| takes(&it.globs, &rel));
        match (holders.next(), holders.next()) {
            (Some(one), None) => one.bytes += payload.len(),
            (None, _) => println!("cargo::error=website/{rel} is in no crate's `include`: {RULE}"),
            (Some(one), Some(other)) => {
                println!("cargo::error=website/{rel} is in both {} and {}: {RULE}", one.name, other.name);
            }
        }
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

    for Packed { name, bytes, .. } in &crates {
        if *bytes > MOST {
            println!(
                "cargo::error={name} carries {bytes} bytes of the site, over the {MOST} that surely fit crates.io's 10 MB \
                 limit: hand part of it to another crate, or to a new one ({RULE})"
            );
        }
    }
}

const RULE: &str = "crates/bitview_website/README.md, \"The crates the site is packed in\"";

/// The crate in `dir`, its globs read from its manifest: the one place that says which files it takes.
fn packed(dir: &Path) -> Packed {
    let manifest = dir.join("Cargo.toml");
    println!("cargo::rerun-if-changed={}", manifest.display());
    let text = fs::read_to_string(&manifest)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", manifest.display()));
    let quoted = |after: &str| -> Vec<String> {
        let (_, rest) = text
            .split_once(after)
            .unwrap_or_else(|| panic!("no \"{after}\" in {}", manifest.display()));
        let end = rest.find("\n[").unwrap_or(rest.len());
        rest[..end].split('"').skip(1).step_by(2).map(str::to_owned).collect()
    };
    Packed {
        name: quoted("\nname = ").swap_remove(0),
        globs: quoted("\ninclude = [")
            .into_iter()
            .filter(|glob| glob.trim_start_matches('!').starts_with("website/"))
            .collect(),
        bytes: 0,
    }
}

/// Whether Cargo packs the site's file `rel` by these globs: the last to match says, a `!` keeping it out.
fn takes(globs: &[String], rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap();
    globs
        .iter()
        .rev()
        .map(|glob| glob.strip_prefix('!').map_or((glob.as_str(), true), |glob| (glob, false)))
        .find(|(glob, _)| matches(glob, name))
        .is_some_and(|(_, taken)| taken)
}

/// Whether a file named `name` matches `glob`: `website/**/`, how the name starts (letters, a range as `[a-e]` or
/// `[!a-v]`, or both: `s[a-p]`), `*` and an ending.
fn matches(glob: &str, name: &str) -> bool {
    let (start, ending) = glob
        .strip_prefix("website/**/")
        .and_then(|rest| rest.split_once('*'))
        .unwrap_or_else(|| panic!("build.rs can't read the glob {glob}"));
    let (letters, range) = start.split_at(start.find('[').unwrap_or(start.len()));
    let Some(rest) = name.strip_suffix(ending).and_then(|name| name.strip_prefix(letters)) else {
        return false;
    };
    let next = rest.bytes().next();
    match range.as_bytes() {
        [] => true,
        [b'[', b'!', from, b'-', to, b']'] => next.is_some_and(|it| !(*from..=*to).contains(&it)),
        [b'[', from, b'-', to, b']'] => next.is_some_and(|it| (*from..=*to).contains(&it)),
        _ => panic!("build.rs can't read the glob {glob}"),
    }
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
