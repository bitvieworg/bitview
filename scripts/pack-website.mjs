#!/usr/bin/env bun
// Packs the site's pictures and films for crates.io, which takes no crate over 10 MB (crates/bitview_website/README.md, "On
// crates.io").
//   bun scripts/pack-website.mjs DIR   writes the crates to publish first, DIR/1, DIR/2 and on, and in DIR/bitview_website the
//                                      Cargo.toml and media.rs that ask for them, for that crate's packaging only
//                                      (rust-publish.sh)
//   bun scripts/pack-website.mjs       says how full each would be, writes nothing
// Both exit 1 when a file fits no crate. The same commit gives the same crates, so a publishing that stopped goes on.
import { cpSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Glob, TOML } from "bun";

const ROOT = join(import.meta.dir, ".."), CRATE = join(ROOT, "crates/bitview_website"), SITE = join(ROOT, "website");
/** The most a crate carries: pictures and films hardly pack any smaller, and crates.io takes 10,485,760 bytes. */
const MOST = 9_700_000;

const [out] = process.argv.slice(2);
const manifest = readFileSync(join(CRATE, "Cargo.toml"), "utf8");
// What bitview_website leaves out of its own package goes in these.
const left = /** @type {any} */ (TOML.parse(manifest)).package.include.filter((/** @type {string} */ glob) => glob.startsWith("!website/"));
if (!left.length) throw new Error("crates/bitview_website/Cargo.toml's include leaves out nothing of the site");

const files = left
  .flatMap((/** @type {string} */ glob) => [...new Glob(glob.slice("!website/".length)).scanSync({ cwd: SITE, dot: true, followSymlinks: true })])
  .map((/** @type {string} */ file) => ({ file, bytes: statSync(join(SITE, file)).size }))
  .sort((a, b) => b.bytes - a.bytes || (a.file < b.file ? -1 : 1));

/** @type {{ bytes: number, files: string[] }[]} */
const parts = [];
for (const { file, bytes } of files) {
  if (bytes > MOST) throw new Error(`website/${file} has ${bytes} bytes, over the ${MOST} a crate for crates.io carries: cut it`);
  let part = parts.find((it) => it.bytes + bytes <= MOST);
  if (!part) parts.push((part = { bytes: 0, files: [] }));
  part.bytes += bytes;
  part.files.push(file);
}
for (const [i, { bytes, files }] of parts.entries()) console.log(`part ${i + 1}: ${files.length} files, ${bytes} bytes`);

if (out) {
  const { version, ...shared } = /** @type {any} */ (TOML.parse(readFileSync(join(ROOT, "Cargo.toml"), "utf8"))).workspace.package;
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error(`${version} isn't three numbers, which the parts' versions are made of`);
  const [year, month, count] = version.split(".");
  // Cargo takes several versions of one crate side by side only when their first numbers differ: the part's is that one.
  const versions = parts.map((_, i) => `${i + 1}.${year}${month.padStart(2, "0")}.${count}`);
  for (const [i, { files }] of parts.entries()) {
    const dir = join(out, String(i + 1));
    mkdirSync(join(dir, "src"), { recursive: true });
    for (const file of files) cpSync(join(SITE, file), join(dir, "website", file), { dereference: true });
    writeFileSync(join(dir, "src/lib.rs"), `//! Pictures and films of Bitview's website, part ${i + 1} of ${parts.length}, for \`bitview_website\`'s build to embed: crates.io takes no
//! crate over 10 MB. Each part is a major version of this crate.

/// The folder they are in, each at its path in the site.
pub const WEBSITE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/website");
`);
    writeFileSync(join(dir, "Cargo.toml"), `[package]
name = "bitview_website_media"
description = "Pictures and films of Bitview's website, a major version for each part: carried for bitview_website, which embeds them"
version = "${versions[i]}"
include = ["src/**/*", "website/**/*"]
${Object.entries(shared).map(([key, value]) => `${key} = ${JSON.stringify(value)}\n`).join("")}
[workspace]
`);
  }
  const asked = versions.map((version, i) => `media_${i + 1} = { package = "bitview_website_media", version = "=${version}" }\n`);
  if (!manifest.includes("\n[build-dependencies]\n")) throw new Error("crates/bitview_website/Cargo.toml has no [build-dependencies]");
  mkdirSync(join(out, "bitview_website"));
  writeFileSync(join(out, "bitview_website/Cargo.toml"), manifest.replace("[build-dependencies]\n", (it) => it + asked.join("")));
  writeFileSync(join(out, "bitview_website/media.rs"), `pub const MEDIA: &[(&str, usize)] = &[${parts.map(({ files }, i) => `(media_${i + 1}::WEBSITE, ${files.length})`).join(", ")}];\n`);
}
