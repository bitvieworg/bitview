#!/usr/bin/env bun
// Reads benches/ and writes website/benchmarks/data.js, what the Benchmarks page shows of it, baked into the site so the
// page reads nothing else: each run's figures, and only the runs it opens on (one a machine) with their curves and disk
// breakdown, within BUDGET gzipped. And crates/bitview/src/whole_chain.csv, what a first sync's "minutes left" is
// measured against.
//   bun scripts/benches.mjs [DIR]           rewrites both from DIR (DIR: a repo's benches/, by default this one's)
//   bun scripts/benches.mjs --check [DIR]   exits 1 when one isn't what DIR's recordings give, or is over BUDGET
// The posting step (brain bench-20261120/post.mjs) runs it on every post; anything else that changes benches/ runs it
// too, the pre-commit hook checks it, and so does each landing. A run's version is its commit's release tag and a
// counted run's build order its commit's time, both read from the repo's git (GIT_DIR, in a tree without .git): a
// counted run of a commit the repo lacks fails the run, and a new release tag leaves data.js stale until this runs.
// post.mjs imports how a recording is read (`read`, `partial`, RUN_FILES), so the file is written only when this is the
// script run.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { isFull, indexedAt, lastIndexed, order, poolOf, reached, round, shown, thin } from "../website/benchmarks/runs.js";

/** The page's file, gzipped, at most: what it adds to the site and to a first visit. */
const BUDGET = 100_000;
/** A run's files, all but memory.csv optional: older runs lack them. */
export const RUN_FILES = ["metadata.txt", "run.csv", "memory.csv", "io.csv", "cpu.csv", "disk.csv", "progress.csv", "timings.csv", "disk_breakdown.csv", "serial_compute.csv"];
/** Runs without this plugin aren't like for like in what adds the plugins' work up. */
const SILENT_PAYMENTS = "silent_payments";
const byTime = (a, b) => a.started_at - b.started_at || order(a.label, b.label);
/** A release's tag, shown as written: v2026.12.0 now (year, month, that month's count), v0.14.0 before. */
const RELEASE = /^v\d+\.\d+\.\d+$/;

/** A git command's output lines, run in `root` (a tree without .git needs GIT_DIR); fails loudly.
 * @param {string} root @param {string[]} args */
function git(root, args) {
  const run = Bun.spawnSync(["git", ...args], { cwd: root });
  if (run.exitCode !== 0) throw new Error(`git ${args[0]} in ${root} failed (a tree without .git needs GIT_DIR): ${run.stderr.toString().trim()}`);
  return run.stdout.toString().split("\n").filter(Boolean);
}
/** Each released commit's tag, by the commit's full hash: the version a run of it shows. @param {string} root */
function releases(root) {
  // An annotated tag names its commit in the second field (peeled), a lightweight one in the first.
  return new Map(git(root, ["for-each-ref", "--format=%(objectname) %(*objectname) %(refname:short)", "refs/tags"]).map((line) => line.split(" ")).filter(([, , tag]) => RELEASE.test(tag)).map(([object, peeled, tag]) => [peeled || object, tag]));
}
/** When each revision was committed (unix seconds), by the revision as recorded: the order of builds. A revision the
 * repo lacks fails the run. @param {string} root @param {string[]} revisions */
function committed(root, revisions) {
  // By full hash: git show lists commits by date, not in the order asked, and once each.
  const times = new Map(git(root, ["show", "-s", "--format=%H %ct", ...revisions, "--"]).map((line) => line.split(" ")));
  return new Map(revisions.map((revision) => {
    if (!times.has(revision)) throw new Error(`revision ${revision} is recorded but isn't a full commit hash git shows in ${root}`);
    return [revision, Number(times.get(revision))];
  }));
}

/** A file's lines, as Rust's `lines()` reads them. */
const lines = (s) => (s === "" ? [] : s.replace(/\n$/, "").split("\n").map((line) => line.replace(/\r$/, "")));
/** A number as Rust's `f64::from_str` reads one (nothing empty, no spaces). */
const NUMBER = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?$/i;
/** A killed recorder leaves a malformed last row (dropped) or no header (`null`). */
function csv(content, file) {
  if (content == null) return null;
  const [head, ...rest] = lines(content);
  if (head === undefined) return null;
  const header = head.split(",");
  const rows = rest.filter((line) => line !== "").map((line) => line.split(","));
  const last = rows.at(-1);
  if (last && (last.length !== header.length || last.some((field) => field === ""))) rows.pop();
  return {
    header,
    numbers(name) {
      const k = header.indexOf(name);
      if (k < 0) return [];
      return rows.map((row) => {
        const field = row[k] ?? "";
        if (!NUMBER.test(field)) throw new Error(`${file}: ${name} ${JSON.stringify(field)}: not a number`);
        return Number(field);
      });
    },
    strings(name) {
      const k = header.indexOf(name);
      return k < 0 ? [] : rows.map((row) => row[k] ?? "");
    },
  };
}
function timeSeries(content, file) {
  const sheet = csv(content, file);
  const times = sheet ? sheet.numbers("timestamp_ms").map((ms) => ms / 1000) : [];
  const columns = new Map(sheet ? sheet.header.filter((name) => name !== "timestamp_ms").map((name) => [name, sheet.numbers(name)]) : []);
  return {
    times,
    column: (name) => ({ times, values: columns.get(name) ?? [] }),
    last: (name) => columns.get(name)?.at(-1) ?? null,
    growth: (name) => (columns.get(name)?.length ? columns.get(name).at(-1) - columns.get(name)[0] : null),
    max: (name) => (columns.get(name)?.length ? columns.get(name).reduce((a, b) => Math.max(a, b)) : null),
  };
}
const metadata = (content) => new Map(lines(content ?? "").flatMap((line) => (line.includes("=") ? [[line.slice(0, line.indexOf("=")), line.slice(line.indexOf("=") + 1)]] : [])));
const startedAt = (meta) => (/^\+?\d+$/.test(meta.get("started_at_unix") ?? "") ? Number(meta.get("started_at_unix")) : 0);
function runPhase(sheet, phase) {
  const k = sheet?.strings("phase").indexOf(phase) ?? -1;
  return k < 0 ? null : { ms: sheet.numbers("duration_ms")[k], status: sheet.strings("status")[k] };
}
const statusOf = (sheet) => runPhase(sheet, "bootstrap")?.status ?? null;

/** The indexer's heights; the file also logs the plugins' (`source`). */
function progress(content, file) {
  const sheet = csv(content, file);
  if (!sheet) return { times: [], values: [] };
  const times = sheet.numbers("timestamp_ms"), heights = sheet.numbers("height"), sources = sheet.strings("source");
  const points = { times: [], values: [] };
  for (let i = 0; i < Math.min(times.length, heights.length); i++) {
    if (sources[i] !== "indexer") continue;
    points.times.push(times[i] / 1000);
    points.values.push(heights[i]);
  }
  return points;
}
function timings(content, file) {
  const sheet = csv(content, file);
  if (!sheet) return [];
  const starts = sheet.numbers("start_ms"), durations = sheet.numbers("duration_ms"), phases = sheet.strings("phase"), plugins = sheet.strings("plugin");
  return Array.from({ length: Math.min(phases.length, plugins.length, starts.length, durations.length) }, (_, i) => ({ phase: phases[i], plugin: plugins[i], start: starts[i] / 1000, duration: durations[i] / 1000 }));
}
function breakdown(content, file) {
  const sheet = csv(content, file);
  if (!sheet) return [];
  const bytes = sheet.numbers("physical_bytes");
  return sheet.strings("component").slice(0, bytes.length).map((component, i) => [component, bytes[i]]).sort((a, b) => b[1] - a[1]);
}
function cycles(timed, end) {
  const starts = timed.filter((t) => t.phase === "import" && t.plugin === "indexer").map((t) => t.start);
  let computed = false;
  return starts.map((start, k) => {
    const until = Math.max(starts[k + 1] ?? end, start);
    const indexing = timed.filter((t) => t.phase === "compute" && t.plugin === "indexer" && t.start >= start && t.start < until).reduce((total, t) => total + t.duration, 0);
    const name = indexing * 2 >= until - start ? "indexing" : computed ? "catch-up" : ((computed = true), "compute");
    return { name, start, end: until, indexing };
  });
}
/** The indexer is left out; the UTXO history walk, which no plugin owns, says it is shared.
 * @returns {{plugins: [string, number, number | null][], total: [number, number | null] | null, legacy?: boolean}} the file lacks the counter columns */
function serialCompute(content, file) {
  const sheet = csv(content, file);
  const counts = sheet?.numbers("instructions");
  if (!counts?.length) return { plugins: [], total: null, legacy: sheet != null && !sheet.header.includes("instructions") };
  const cycles = sheet.numbers("cycles");
  const rows = sheet.strings("plugin").slice(0, counts.length).map((plugin, i) => [plugin, counts[i], cycles[i] ?? null]);
  const total = rows.find(([plugin]) => plugin === "total");
  return {
    plugins: rows.filter(([plugin]) => !["total", "unattributed", "indexer"].includes(plugin)).map(([plugin, ...rest]) => [plugin === "walk" ? "walk (shared)" : plugin, ...rest]).sort(([a], [b]) => order(a, b)).sort((a, b) => b[1] - a[1]),
    total: total ? [total[1], total[2]] : null,
  };
}
const DATA = join(import.meta.dir, "../website/benchmarks/data.js");
/** The first block of each year from 2010 (UTC), where a run's years split: the server's, kept in data.js for --check. @type {number[]} */
const YEARS = process.argv.includes("--check") ? (await import(DATA)).default.years : (await (await fetch("https://bitview.space/api/series/first_height/year1?start=1")).json()).data;

/** What a run's samples files hold, the parts of a run only its opening view needs: the series, their thinned curves
 * and the disk breakdown, with the tables the figures read. */
function sampled(folder, contents) {
  const at = (name) => `${folder}/${name}`;
  const [memory, io, cpu, disk] = ["memory.csv", "io.csv", "cpu.csv", "disk.csv"].map((name) => timeSeries(contents[name], at(name)));
  if (!memory.times.length) throw new Error("no memory samples");
  const samples = {
    height: progress(contents["progress.csv"], at("progress.csv")), memory: memory.column("physical_bytes"),
    cpu_user_ms: cpu.column("user_ms"), cpu_system_ms: cpu.column("system_ms"),
    read_bytes: io.column("read_bytes"), written_bytes: io.column("written_bytes"),
    disk_bytes: disk.column("physical_bytes"),
  };
  return {
    memory, io, cpu, disk, samples,
    curves: Object.fromEntries(Object.entries(samples).map(([key, points]) => [key, thin(points)])),
    breakdown: breakdown(contents["disk_breakdown.csv"], at("disk_breakdown.csv")),
  };
}

/** A run read from its files (`contents`: name to text, null when absent): its figures, which data.js holds for every
 * run, and what `sampled` reads. */
export function read(folder, contents) {
  const at = (name) => `${folder}/${name}`;
  const { memory, io, cpu, disk, samples, curves, breakdown } = sampled(folder, contents), heights = samples.height;
  const info = metadata(contents["metadata.txt"]), run = csv(contents["run.csv"], at("run.csv"));
  const timed = timings(contents["timings.csv"], at("timings.csv"));
  const ms = runPhase(run, "bootstrap")?.ms;
  const end = ms != null ? ms / 1000 : memory.times.at(-1);
  const peak = [["peak_physical_bytes", "peak footprint"], ["peak_resident_bytes", "peak resident"]].map(([column, name]) => [name, memory.max(column)]).find(([, bytes]) => bytes != null);
  const growth = (counters, column, scale = 1) => (counters.growth(column) == null ? null : round(counters.growth(column) / scale, 1));
  const bootstrap = cycles(timed, end);
  const firstCompute = bootstrap.find((c) => c.name !== "indexing")?.start ?? end;
  const indexingEnd_s = bootstrap[0]?.name === "indexing" ? firstCompute : 0;
  const facts = factsOf(info, folder);
  return {
    folder,
    files: RUN_FILES.filter((name) => contents[name] != null),
    ...facts,
    status: statusOf(run),
    duration_s: round(end, 1),
    indexingEnd_s,
    // The first height initial indexing logged (every 100th block): 0 on an empty data directory, null when the run
    // began with compute, the chain already indexed. Catch-up after compute doesn't count.
    indexed_from: indexingEnd_s > 0 ? heights.values[0] ?? null : null,
    // The height initial indexing reached, at most the chain's: what two runs are cut at to compare.
    tip: Math.min(facts.chain_height ?? Infinity, lastIndexed(heights, indexingEnd_s) ?? NaN),
    // When initial indexing from block 0 reached the first block of each year (YEARS), in seconds, up to its tip: the
    // run's splits, in every run's figures so the years draw without its curves.
    years: indexingEnd_s > 0 && heights.values[0] === 0 ? YEARS.map((height) => reached(heights, indexingEnd_s, height)).filter((t) => t != null).map((t) => round(t, 1)) : null,
    peak_memory: peak ? { name: peak[0], bytes: peak[1] } : null,
    memory_end: samples.memory.values.at(-1) ?? null,
    read_bytes: io.growth("read_bytes"),
    written_bytes: io.growth("written_bytes"),
    cpu_user_s: growth(cpu, "user_ms", 1000),
    cpu_system_s: growth(cpu, "system_ms", 1000),
    disk_bytes: disk.last("physical_bytes"),
    cycles: bootstrap.map((c) => ({ name: c.name, start: round(c.start, 1), end: round(c.end, 1), indexing: round(c.indexing, 1) })),
    from_zero: serialCompute(contents["serial_compute.csv"], at("serial_compute.csv")),
    recompute: runPhase(run, "serial_compute"),
    silent_payments: timed.some((t) => t.plugin === SILENT_PAYMENTS),
    samples, curves, breakdown,
  };
}
function factsOf(info, folder) {
  const said = (key) => info.get(key) || null;
  const number = (key) => (NUMBER.test(info.get(key) ?? "") ? Number(info.get(key)) : null);
  const cut = folder.indexOf("/");
  return {
    machine: cut < 0 ? folder : folder.slice(0, cut),
    label: cut < 0 ? "run" : folder.slice(cut + 1),
    started_at: startedAt(info),
    revision: said("revision"),
    build: said("build"),
    profile: said("profile"),
    dirty: info.get("dirty") === "true",
    host: { model: said("model"), cpu: said("cpu"), ram_bytes: number("ram_bytes"), storage: said("storage"), cores: number("parallelism"), os: said("target_os"), cache_bytes: number("cache_budget") },
    chain_height: number("chain_height"),
    // Resumed when the data directory already held plugin data: its time isn't a full sync's.
    resumed: info.get("start") === "resumed",
    // `locked=true` (appended by the driver that copied the recording): the only runs a wall time is held to.
    locked: info.get("locked") === "true",
    // Left out of the bests (the reason, else null): an absent key stays in.
    left_out:
      info.get("comparable") === "false"
        ? said("comparable_reason") ?? "comparable=false with no comparable_reason"
        : (number("rayon_threads") ?? Infinity) < number("parallelism")
          ? `rayon pool of ${number("rayon_threads")} threads on ${number("parallelism")} CPUs`
          : null,
    // What else ran beside a counted run, or was unlike the others, in a sentence for the page; absent: nothing.
    beside: said("beside"),
  };
}
/** A capacity recording (metadata.txt and capacity.csv, a load driver's). */
function readCapacity(folder, contents) {
  const sheet = csv(contents["capacity.csv"], `${folder}/capacity.csv`), info = metadata(contents["metadata.txt"]), run = factsOf(info, folder);
  if (!sheet) throw new Error("no capacity rows");
  if (!run.revision) throw new Error("metadata.txt names no revision");
  const rule = info.get("capacity_rule");
  if (!rule) throw new Error("metadata.txt names no capacity_rule");
  // A term missing or empty is NaN, so the run is left out by name.
  const terms = metadata(rule.replaceAll(" ", "\n")), term = (/** @type {string} */ key) => Number(terms.get(key) || NaN), p99Bound = term("p99_ms"), idleMin = term("idle_min");
  if (!(p99Bound > 0 && idleMin >= 0)) throw new Error(`capacity_rule names no p99_ms or idle_min: ${rule}`);
  const [modes, classes, moved] = ["mode", "class", "tip_moved"].map((name) => sheet.strings(name));
  const [rate, p50, p99, perCpu, driver, idle, n] = ["rate", "p50_ms", "p99_ms", "req_per_cpu_s", "driver_cpu_ms_per_req", "min_idle_pct", "n_at_best"].map((name) => sheet.numbers(name));
  return { ...run, rule, p99Bound, idleMin, cells: modes.map((mode, k) => ({ mode, name: classes[k], rate: rate[k], p50: p50[k], p99: p99[k], perCpu: perCpu[k], driver: driver[k], idle: idle[k], n: n[k], moved: moved[k] === "true" })) };
}

/** Why a run is short of a complete sync from block 0 into an empty data directory, in words; null for a whole sync.
 * Only whole syncs are recorded: build() refuses any other, and post.mjs keeps them off next. */
export const partial = (r) =>
  r.status !== "complete" ? (r.status ?? "no status") : r.resumed ? "resumed" : r.indexed_from == null ? "compute only" : r.indexed_from > 0 ? `indexed from block ${r.indexed_from.toLocaleString("en-US")}` : null;

/** Every machine with its runs, read in full (samples included), sorted. @param {string} root */
function build(root) {
  /** @type {Map<string, {name: string, skipped: string[], capacity: object[], runs: object[]}>} */
  const machines = new Map(), capacityOnly = new Set(), capacities = [];
  const machine = (name) => machines.get(name) ?? machines.set(name, { name, skipped: [], capacity: [], runs: [] }).get(name);
  const contents = (dir, names) => Object.fromEntries(names.map((name) => [name, existsSync(join(dir, name)) ? readFileSync(join(dir, name), "utf8") : null]));
  const skip = (m, folder, error) => (console.warn(`Skipping ${folder}: ${error.message}`), m.skipped.push(folder.slice(m.name.length + 1) || "run"));
  for (const dir of folders(root)) {
    const folder = relative(root, dir), files = new Set(readdirSync(dir));
    if (files.has("capacity.csv")) capacities.push([dir, folder]);
    if (!files.has("memory.csv")) continue;
    const m = machine(folder.split("/")[0]);
    let run;
    try {
      run = read(folder, contents(dir, RUN_FILES));
    } catch (error) {
      skip(m, folder, error);
      continue;
    }
    const short = partial(run);
    if (short) throw new Error(`${folder}: ${short}, not a whole sync from block 0; only whole syncs are recorded, so delete it`);
    m.runs.push(run);
  }
  for (const [dir, folder] of capacities) {
    const m = machines.get(folder.split("/")[0]);
    if (!m) {
      capacityOnly.add(folder.split("/")[0]);
      continue;
    }
    try {
      m.capacity.push(readCapacity(folder, contents(dir, ["metadata.txt", "capacity.csv"])));
    } catch (error) {
      skip(m, folder, error);
    }
  }
  for (const m of machines.values()) {
    m.runs.sort(byTime);
    m.capacity.sort(byTime);
    // The bests cut indexing at the lowest height every full sync of the pool reached.
    for (const run of m.runs.filter(isFull)) {
      const tips = poolOf(m.runs, run).map((r) => r.tip).filter(Number.isFinite), height = tips.length ? Math.min(...tips) : null;
      run.indexed = height == null ? null : [height, indexedAt(run, height)];
    }
  }
  // Only counted runs are ordered by build (the cards' bars), and only they are sure to be on a commit the repo holds:
  // a run of a commit next doesn't hold is left out, and many such commits are gone.
  const counted = [...machines.values()].flatMap((m) => m.runs.filter(isFull)), nameless = counted.find((r) => !r.revision);
  if (nameless) throw new Error(`${nameless.folder}: metadata.txt names no revision, so its build can't be placed`);
  return { capacityOnly: [...capacityOnly].sort(order), machines: [...machines.values()].sort((a, b) => order(a.name, b.name)), releases: releases(root), committed: committed(root, [...new Set(counted.map((r) => r.revision))]) };
}

/** Every folder under `dir`, sorted. @param {string} dir @returns {string[]} */
const folders = (dir) => readdirSync(dir, { withFileTypes: true }).filter((e) => e.isDirectory()).sort((a, b) => order(a.name, b.name)).flatMap((e) => [join(dir, e.name), ...folders(join(dir, e.name))]);
/** One item a line, so a post's diff is its own lines. */
const list = (items) => `[${items.map((item) => `\n${JSON.stringify(item)}`).join(",")}\n]`;

/** A curve as the page draws it: at most the page's POINTS (runs.js) samples, seconds and values as integers, in two columns, each number
 * the step from the one before (a third smaller gzipped; the page adds them up). */
const steps = (values) => values.map((v, i) => v - (values[i - 1] ?? 0));
const columns = (points) => [steps(points.map(([t]) => Math.round(t))), steps(points.map(([, v]) => Math.round(v)))];
const tenth = (v) => (v == null ? null : round(v, 1));
/** What the page shows of a run, by name: nothing of its machine's hostname, paths, volumes or build flags. The run a
 * machine opens on also carries its curves and disk breakdown. */
function shownRun(r, drawn, { releases, committed }) {
  const h = r.host;
  return {
    label: r.label, revision: r.revision, version: r.dirty ? null : releases.get(r.revision) ?? null, committed_at: committed.get(r.revision) ?? null, dirty: r.dirty, started_at: r.started_at, build: r.build, profile: r.profile,
    left_out: r.left_out, ...(r.beside && { beside: r.beside }), locked: r.locked, resumed: r.resumed, status: r.status, silent_payments: r.silent_payments,
    host: { model: h.model, cpu: h.cpu, ram_bytes: h.ram_bytes, cores: h.cores, storage: h.storage?.split(" ")[0] ?? null },
    chain_height: r.chain_height, tip: r.tip, indexed: r.indexed && [r.indexed[0], tenth(r.indexed[1])],
    duration_s: r.duration_s, indexingEnd_s: tenth(r.indexingEnd_s), years: r.years, cycles: r.cycles,
    peak_memory: r.peak_memory && { bytes: r.peak_memory.bytes }, memory_end: r.memory_end, disk_bytes: r.disk_bytes,
    read_bytes: r.read_bytes, written_bytes: r.written_bytes, cpu_user_s: r.cpu_user_s, cpu_system_s: r.cpu_system_s,
    from_zero: r.from_zero, recompute: r.recompute && { status: r.recompute.status },
    ...(drawn ? { breakdown: r.breakdown, curves: Object.fromEntries(Object.entries(r.curves).map(([key, points]) => [key, columns(points)])) } : {}),
  };
}
/** What the capacity tables show of a recording. */
const shownCapacity = (r) => ({ label: r.label, revision: r.revision, dirty: r.dirty, profile: r.profile, chain_height: r.chain_height, rule: r.rule, p99Bound: r.p99Bound, idleMin: r.idleMin, cells: r.cells });
/** website/benchmarks/data.js's text: a module, so the page's modules block preloads it in every browser. */
const dataText = ({ capacityOnly, machines, ...git }) =>
  `// Written by scripts/benches.mjs from benches/: run it, never edit this.\nexport default {"years":${JSON.stringify(YEARS)},"capacity_only":${JSON.stringify(capacityOnly)},"machines":[${machines.map((m) => `\n{"name":${JSON.stringify(m.name)},"skipped":${JSON.stringify(m.skipped)},"capacity":${list(m.capacity.map(shownCapacity))},"runs":${list(m.runs.map((r) => shownRun(r, r === shown(m.runs), git)))}}`).join(",")}\n]};\n`;
/** The newest full sync, `height,seconds` every 20,000 blocks to the last it indexed, then `0,` and its end. */
function wholeChain(machines) {
  const run = machines.flatMap((m) => m.runs.filter(isFull)).sort(byTime).at(-1), { times, values } = run.samples.height;
  const last = times.findLastIndex((t) => t < run.indexingEnd_s);
  const rows = times.map((t, i) => [values[i], t]).filter(([height], i) => i === last || (i < last && height % 20_000 === 0));
  return [...rows, [0, run.duration_s]].map(([height, t]) => `${height},${t.toFixed(1)}\n`).join("");
}

if (import.meta.main) {
  const args = process.argv.slice(2), check = args.includes("--check");
  const root = args.find((a) => a !== "--check") ?? join(import.meta.dir, "../benches");
  const benches = build(root), data = dataText(benches), gzipped = Bun.gzipSync(data, { level: 9 }).length, size = (n) => `${n.toLocaleString("en-US")} B`;
  let stale = false;
  for (const [name, text] of [["website/benchmarks/data.js", data], ["crates/bitview/src/whole_chain.csv", wholeChain(benches.machines)]]) {
    const path = join(root, "..", name);
    if (!check) await Bun.write(path, text);
    else if (!existsSync(path) || readFileSync(path, "utf8") !== text) {
      stale = true;
      console.error(`${path} is stale: run bun scripts/benches.mjs`);
    }
  }
  console.log(`website/benchmarks/data.js: ${size(data.length)}, ${size(gzipped)} gzipped (budget ${size(BUDGET)})`);
  if (gzipped > BUDGET) console.error(`website/benchmarks/data.js is ${size(gzipped - BUDGET)} over its gzipped budget: bake less of each run (dataText)`);
  if (stale || gzipped > BUDGET) process.exit(1);
}
