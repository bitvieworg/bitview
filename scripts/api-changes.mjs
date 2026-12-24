// What the release about to go changes for code written before it, for /changes/: the box code is pasted in, the search and
// the list of series all read what this writes. Once that release has its heading in docs/CHANGELOG.md, on a server that
// runs its build:
//
//   bun scripts/api-changes.mjs SERVER COMMIT     writes website/changes/names.txt, and the list in the page from it
//
// It can be run again, on another build too: it starts each time from the record git holds, the last release's, and never
// from what a run wrote. It stops, and writes nothing, when SERVER can't be read, runs another commit than COMMIT, or
// lacks a series that commit's own client has.
//
// names.txt holds every series, address, option and spelling a release since 0.12.2 had and today's server doesn't list as
// it was, one a line: was, now ("-": gone), do, multiply (old number times this is the new one), since, note, answers. `do`
// is what it asks of code: nothing (it answers with the same numbers), rename, convert (another unit), check (other
// numbers), stopped. `answers`: the release since which the old name is served beside the new one, where it's known.
// A series that lost one of its indexes has a line for that, `hashrate/week1`.
//
// The series, their indexes and the addresses of every release before are read from its JavaScript client, at its tag. One
// that SERVER no longer lists says its name now itself (Link: rel="canonical"), or is written as stopped, and said in the
// output to be read. What a server can't say goes in BY_HAND below: a new name the old one doesn't answer by, numbers that
// changed. A series that changes under a name it keeps is not seen.
//
// The release being made is the newest one docs/CHANGELOG.md dates, while nothing stands under Unreleased: rows marked `next`
// take its number. With notes still there (a release of the pages alone), it is the newest only until it has its tag, or at its
// tag, and `next` stays. It is held against the releases before it, never against its own tag.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { $ } from "bun";
import { releases } from "../website/changes/changelog.js";

/**
 * What the release after `after` did that no server says; once that release has its tag, its names.txt holds it. `changed`:
 * series that keep their name and give other numbers, by today's name, and what each is now. The page puts that note after
 * "changed on 5 May:", "is now NAME," and "It is also", so it goes on from any of them, and has no ";".
 * @type {{ after: string, rows: [was: string, now: string, todo: string, multiply: string, note: string][], changed: [names: RegExp, note: string][] }}
 */
const BY_HAND = {
  after: "2026.12.2",
  rows: [
    ["/api/mempool/recent", "/api/mempool/recent", "check", "", "value counts the fee too; what it was is value - fee"],
    ["/api/server/audit/{hash}", "-", "stopped", "", "/api/server/audits/{start} answers the audits of 100 blocks as text, a line each"],
  ],
  changed: [
    [/^tx_((fee|vsize)_(min|max|p10|p25|median|p75|p90)|effective_fee_rate_(p10|p25|median|p75|p90))$/, "the same by block, and over a period that of all its transactions, where it was that of its last block alone"],
    [/^(\w+_)?(active|sending|receiving|bidirectional)_address_count$/, "the same by block, and by day the number of different addresses, where an address in three blocks counted three times"],
    [/^hashrate$/, "0.0015% higher, and over more than a day the rate of the whole period, where it was that of its last 24 hours"],
    [/^(hashrate_sma_(1w|1m|2m|1y)|pool_\w+_hashrate_(1w|1m|1y))$/, "all the work of its window divided by the window's length, where days with more blocks counted for more (the network's is 0.45 to 0.75% lower on average since block 400,000), and empty until the chain is as old as the window"],
    [/^hashrate_(ath|drawdown)$/, "read from the 7-day average, which is all the week's work divided by its length, where it was read from the 24-hour estimate, whose high marks a lucky day"],
    [/^(price_(sma|ema)_\w+|mayer_multiple|pi_cycle_top(_line)?)$/, "made from daily closes, where it was made from every block's price, which weighs a day by how many blocks it had"],
    [/(^|_)cost_basis_by_(coin|dollar)_avg_ratio$/, "divided by the exact average cost, where that was rounded to the cent (over 5% off for some until August 2011, over 0.1% until June 2013)"],
    [/_density_in_(profit|loss)$|(^|_)(profit|loss)_0_to_10_percent_\w+$/, "split between profit and loss at the exact price, where it was split at the price rounded to four digits"],
    [/^patoshi_(supply(_usd)?|market_cap)$/, "without the first block's 50 BTC, which can never be spent"],
  ],
};
/** Rows that correct the record of a release already out, set at each run: one that holds them already stays as it is. @type {Row[]} */
const CORRECTED = [
  ["/api/metric/{metric}/{index}", "/api/series/{metric}/{index}/data", "check", "", "0.13.0", "the values alone, as before, where /api/series/{metric}/{index} answers an object around them"],
  ["/api/metrics/bulk", "/api/series/bulk", "check", "", "0.13.0", "an object for each series, its values in data, where there was a list of values"],
  ["/api/vecs/query", "/api/series/bulk", "check", "", "0.13.0", "an object for each series, its values in data, where there was a list of values; one series alone is /api/series/{series}/{index}/data"],
  ["/api/vecs/{variant}", "/api/series/{series}/{index}/data", "check", "", "0.13.0", "the series first and the index after it, where it was {index}-to-{series}"],
];
/** The page lists the names of the releases after this one: this one's and those before say theirs in their notes. */
const LISTED_AFTER = "2026.12.2";
const REPO = join(dirname(fileURLToPath(import.meta.url)), ".."), NAMES = "website/changes/names.txt", PAGE = "website/changes/index.html";
const [server, commit] = process.argv.slice(2), AT_ONCE = 8;
if (!commit) stop("Name the server and the commit it runs: bun scripts/api-changes.mjs https://m4-N.bitview.space COMMIT");
const git = (/** @type {string[]} */ ...args) => $`git -C ${REPO} ${args}`.quiet().text().then((/** @type {string} */ text) => text.replace(/\n$/, ""));

/** Says why, a line each, and stops. @param {string[]} reasons @returns {never} */
function stop(...reasons) {
  console.error([...reasons, "Nothing was written."].join("\n"));
  process.exit(1);
}
const ask = (/** @type {string} */ path) => fetch(server.replace(/\/$/, "") + path).catch((error) => stop(`${server}${path}: ${error.message}`));
/** @param {string} path */
async function get(path) {
  const answer = await ask(path);
  return answer.ok ? answer.json() : stop(`${server}${path}: ${answer.status}`);
}

/** @typedef {{ name: string, indexes: Iterable<string> }} Series */
/** Every series in a tree of them, a client's or the server's. @param {any} node @param {Set<any>} [walked] @returns {Generator<Series>} */
function* within(node, walked = new Set()) {
  if (!node || typeof node !== "object" || walked.has(node)) return;
  walked.add(node);
  if (typeof node.name === "string" && (node.by || node.indexes)) return void (yield { name: node.name, indexes: node.by ? Object.keys(node.by) : node.indexes });
  for (const key of Object.getOwnPropertyNames(node)) yield* within(node[key], walked);
}
/** The JavaScript client as it was at a commit: its series, and its text. @param {string} at */
async function client(at) {
  const folder = join(REPO, "target/changes", at), file = join(folder, "modules/bitview-client/index.js");
  await $`mkdir -p ${folder} && git -C ${REPO} archive ${at} modules/bitview-client | tar x -C ${folder}`.quiet();
  const { BitviewClient } = await import(pathToFileURL(file).href);
  return { series: [...within(new BitviewClient("http://localhost").series)], text: readFileSync(file, "utf8") };
}

// ── Today, from the server ──

const build = await git("rev-parse", `${commit}^{commit}`), runs = await get("/version");
if (!/^[\da-f]{7,}(-debug)?$/.test(runs) || !build.startsWith(runs.replace("-debug", ""))) stop(`${server} runs ${runs}, not ${build.slice(0, 7)}`);
const first = await get("/api/series/list?per_page=1000&page=0");
const pages = await Promise.all(Array.from({ length: first.max_page }, (_, n) => get(`/api/series/list?per_page=1000&page=${n + 1}`)));
/** @type {Set<string>} */
const today = new Set([first, ...pages].flatMap((page) => page.series));
/** @type {Map<string, Set<string>>} */
const indexes = new Map();
for (const { name, indexes: its } of within(await get("/api/series"))) indexes.set(name, new Set([...(indexes.get(name) ?? []), ...its]));
const shape = (/** @type {string} */ path) => path.replace(/\{[^}]+\}/g, "{}"), served = new Set(Object.keys((await get("/openapi.json")).paths).map(shape));

/** What the server says of each name it retired: why, and what to ask for instead. @type {Map<string, string>} */
const retired = new Map();
/** The name a series answers under now, of one that isn't listed; undefined if it doesn't answer. @param {string} name */
async function canonical(name) {
  const answer = await ask(`/api/series/${name}`), text = await answer.text();
  if (answer.status === 404) {
    const { code, message } = JSON.parse(text).error;
    if (code === "series_retired") retired.set(name, message.slice(message.indexOf(": ") + 2).replace(/\.$/, ""));
    return;
  }
  const now = answer.headers.get("link")?.match(/\/api\/series\/([a-z\d_]+)[^>]*>;\s*rel="canonical"/)?.[1];
  return answer.ok && now ? now : stop(`${server}/api/series/${name}: ${answer.status}, with no name of its own in Link`);
}

// ── The releases before, and the record of the last one ──

const written = releases(readFileSync(join(REPO, "docs/CHANGELOG.md"), "utf8")), numbers = written.flatMap(({ version }) => version?.slice(1) ?? []);
/** Every release since 0.12.2, oldest first. */
const since = numbers.slice(0, numbers.indexOf("0.12.2") + 1).reverse(), newest = /** @type {string} */ (since.at(-1));
const tags = async (/** @type {string[]} */ ...which) => new Set((await git("tag", ...which)).split("\n")), tagged = await tags("--list", "v*");
const waiting = written.some((release) => !release.version && (release.groups.length || release.said.length));
const made = !waiting || !tagged.has(`v${newest}`) || (await tags("--points-at", "HEAD")).has(`v${newest}`);
/** Those before the one being made. */
const out = made ? since.slice(0, -1) : since, last = /** @type {string} */ (out.at(-1)), untagged = out.filter((release) => !tagged.has(`v${release}`));
if (untagged.length) stop(...untagged.map((release) => `docs/CHANGELOG.md: v${release} has a heading and no tag`));
const next = waiting ? "next" : newest;
if (!out.includes(BY_HAND.after)) stop(`BY_HAND is of the release after ${BY_HAND.after}: docs/CHANGELOG.md has no such release before the one being made`);

/** @typedef {[was: string, now: string, todo: string, multiply: string, since: string, note: string, answers?: string]} Row */
// (v2026.12.2 is older than names.txt: its record is the file as it was first committed.)
const held = await git("ls-tree", "--name-only", `v${last}`, NAMES) ? `v${last}` : await git("log", "-1", "--diff-filter=A", "--format=%H", "--", NAMES);
const [head, ...lines] = (await git("show", `${held}:${NAMES}`)).split("\n");
/** @type {Map<string, Row>} */
const rows = new Map(lines.map((line) => [line.slice(0, line.indexOf("\t")), /** @type {Row} */ (line.split("\t"))]));
const isSeries = (/** @type {string} */ name) => /^[a-z\d_]+$/.test(name);
for (const row of rows.values()) if (row[4] === "next") row[4] = next;
for (const [was, now, todo, multiply, note] of BY_HAND.rows) {
  if (BY_HAND.after === last) rows.set(was, [was, now, todo, multiply, next, note]);
  else if (!rows.has(was)) stop(`${was}: BY_HAND is of the release after ${BY_HAND.after}, and the last one is ${last}`);
}
for (const row of CORRECTED) rows.set(row[0], row);

/** The first release each series was in, and the last that had it by each index. @type {Map<string, { from: string, by: Map<string, string> }>} */
const seen = new Map();
/** The addresses a client called. @type {Set<string>} */
const called = new Set();
for (const release of out) {
  const { series, text } = await client(`v${release}`);
  for (const [, path] of text.matchAll(/Endpoint: `(?:GET|POST) (\/api\/[^`?]+)/g)) called.add(path);
  for (const { name, indexes } of series) {
    const { from, by } = seen.get(name) ?? { from: release, by: new Map() };
    seen.set(name, { from, by });
    for (const index of indexes) by.set(rows.get(`index=${index}`)?.[1].slice("index=".length) ?? index, release);
  }
}

// ── Each name, today ──

const own = new Set((await client(build)).series.map(({ name }) => name));
/** The name each one the server doesn't list answers by, of the build's own, the releases' and the record's. @type {Map<string, string | undefined>} */
const answers = new Map();
const asked = [...new Set([...own, ...seen.keys(), ...[...rows.values()].filter(([was, , todo]) => isSeries(was) && todo !== "stopped").map(([was]) => was)])].filter((name) => !today.has(name));
let at = 0;
await Promise.all(Array.from({ length: AT_ONCE }, async () => {
  while (at < asked.length) {
    const name = asked[at++], now = await canonical(name);
    if (!now && own.has(name)) stop(`${server} lists ${today.size} series and doesn't serve ${name}, which the client of ${runs} has: is it still starting?`);
    answers.set(name, now);
  }
}));

/** What stopped with this release, the earlier names that stopped answering, and what a person must settle. @type {string[]} */
const stopped = [], lost = [], unsettled = [];
const drop = (/** @type {string} */ name, /** @type {string} */ why, at = next, note = "") => {
  rows.set(name, [name, "-", "stopped", "", at, note]);
  if (at === next) stopped.push(`${name}: ${why}`);
};
for (const [name, now] of answers) {
  const row = rows.get(name);
  // (An old spelling this build alone answers: no code before it can hold it.)
  if (!row && !seen.has(name)) continue;
  if (now && !row) rows.set(name, [name, now, "nothing", "", next, "", next]);
  else if (now && row) {
    row[1] = now;
    // (Only a name whose numbers never changed asks nothing by answering again.)
    if (row[2] !== "nothing") row[6] ??= next;
    if (row[2] === "rename") row[2] = "nothing";
  } else if (!row || row[1] === name) drop(name, "gone", next, retired.get(name));
  else if (row[2] === "nothing" || row[6]) {
    lost.push(`${name}: an earlier name of ${row[1]}, answers no more`);
    row.length = 6;
    if (row[2] === "nothing") row[2] = "rename", row[4] = next;
  }
}
for (const row of [...rows.values()]) {
  const [was, , todo] = row;
  if (todo === "stopped" && (today.has(was) || answers.get(was))) unsettled.push(`${was} is served, and its row says it stopped`);
  // (Renamed again since: the name it leads to now, by the record or by the server.)
  for (let hops = 0; isSeries(row[1]) && !today.has(row[1]); hops++) {
    const by = rows.get(row[1]), now = by?.[1] ?? answers.get(row[1]);
    if (hops > 9) stop(`${was} leads to ${row[1]}, round and round`);
    if (!now || now === "-") { drop(was, `renamed to ${row[1]} before, which is gone`, row[4]); break; }
    // (What the later one asks of code, the earlier one does too; both at once is a person's to word.)
    if (by && by[2] !== "rename" && by[2] !== "nothing") {
      if (row[2] === "rename") [, , row[2], row[3], row[4], row[5]] = by;
      else unsettled.push(`${was} is ${todo} to ${row[1]}, which is ${by[2]} to ${now}`);
    }
    row[1] = now;
  }
}
for (const [names, note] of BY_HAND.changed) {
  let found = false;
  for (const [name, { from }] of seen) {
    const row = rows.get(name), now = row?.[1] ?? name;
    if (!names.test(now) || since.indexOf(from) > since.indexOf(BY_HAND.after)) continue;
    found = true;
    if (BY_HAND.after !== last) row?.[5].includes(note) || stop(`${names}: BY_HAND is of the release after ${BY_HAND.after}, the last one is ${last}, and its record doesn't say it of ${name}`);
    else if (row?.[2] === "convert") row[5] += `; ${note}`;
    // (An old name's line is dated by the release that stopped it.)
    else rows.set(name, [name, now, "check", "", row && now !== name ? row[4] : next, note, ...(answers.get(name) ? [row?.[6] ?? next] : [])]);
  }
  if (!found) stop(`${names}: BY_HAND says it changed, and no release has such a series`);
}
for (const [name, { by }] of seen) {
  const now = rows.get(name)?.[1] ?? name, its = indexes.get(now);
  // (One its later name had too is told by that name's line.)
  if (its) for (const [index, release] of by) if (index && !its.has(index) && !rows.has(`${name}/${index}`) && (now === name || !seen.get(now)?.by.has(index))) {
    drop(`${name}/${index}`, "gone", out[out.indexOf(release) + 1] ?? next, `by ${its.has("day1") ? "day1" : [...its][0]} it still answers`);
  }
}
for (const path of called) if (!served.has(shape(path)) && !rows.has(path)) drop(path, "gone");
if (unsettled.length) stop(...unsettled, `To settle in BY_HAND, in scripts/api-changes.mjs: ${unsettled.length}`);

// ── Written ──

const table = [head, ...[...rows.values()].sort((a, b) => (a[0] < b[0] ? -1 : 1)).map((row) => row.join("\t"))].join("\n") + "\n";
const recent = (/** @type {string | undefined} */ release) => release === "next" || since.indexOf(release ?? "") > since.indexOf(LISTED_AFTER);
/** What each release after LISTED_AFTER did to the series, as the page lists it. `answers`: 1 where the old id still does. @type {Record<string, [was: string, now: string, multiply: number, note: string, answers: 0 | 1][]>} */
const listed = {};
for (const [was, now, , multiply, release, note, answers] of rows.values()) {
  const at = [answers, release].find(recent);
  if (at && /^[a-z\d_]+(\/[a-z\d_]+)?$/.test(was)) (listed[at] ??= []).push([was, now, Number(multiply || 1), note, answers ? 1 : 0]);
}
const html = readFileSync(join(REPO, PAGE), "utf8"), list = html.match(/const NAMES = .*;/)?.[0] ?? stop(`${PAGE} has no NAMES list`);
const files = [[NAMES, table], [PAGE, html.replace(list, () => `const NAMES = ${JSON.stringify(listed)};`)]].filter(([file, text]) => readFileSync(join(REPO, file), "utf8") !== text);

if (stopped.length) console.log(`${stopped.join("\n")}\nGone with ${next}: ${stopped.length}`);
if (lost.length) console.log(`${lost.join("\n")}\nEarlier names meant to answer for good, that don't: ${lost.length}`);
const count = (/** @type {(row: Row) => unknown} */ which) => [...rows.values()].filter(which).length.toLocaleString("en-US");
const kinds = (/** @type {(row: Row) => unknown} */ which) => ["nothing", "rename", "convert", "check", "stopped"].map((todo) => `${todo} ${count((row) => row[2] === todo && which(row))}`).join(", ");
console.log(`${next}, on ${server}, which runs ${runs}: ${today.size.toLocaleString("en-US")} series listed\n  the record: ${kinds(() => true)}\n  since ${next}: ${kinds((row) => row[4] === next)}\n  old names that answer again, or still, since ${next}: ${count((row) => row[6] === next)}`);
for (const [file, text] of files) writeFileSync(join(REPO, file), text);
console.log(files.length ? `Wrote ${files.map(([file]) => file).join(", ")}` : "Both files hold this already");
