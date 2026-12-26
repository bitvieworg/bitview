#!/usr/bin/env bun
// A full release of COMMIT: PyPI, the MCP Registry, npm and crates.io, then its tag and GitHub's release, so GitHub never shows a
// version the registries lack. crates.io takes hours, so it comes after what somebody may still be watching.
//   bun scripts/publish.mjs COMMIT --notes FILE   FILE: the text of GitHub's release
//   bun scripts/publish.mjs COMMIT --pack         only packs the crates and the Python client: uploads nothing, needs no login
//   bun scripts/publish.mjs --build TREE          packs TREE's crates and builds bitviewd and every library from the packed ones
//                                                 alone. It changes TREE: give it a copy
// COMMIT, in full, already has its version in its files. Before anything goes out, refs/publish/vVERSION is set to it in this
// repository: from then on no other commit can go out under that version. Nothing else is kept between runs: each step asks the
// place itself what is out, so after any stop the same command goes on. crates.io takes 5 new names at once, then one every 10
// minutes, and 30 new versions, then one a minute: a release takes from one hour to four.
import { $, sleep, TOML } from "bun";
import { appendFileSync, constants, cpSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";

const HERE = import.meta.dir, REPO = join(HERE, ".."), LIMIT = 10 * 1024 * 1024; // (crates.io's, a crate)
// The crates of a release are minutes old when the next one asks for them (.cargo/config.toml asks for 3 days).
const env = { ...process.env, CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE: "allow" };
const say = (/** @type {string} */ words) => console.log(`${new Date().toISOString().slice(11, 19)}Z ${words}`);
/** @returns {never} */
const stop = (/** @type {string} */ words) => { throw new Error(words); };
const read = (/** @type {string} */ file) => readFileSync(file, "utf8");

/** @typedef {{ name: string, version: string, manifest: string }} Crate */

/** Makes a checkout ready to pack, and gives its crates in the order they need each other. What changes in it is for the packages
 * only: the site's media in crates of their own (crates/bitview_website/README.md, "On crates.io"), and bitviewd's build profile.
 * @param {string} tree @returns {Promise<Crate[]>} */
async function prepare(tree) {
  const media = join(tree, "target/media");
  await $`rm -rf ${media}`;
  await $`bun ${join(tree, "scripts/pack-website.mjs")} ${media}`;
  cpSync(join(media, "bitview_website"), join(tree, "crates/bitview_website"), { recursive: true });
  const parts = readdirSync(media).filter((name) => /^\d+$/.test(name)).map((name) => crate(join(media, name, "Cargo.toml")));

  // Cargo leaves the workspace's profiles out of a package, and `cargo install bitviewd` builds with the package's own: without
  // this it would get no LTO, 16 codegen units and unwinding panics.
  const own = join(tree, "crates/bitviewd/Cargo.toml"), profile = /^\[profile\.release\]\n(?:(?!\[).*\n?)*/m.exec(read(join(tree, "Cargo.toml")))?.[0];
  if (!profile || /^\[profile/m.test(read(own))) stop("the release profile is not in the root's Cargo.toml alone");
  appendFileSync(own, `\n${profile}`);

  const { packages } = JSON.parse(await $`cargo metadata --format-version 1 --no-deps --manifest-path ${manifest(tree)}`.env(env).quiet().text().catch(() => stop("cargo metadata failed")));
  const all = new Map(packages.filter((/** @type {any} */ it) => it.publish?.length !== 0).map((/** @type {any} */ it) => [it.name, it]));
  /** @type {Set<string>} */ const order = new Set();
  const add = (/** @type {any} */ it, /** @type {string[]} */ asked) => {
    if (asked.includes(it.name)) stop(`crates that need each other: ${asked.join(" > ")} > ${it.name}`);
    // (Tests' too: a published crate's must be on the registry as well.)
    for (const { name } of it.dependencies) if (all.has(name)) add(all.get(name), [...asked, it.name]);
    order.add(it.name);
  };
  for (const it of all.values()) if (!order.has(it.name)) add(it, []);
  return [...parts, ...[...order].map((name) => ({ name, version: all.get(name).version, manifest: all.get(name).manifest_path }))];
}
const manifest = (/** @type {string} */ tree) => join(tree, "Cargo.toml");
/** @param {string} file @returns {Crate} */
const crate = (file) => { const { name, version } = /** @type {any} */ (TOML.parse(read(file))).package; return { name, version, manifest: file }; };

/** Every crate as it would go out, in tree/target/package, each under the limit. Those not out yet are found in the tree.
 * @param {string} tree @param {Crate[]} crates */
async function pack(tree, crates) {
  const root = read(manifest(tree)), lock = read(join(tree, "Cargo.lock")), target = join(tree, "target"), parts = crates.filter((it) => it.manifest.includes("/target/media/"));
  for (const it of parts) await $`cargo package --no-verify --allow-dirty --quiet --target-dir ${target} --manifest-path ${it.manifest}`.env(env);
  appendFileSync(manifest(tree), `\n[patch.crates-io]\n${parts.map((it, i) => `media_${i + 1} = { package = "${it.name}", path = "${join(it.manifest, "..")}" }\n`).join("")}`);
  await $`cargo package --workspace --exclude-lockfile --no-verify --allow-dirty --quiet --target-dir ${target} --manifest-path ${manifest(tree)}`.env(env);
  writeFileSync(manifest(tree), root);
  writeFileSync(join(tree, "Cargo.lock"), lock);
  const sizes = crates.map((it) => ({ file: `${it.name}-${it.version}.crate`, bytes: statSync(join(target, "package", `${it.name}-${it.version}.crate`)).size })).sort((a, b) => b.bytes - a.bytes);
  const over = sizes.filter((it) => it.bytes > LIMIT);
  if (over.length) stop(`over crates.io's ${LIMIT} bytes: ${over.map((it) => `${it.file} (${it.bytes})`).join(", ")}`);
  say(`${sizes.length} crates packed, the largest ${sizes[0].file} with ${sizes[0].bytes} of ${LIMIT} bytes`);
}

/** Builds bitviewd, and every library, from the packed crates alone. @param {string} tree @param {Crate[]} crates */
async function build(tree, crates) {
  const from = join(tree, "target/packed");
  await $`rm -rf ${from}`;
  mkdirSync(join(from, "src"), { recursive: true });
  for (const it of crates) await $`tar -xzf ${join(tree, "target/package", `${it.name}-${it.version}.crate`)} -C ${from}`;
  const at = (/** @type {Crate} */ it) => join(from, `${it.name}-${it.version}`);
  const libraries = crates.filter((it) => existsSync(join(at(it), "src/lib.rs")));
  writeFileSync(join(from, "src/lib.rs"), "");
  writeFileSync(manifest(from), `[package]\nname = "user"\nversion = "0.0.0"\nedition = "2024"\n\n[workspace]\nmembers = ["bitviewd-*"]\n\n[dependencies]\n${libraries.map((it, i) => `d${i} = { package = "${it.name}", version = "=${it.version}" }\n`).join("")}\n[patch.crates-io]\n${libraries.map((it, i) => `d${i} = { package = "${it.name}", path = "${at(it)}" }\n`).join("")}`);
  cpSync(join(tree, "Cargo.lock"), join(from, "Cargo.lock"));
  // (`pack` leaves the locks out, and bitviewd's build reads its own.)
  for (const it of crates) if (it.name === "bitviewd") cpSync(join(tree, "Cargo.lock"), join(at(it), "Cargo.lock"));
  await $`cargo build --workspace --manifest-path ${manifest(from)}`.env({ ...env, CARGO_TARGET_DIR: join(tree, "target/user") });
  say(`bitviewd and ${libraries.length} libraries build from the packed crates`);
}

/** Whether crates.io has it. Its index not answering is waited out, up to an hour. @param {Crate} it */
async function isOut({ name, version }) {
  const url = `https://index.crates.io/${name.length === 3 ? `3/${name[0]}` : `${name.slice(0, 2)}/${name.slice(2, 4)}`}/${name}`;
  for (let tries = 0; ; tries++) {
    const said = await fetch(url, { cache: "no-store", signal: AbortSignal.timeout(20_000) })
      .then(async (it) => (it.status === 404 ? "" : it.ok ? await it.text() : stop(`HTTP ${it.status}`)))
      .catch((/** @type {Error} */ error) => error);
    if (typeof said === "string") return said.split("\n").some((line) => line && JSON.parse(line).vers === version);
    if (tries === 60) stop(`crates.io's index hasn't answered for an hour: ${said.message}`);
    if (!tries) say(`crates.io's index doesn't answer (${said.message}): asked again each minute`);
    await sleep(60_000);
  }
}

/** @param {string} tree @param {Crate} it */
async function publish(tree, it) {
  for (let tries = 1; !(await isOut(it)); ) {
    const run = await $`cargo publish --no-verify --allow-dirty --target-dir ${join(tree, "target")} --manifest-path ${it.manifest}`.env(env).quiet().nothrow();
    const said = run.stderr.toString();
    // (Cargo's words from the index, and crates.io's own: an answer lost on its way back.)
    if (run.exitCode === 0 || /already (exists on|uploaded)/.test(said)) break;
    const until = /try again after (\w{3}, \d{2} \w{3} \d{4} [\d:]{8} GMT)/.exec(said)?.[1];
    if (until) {
      say(`crates.io takes the next one from ${until}`);
      await sleep(Math.max(0, Date.parse(until) - Date.now()) + 5000);
    } else if (tries++ === 30) stop(`${it.name} ${it.version}: crates.io refused it 30 times:\n${said}`);
    else {
      say(`${it.name} ${it.version}: not taken, again in a minute:\n${said.trim().split("\n").slice(-6).join("\n")}`);
      await sleep(60_000);
    }
  }
}

const git = async (/** @type {string[]} */ ...args) => (await $`git -C ${REPO} ${args}`.quiet()).text().trim();

/** @param {string} commit @param {string | undefined} notes the file of GitHub's text; without one, nothing goes out */
async function release(commit, notes) {
  if ((await git("rev-parse", "--verify", `${commit}^{commit}`).catch(() => "")) !== commit) stop(`${commit} is not a commit's full name`);
  const version = /** @type {any} */ (TOML.parse(await git("show", `${commit}:Cargo.toml`))).workspace.package.version, tag = `v${version}`, ref = `refs/publish/${tag}`;
  /** The commit a name stands for here, "" without one. @param {string} name */
  const here = (name) => git("rev-parse", "-q", "--verify", `${name}^{commit}`).catch(() => "");
  /** The commit GitHub's tag names (an annotated one has a second line, its commit's). */
  const tagged = async () => (await git("ls-remote", "origin", `refs/tags/${tag}`, `refs/tags/${tag}^{}`)).split("\n").at(-1)?.split("\t")[0] ?? "";
  const caches = join(homedir(), "Library/Caches"), tree = notes ? join(caches, "bitview-publish") : mkdtempSync(join(tmpdir(), "bitview-pack-"));
  if (notes) {
    if (!read(notes).trim()) stop(`${notes} is empty`);
    // One release at a time. The kernel frees the lock when this process ends, however it ends (0x20: macOS's O_EXLOCK).
    try { openSync(`${tree}.lock`, constants.O_RDWR | constants.O_CREAT | constants.O_NONBLOCK | 0x20); } catch { stop("a release is running already"); }
    await git("fetch", "-q", "origin", "prod");
    await git("merge-base", "--is-ancestor", commit, "origin/prod").catch(() => stop(`${commit} is not on prod: a release is what the site has served`));
    // A tag on GitHub can't be moved, nor a version on a registry taken back.
    for (const [where, it] of [["GitHub's tag", await tagged()], ["this repository's tag", await here(`refs/tags/${tag}`)], [ref, await here(ref)]])
      if (it && it !== commit) stop(`${tag} is ${it} already (${where}): ${commit} needs the next number`);
  }

  const clear = async () => { await $`git -C ${REPO} worktree remove --force ${tree}`.quiet().nothrow(); await $`rm -rf ${tree}`; await git("worktree", "prune"); };
  const own = (/** @type {string} */ script, /** @type {string[]} */ ...args) => $`${join(tree, "scripts", script)} ${args}`.env(env);
  await clear();
  await git("worktree", "add", "-q", "--detach", tree, commit);
  try {
    say(`${tag}, ${commit}`);
    // This checkout's own steps, as they are now: a fault in one can be mended while a release is half out, and nobody's later
    // edit runs in this one.
    for (const name of ["js-publish.sh", "keychain.sh", "mcp-publish.sh", "python-publish.sh"]) cpSync(join(HERE, name), join(tree, "scripts", name));
    if (notes) {
      // What can be refused is asked before anything goes out. crates.io has no way to try a token short of publishing.
      await own("python-publish.sh", "--check");
      await $`cargo owner --list bitviewd`.quiet();
      await own("mcp-publish.sh", "--check", version);
      await own("js-publish.sh", "--check", version);
      await $`gh auth status`.quiet();
    }
    const crates = await prepare(tree);
    await pack(tree, crates);
    if (!notes) return void (await $`uv build --quiet`.cwd(join(tree, "packages/bitview_client")));

    await git("update-ref", ref, commit);
    await own("python-publish.sh", version);
    await own("mcp-publish.sh", version);
    await own("js-publish.sh", version);
    for (const [i, it] of crates.entries()) {
      await publish(tree, it);
      say(`crates.io ${i + 1}/${crates.length}: ${it.name} ${it.version}`);
    }
    await own("js-publish.sh", "--wait", version);

    if (!(await tagged())) {
      if (!(await here(`refs/tags/${tag}`))) await git("tag", "-a", tag, "-m", `release: ${tag}`, commit);
      await git("push", "-q", "origin", `refs/tags/${tag}`);
    }
    if ((await $`gh release view ${tag}`.cwd(REPO).quiet().nothrow()).exitCode) await $`gh release create ${tag} --verify-tag --title ${tag} --notes-file ${notes}`.cwd(REPO);
    say(`${tag} is out: PyPI, the MCP Registry, npm, crates.io and GitHub`);
  } finally {
    await clear();
  }
}

const [first, flag, value, ...more] = process.argv.slice(2);
if (more.length || !first) stop("usage: publish.mjs COMMIT --notes FILE | COMMIT --pack | --build TREE");
else if (first === "--build" && flag && !value) {
  const tree = resolve(flag), crates = await prepare(tree);
  await pack(tree, crates);
  await build(tree, crates);
} else if (flag === "--pack" && !value) await release(first, undefined);
else if (flag === "--notes" && value) await release(first, resolve(value));
else stop("usage: publish.mjs COMMIT --notes FILE | COMMIT --pack | --build TREE");
