// What the release about to go changes for code written before it, for /changes/: the box code is pasted in, the search and
// the list of series all read what this writes. Once that release has its heading in docs/CHANGELOG.md, on a server that
// runs its build:
//
//   bun scripts/api-changes.mjs SERVER COMMIT     writes website/changes/names.txt, and the list in the page from it
//
// It can be run again, on another build too: it starts each time from the record git holds, the last release's, and takes one
// thing from COMMIT's own: the row of a name it says stopped that leads to a series again, put right by hand. It stops, and
// writes nothing, when SERVER can't be read, runs another commit than COMMIT, or lacks a series that commit's own client has.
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
// changed (in CHANGED, those v0.13.0 did). A series that changes under a name it keeps is not seen.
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
  after: "2026.12.4",
  rows: [],
  changed: [
    [/^op_return_((bare_hash|bitproof|blockstack|colu|eternity_wall|komodo|stacks|text|unknown|veriblock)_|protocol$)/, "told apart by stricter rules: Bitproof by its own marker, swap memos and readable text as text"],
    [/^relative_(height|time)_locktime_tx_count/, "without locks of zero length, which hold nothing"],
  ],
};
/**
 * What v0.13.0 did to the numbers of v0.12.2's series, by the names they had: the first record took it from a month's
 * values, and is corrected by this; one that holds it already stays as it is. The page and the server write the note after
 * "X is now Y, ". `suspected`: why the numbers may have changed, where nobody compared the two.
 * @type {{ names: RegExp, note?: string, suspected?: string }[]}
 */
const CHANGED = [
  // (Where two fit, the last note stands, or else the first suspicion.)
  { names: /^op_return_/, suspected: "some protocols are recognized another way, and coinbase transactions are in no policy" },
  { names: /(^|_)(awake|dormant|wakefulness|mobile|immobile|mobility|coindays_consumed|spending_rate|spending_exposure|coinflow)(_|$)/, suspected: "ages weigh differently where few coins moved" },
  { names: /^(p2ms|unknown_outputs)_/, suspected: "bare multisig is recognized by stricter rules" },
  { names: /_prevout_share_/, suspected: "most of these shares differ" },
  { names: /^(nonstandard_count|tx_count_(sighash_\w+|inscription|fake_\w+|p2ms))(_|$)/, suspected: "scripts are read by stricter rules" },
  { names: /_delta_(24h|1w|1m|1y)(_|$)/, note: "counted from the value before the window, so its first block is in it" },
  { names: /(^|_)(pct|p)\d+(_|$)|_median(_|$)/, note: "ranked another way, or over prices rounded another way" },
  { names: /^(block_(size|vbytes|weight)|fees?|effective_fee_rate|\w+_count|tx_vsize)_(median|pct\d+)(?!.*_(usd|cents)$)/, note: "ranked another way" },
  { names: /rarity_meter/, note: "read from other models, its percentiles at their outer edge" },
  { names: /^addrs_\w+_(transfer_volume|realized_(profit|loss)|net_realized_pnl)(_|$)/, note: "computed with an address's spends in their order, so some count in another balance band" },
  { names: /_in_(loss|profit)_(lth_)?(supply|realized_cap)(_|$)/, note: "computed with its edges placed exactly" },
  { names: /(^|_)avg_addr_amount(_|$)/, note: "computed exactly, no longer cut to whole sats" },
  { names: /^price_[se]ma_/, note: "averaged from the first exchange price on, in August 2010, without the zeros before it" },
  { names: /^fees_average_\w+_(usd|cents)$/, note: "averaged over the blocks with a price alone" },
  { names: /^(input_count_(average|cumulative|sum)|inputs_per_sec)(_|$)/, note: "counted without the coinbase's input" },
  { names: /^(input_from|output_to)_(reused|respent)_addr_(count|share)(_|$)/, note: "counted over addresses alone, P2A no longer one of them" },
  { names: /^((reused|respent|exposed)_addr_supply_share|addrs_\w+_supply_dominance)(_|$)/, note: "a share of what addresses hold, no longer of all coins" },
  { names: /^(aviv_ratio|total_sigop_cost|unspendable_supply)(_|$)/, note: "computed another way" },
];
/** Rows that correct the record of a release already out, set at each run: one that holds them already stays as it is. @type {Row[]} */
const CORRECTED = [
  ["price_ohlc", "price_ohlc", "check", "", "2026.12.4", "null before the first price, on 16 August 2010, where it was four zeros. Before 0.13.0 it gave objects, not arrays"],
  ["/api/mempool-blocks/{index}", "/api/mempool-blocks/{index}", "check", "", "0.14.0", "of each transaction its txid, fee, vsize and values alone: /api/tx/{txid} has the rest"],
  ["/api/mempool-blocks/{index}/diff/{since}", "/api/mempool-blocks/{index}/diff/{since}", "check", "", "0.14.0", "of each transaction its txid, fee, vsize and values alone: /api/tx/{txid} has the rest"],
  ["/api/metric/{metric}/{index}", "/api/series/{metric}/{index}/data", "check", "", "0.13.0", "the values alone, as before, where /api/series/{metric}/{index} answers an object around them"],
  ["/api/metrics/bulk", "/api/series/bulk", "check", "", "0.13.0", "an object for each series, its values in data, where there was a list of values"],
  ["/api/vecs/query", "/api/series/bulk", "check", "", "0.13.0", "an object for each series, its values in data, where there was a list of values; one series alone is /api/series/{series}/{index}/data"],
  ["/api/vecs/{variant}", "/api/series/{series}/{index}/data", "check", "", "0.13.0", "the series first and the index after it, where it was {index}-to-{series}"],
];
const HASHRATE = "each block of the last 24 hours counted at its own difficulty, no longer all at the newest one's";
/** `HASHRATE` in a block's own figure (40,000 blocks compared), and in what is made from many. */
const FOR_A_DAY = `${HASHRATE}: the same but for a day after each difficulty change, 7 blocks in 100, which differ by up to the size of that change (28% in July 2021)`, A_LITTLE = `${HASHRATE}: the two differ a little`;
const MOBILITY = "each coin counted by its mobility, as it is worked out today";
/** Today's balance bands that make up one of v0.12.2's sums. */
const UNDER_1_BTC = ["1_to_10", "10_to_100", "100_to_1k", "1k_to_10k", "10k_to_100k", "100k_to_1m", "1m_to_10m", "10m_to_100m"].map((band) => `${band}_sats`), OVER_10K_BTC = ["10k_to_100k_btc", "over_100k_btc"];
const sum = (/** @type {string[]} */ bands, /** @type {string} */ of) => bands.map((band) => `balance_${band}_${of}`).join("+");
const BY_PERIOD = "for a day or longer, taken over all the period's transactions, no longer its last block's";
/**
 * What a series the first record says stopped is today, by its name then: a series, or what one request computes from today's.
 * @type {[was: RegExp, now: string, todo: string, multiply: string, note: string][]}
 */
const FOUND = [
  [/^hash_rate$/, "hashrate", "check", "", FOR_A_DAY],
  [/^hash_rate(_sma_\w+|_ath|_drawdown)$/, "hashrate$1", "check", "", A_LITTLE],
  [/^hash_(price|value)_phs$/, "hash_$1", "check", "", FOR_A_DAY],
  [/^hash_price_ths$/, "hash_price", "convert", "1000", `dollars per TH/s to dollars per PH/s; ${FOR_A_DAY}`],
  [/^hash_value_ths$/, "hash_value", "convert", "1000", `satoshis per TH/s to satoshis per PH/s; ${FOR_A_DAY}`],
  [/^(fee|effective_fee_rate)_median$/, "tx_$1_median", "check", "", BY_PERIOD],
  [/^(fee|effective_fee_rate)_pct(\d+)$/, "tx_$1_p$2", "check", "", BY_PERIOD],
  [/^price_cagr_(\d+)y$/, "-", "stopped", "", `${computed("((1+price_return_$1y/100)^(1/$1)-1)*100")}: its return is from the last price before the period, no longer the first one in it. In the last two years the two are a few hundredths of a point apart on most days, 2 at most`],
  [/^class_2009_sopr_24h$/, "-", "stopped", "", "it divided by what the coins had cost, and Bitcoin had no price in 2009, so there is nothing to divide by"],
  [/^class_(\d+)_sopr_24h$/, "-", "stopped", "", computed("vintage_$1_transfer_volume_sum_24h_usd/vintage_$1_value_destroyed_sum_24h")],
  [/^epoch_(\d+)_sopr_24h$/, "-", "stopped", "", computed("halving_epoch_$1_transfer_volume_sum_24h_usd/halving_epoch_$1_value_destroyed_sum_24h")],
  [/^thermo_cap_multiple$/, "-", "stopped", "", computed("market_cap/thermo_cap")],
  [/^((?:lth_|sth_)?)sopr$/, "-", "stopped", "", "one request has it, `/api/series/bulk?series=$1sopr_1w,$1sopr_1m,$1sopr_1y&index=height&start=-1000`: it was these three together, over a week, a month and a year"],
  // (A group of all coins older than an age: its 15-year sibling kept its numbers, and these are its sums of the same bands.)
  [/^utxos_over_((?:[1-8]|10|12)y)_old_realized_(profit|loss)((?:_cumulative|_sum_(?:24h|1w|1m|1y))?)$/, "age_over_$1_realized_$2$3", "rename", "", ""],
  [/^utxos_over_((?:[1-8]|10|12)y)_old_realized_(profit|loss)((?:_cumulative|_sum_(?:24h|1w|1m|1y))?)_cents$/, "age_over_$1_realized_$2$3", "convert", "0.01", "cents to dollars"],
  [/^utxos_over_((?:[1-8]|10|12)y)_old_realized_loss_neg$/, "-", "stopped", "", "it was age_over_$1_realized_loss with a minus sign, and that one is served"],
  [/^max_days_between_price_ath$/, "days_between_price_ath_max", "check", "", "null before the first price, where it was 0"],
  [/^bedrock_coinflow_cost_basis_per_(coin|dollar)_pct50$/, "mobile_cost_basis_by_$1_median", "check", "", MOBILITY],
  [/^bedrock_coinflow_cost_basis_per_(coin|dollar)_pct0?(\d+)$/, "mobile_cost_basis_by_$1_p$2", "check", "", MOBILITY],
  ...[["under_1btc", UNDER_1_BTC], ["over_100btc", OVER_10K_BTC.concat("1k_to_10k_btc", "100_to_1k_btc")], ["over_1k_btc", OVER_10K_BTC.concat("1k_to_10k_btc")], ["over_10k_btc", OVER_10K_BTC]].flatMap(([was, bands]) => /** @type {typeof FOUND} */ ([
    [new RegExp(`^addrs_${was}_(supply|realized_cap)$`), "-", "stopped", "", computed(sum(bands, "$1"))],
    [new RegExp(`^addrs_${was}_(realized_(?:profit|loss)_sum_(?:24h|1w|1m|1y))$`), "-", "stopped", "", `${computed(sum(bands, "$1"))}: today's are worked out with an address's spends in their order, so some count in another balance band`],
    [new RegExp(`^addrs_${was}_(supply_delta_(?:24h|1w|1m|1y))$`), "-", "stopped", "", `${computed(sum(bands, "$1"))}, which can differ a little from the old number`],
  ])),
  [/^addrs_under_1btc_addr_count$/, "-", "stopped", "", `${computed(sum(UNDER_1_BTC, "address_count"))}, and \`balance_0_sats_address_count\` has the few hundred whose coins are of 0 sats`],
];
/** @param {string} formula */
function computed(formula) {
  return `one request computes it, \`/api/series/compute?formula=${formula.replaceAll("+", "%2B")}&index=day1\``;
}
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
const record = async (/** @type {string} */ at) => (await git("show", `${at}:${NAMES}`)).split("\n").map((line) => /** @type {Row} */ (line.split("\t")));
const [head, ...lines] = await record(held), rows = new Map(lines.map((row) => [row[0], row]));
// (Asked of the list, not of the old name: one in another unit is refused, and leads there all the same.)
for (const row of await record(build)) if (rows.get(row[0])?.[2] === "stopped" && today.has(row[1])) rows.set(row[0], row);
const isSeries = (/** @type {string} */ name) => /^[a-z\d_]+$/.test(name);
for (const row of rows.values()) for (const at of [4, 6]) if (row[at] === "next") row[at] = next;
for (const [was, now, todo, multiply, note] of BY_HAND.rows) {
  if (BY_HAND.after === last) rows.set(was, [was, now, todo, multiply, next, note]);
  else if (!rows.has(was)) stop(`${was}: BY_HAND is of the release after ${BY_HAND.after}, and the last one is ${last}`);
}
for (const row of CORRECTED) rows.set(row[0], row);
for (const [was, , todo] of rows.values()) {
  const found = todo === "stopped" && FOUND.find(([names]) => names.test(was));
  if (found) rows.set(was, [was, was.replace(found[0], found[1]), found[2], found[3], "0.13.0", was.replace(found[0], found[4])]);
}

// The first record learned each balance band's new name from values that matched, and where none did it has the whole band
// stopped. Every band is computed alike, between the same edges in both, so each series of such a band that today's server
// lists is told what another band's is.
const BAND = /^addrs_(0sats|\d+[a-z_]*?(?:sats?|btc)_to_\d+[a-z_]*?(?:sats?|btc))_(.+)$/;
const bandRows = [...rows.values()].flatMap((row) => {
  const [, band, measure] = row[0].match(BAND) ?? [];
  return band ? [{ row, band, measure }] : [];
});
const told = new Set(bandRows.filter(({ row }) => row[1] !== "-").map(({ band }) => band));
/** Today's band by its former name: `0sats` is `0_sats`, `100sats_to_1k_sats` is `100_to_1k_sats`. */
const bandNow = (/** @type {string} */ band) => band.replace(/^0sats$/, "0_sats").replace(/sats?(?=_to_\w+_sats$)/, "");
/** What a told band's series of each measure is now, its name without the band. */
const measures = new Map(bandRows.filter(({ row }) => row[1] !== "-").map(({ row, measure }) => [measure, /** @type {const} */ ([row, row[1].replace(/^balance_\d+[kmb]?_to_\d+[kmb]?_(?:sats|btc)_/, "")])]));
for (const { row, band, measure } of bandRows) {
  const like = !told.has(band) && measures.get(measure);
  if (!like) continue;
  const [[, , todo, multiply, release, note], measureNow] = like, now = `balance_${bandNow(band)}_${measureNow}`;
  if (today.has(now)) rows.set(row[0], [row[0], now, todo === "nothing" ? "rename" : todo, multiply, release, note]);
}

const KINDS = ["nothing", "rename", "convert", "check", "stopped"], ANOTHER = "computed another way";
for (const row of rows.values()) {
  const [was, now, todo, multiply, release, note] = row;
  if (row.length < 6 || row.length > 7 || !KINDS.includes(todo)) stop(`${NAMES}: not a row: ${row.join("\t")}`);
  // (v0.13.0 had these fees in bitcoin already.)
  if (release === "0.14.0" && note === "satoshis to bitcoin") [row[2], row[3], row[5]] = ["rename", "", ""];
  // (Said from a month's values alone: cents rounded where they were cut, or a price corrected since, are the same
  // calculation. One that changed is in CHANGED. A name that is kept refuses nobody, and keeps its note, as its copies in
  // another unit do.)
  const said = note.split("; ");
  if (was === now || !said.includes(ANOTHER) || (multiply && rows.get(now)?.[5].includes(ANOTHER)) || CHANGED.some(({ names }) => names.test(was))) continue;
  row[5] = said.filter((it) => it !== ANOTHER).join("; ");
  if (todo === "check" && !row[5]) row[2] = "rename";
}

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

/** Whether a note says anything of a series: one on its periods is nothing to a series no release had by any. @param {string} name @param {string} note */
const concerns = (name, note) => !note.startsWith("the same by block, and ") || [...seen.get(name).by.keys()].some((index) => index !== "height");
for (const [name, row] of rows) {
  const said = row[5].split("; "), left = seen.has(name) ? said.filter((note) => concerns(name, note)) : said;
  if (left.length === said.length) continue;
  row[5] = left.join("; ");
  if (row[2] === "check" && !left.length) row[2] = "rename";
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
    if (!now) stop(`${was} is now ${row[1]}, which no release had and ${server} doesn't serve`);
    if (now === "-") { drop(was, `renamed to ${row[1]} before, which is gone`, row[4], by?.[5]); break; }
    // (What the later one asks of code, the earlier one does too; both at once is a person's to word.)
    if (by && by[2] !== "rename" && by[2] !== "nothing") {
      if (row[2] === "rename") [, , row[2], row[3], row[4], row[5]] = by;
      else unsettled.push(`${was} is ${todo} to ${row[1]}, which is ${by[2]} to ${now}`);
    }
    row[1] = now;
  }
}
for (const [name, { from }] of seen) {
  const row = rows.get(name), changed = CHANGED.filter(({ names }) => names.test(name));
  // (A name that is kept and changed again since says that alone.)
  if (from !== since[0] || !changed.length || row?.[2] === "stopped" || (row?.[1] === name && since.indexOf(row[4]) > since.indexOf("0.13.0"))) continue;
  const said = row?.[5] ? row[5].split("; ") : [], unit = row?.[3] ? said.splice(0, 1) : [], known = changed.findLast(({ note }) => note)?.note;
  // (A suspicion is said where nothing is known: beside another unit, or in place of a rename.)
  if (!known && (!row || said.includes(ANOTHER) || (row[1] === name && !row[3]))) continue;
  const note = known ?? `not compared with the old one: ${changed[0].suspected}`;
  const words = [...unit, note, ...said.filter((it) => it !== ANOTHER && it !== note)].join("; ");
  // (Dated by the release that stopped the old name, where one did.)
  if (row?.[3] || row?.[2] === "check") row[5] = words;
  else rows.set(name, /** @type {Row} */ ([name, row?.[1] ?? name, "check", "", row?.[2] === "rename" ? row[4] : "0.13.0", words, ...(answers.get(name) ? [row?.[6] ?? next] : [])]));
}
for (const [names, note] of BY_HAND.changed) {
  let found = false;
  for (const [name, { from }] of seen) {
    const row = rows.get(name), now = row?.[1] ?? name;
    if (!names.test(now) || since.indexOf(from) > since.indexOf(BY_HAND.after) || !concerns(name, note)) continue;
    found = true;
    if (BY_HAND.after !== last) row?.[5].includes(note) || stop(`${names}: BY_HAND is of the release after ${BY_HAND.after}, the last one is ${last}, and its record doesn't say it of ${name}`);
    // (Beside its unit, and what an earlier release did to a renamed one.)
    else if (row && (row[3] || (now !== name && row[5]))) row[5] += `; ${note}`;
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

// (In the names' order, on the page too: the server's answers come in another one each time.)
const sorted = [...rows.values()].sort((a, b) => (a[0] < b[0] ? -1 : 1)), table = [head, ...sorted].map((row) => row.join("\t")).join("\n") + "\n";
const recent = (/** @type {string} */ release) => release === "next" || since.indexOf(release) > since.indexOf(LISTED_AFTER);
/** What each release after LISTED_AFTER did to the series, as the page lists it. `answers`: 1 where the old id still does. @type {Record<string, [was: string, now: string, multiply: number, note: string, answers: 0 | 1][]>} */
const listed = {};
for (const [was, now, , multiply, release, note, answers] of sorted) {
  if (recent(release) && /^[a-z\d_]+(\/[a-z\d_]+)?$/.test(was)) (listed[release] ??= []).push([was, now, Number(multiply || 1), note, answers ? 1 : 0]);
}
const html = readFileSync(join(REPO, PAGE), "utf8"), list = html.match(/const NAMES = .*;/)?.[0] ?? stop(`${PAGE} has no NAMES list`);
const files = [[NAMES, table], [PAGE, html.replace(list, () => `const NAMES = ${JSON.stringify(listed)};`)]].filter(([file, text]) => readFileSync(join(REPO, file), "utf8") !== text);

if (stopped.length) console.log(`${stopped.join("\n")}\nGone with ${next}: ${stopped.length}`);
if (lost.length) console.log(`${lost.join("\n")}\nEarlier names meant to answer for good, that don't: ${lost.length}`);
const count = (/** @type {(row: Row) => unknown} */ which) => [...rows.values()].filter(which).length.toLocaleString("en-US");
const kinds = (/** @type {(row: Row) => unknown} */ which) => KINDS.map((todo) => `${todo} ${count((row) => row[2] === todo && which(row))}`).join(", ");
console.log(`${next}, on ${server}, which runs ${runs}: ${today.size.toLocaleString("en-US")} series listed\n  the record: ${kinds(() => true)}\n  since ${next}: ${kinds((row) => row[4] === next)}\n  old names that answer again, or still, since ${next}: ${count((row) => row[6] === next)}`);
for (const [file, text] of files) writeFileSync(join(REPO, file), text);
console.log(files.length ? `Wrote ${files.map(([file]) => file).join(", ")}` : "Both files hold this already");
