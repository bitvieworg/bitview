// Asked once per numbered release, of the first server with the new code, before it takes visitors. Two questions:
//
//   Did we break a promise? Everything the last release serves is still served: each name, unit, period, address,
//   parameter and field, and each series' past by month, by day and by block. So is each name of the releases before it.
//   Is it right? Bitcoin Core's own blocks and coins say the same, the sums that must be exact are, and no day answers with
//   its last block's own number.
//
//   bun scripts/release-check.mjs SERVER [--last URL] [--cookie FILE] [--from N]
//
// --last: a server still on the last release, https://bitview.space unless given, asked one thing at a time. --cookie:
// the .cookie of a synced Bitcoin Core on this machine. --from: the blocks looked at are N, N + 10,000, ..., N random
// unless given.
// It only reads. It exits with 0 when all of it was compared and nothing is wrong, with 75 when nothing is wrong but a row
// of KNOWN whose fault is gone, to be taken out, and with 1 otherwise.
//
// What may differ: a corrected number, when its series is named under "Series values" in the release's part of
// docs/CHANGELOG.md, or when it rests on the price, in the rows where the price moved (PRICE_MOVED). A name or an address
// may go only if asking for it still says what to ask instead. Anything else that goes on purpose needs a row in KNOWN, and
// so does a value of another form (a number that is null now, a list that is an object), beside its series' name under
// "Series values": it breaks programs, so the release first says it in plain words at its top.
// The price itself may not: every block's and every day's is the last release's, unless NEW_PRICE_RULE says who agreed.
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { isDeepStrictEqual, parseArgs } from "node:util";
import { $, sleep } from "bun";
import { releases } from "../website/changes/changelog.js";

/**
 * What doesn't stop this release, and why: faults fixed later, breaks meant. `line` is what the check prints after "WRONG: "
 * when the row isn't there, and `times` how often: 1 for each such line, and the N of its "and N times more". Seen any other
 * number of times, something new is wrong; never seen, the fault is gone and its row must go.
 * @type {{ times: number, line: RegExp, why: string }[]}
 */
const KNOWN = [];

/**
 * Series whose last digits move in this release, each row by this part of it at most. Empty until one does.
 * @type {Map<string, number>}
 */
const LAST_DIGITS = new Map();

/**
 * Where a row of a series that rests on the price may differ from the last release's: nowhere, until the price moves again. The
 * changelog then says so of every such series at once, and the server names them. (By day and by block, only late rows are asked for.)
 * @type {(index: string, row: number, is: any) => boolean}
 */
const PRICE_MOVED = () => false;

const { values: flags, positionals: [SERVER] } = parseArgs({
  allowPositionals: true,
  options: { last: { type: "string" }, cookie: { type: "string" }, from: { type: "string" } },
});
if (!SERVER) throw new Error("name the server running the code about to be released");
const REPO = `${import.meta.dir}/..`, LAST = flags.last ?? "https://bitview.space";
const COOKIE = flags.cookie ?? `${homedir()}/Library/Application Support/Bitcoin/.cookie`;
const STEP = 10_000, FROM = Number(flags.from ?? Math.floor(Math.random() * STEP));
if (!Number.isInteger(FROM) || FROM < 0 || FROM >= STEP) throw new Error(`--from is a block under ${STEP}, not ${flags.from}`);
/** Days are counted from this one, January 1, 2009. */
const DAY = 86_400_000, FIRST_DAY = Date.UTC(2009, 0) / DAY;

/** What is wrong, each with how it was first seen and how often. @type {Map<string, { first: string, times: number }>} */
const wrong = new Map();
/** How often each row of KNOWN was seen. @type {Map<typeof KNOWN[number], number>} */
const known = new Map();
/** @param {string} what @param {string} how */
function report(what, how) {
  const row = KNOWN.find(({ line }) => line.test(`${what} ${how}`));
  if (row) return void known.set(row, (known.get(row) ?? 0) + 1);
  const seen = wrong.get(what) ?? { first: how, times: 0 };
  seen.times++;
  wrong.set(what, seen);
}
/** @param {string} what @param {unknown} got @param {unknown} right @param {string} by */
const equal = (what, got, right, by) => got === right || report(what, `is ${got}, not ${right} (${by})`);

// ── Reading ──

const side = (/** @type {string} */ url) => (url.startsWith(LAST) ? "the last release" : "the new code");
/** An answer, or an error that says which server gave none. @param {string} url */
async function ask(url) {
  // (A request can be lost on the way, which is no fault of the release's: it is asked once more, and said.)
  for (let again = true; ; again = false) {
    const answer = await fetch(url, { signal: AbortSignal.timeout(120_000) }).catch((/** @type {Error} */ error) => error);
    if (!(answer instanceof Error) && answer.status < 500) return answer;
    const why = `${side(url)} didn't answer ${url}: ${answer instanceof Error ? answer.message : answer.status}`;
    if (!again) throw new Error(why);
    console.log(`asked again: ${why}`);
    await sleep(5_000);
  }
}
/** @param {string} url */
async function get(url) {
  const answer = await ask(url);
  if (!answer.ok) throw new Error(`${side(url)} refused ${url}: ${answer.status} ${(await answer.text()).slice(0, 200)}`);
  return answer.json();
}

/** The names, as many at a time as a request takes: 32, and 2,048 bytes. @param {string[]} names */
function* together(names) {
  for (let i = 0; i < names.length; ) {
    let some = names.slice(i, i + 32);
    while (some.join().length > 1_800) some = some.slice(0, -1);
    i += some.length;
    yield some;
  }
}

/**
 * The values of many series over the same rows, by name.
 * @param {string} server @param {string[]} names @param {string} index @param {number} start @param {number} end
 */
async function values(server, names, index, start, end) {
  /** @type {Map<string, any[]>} */
  const read = new Map();
  for (const some of together(names)) {
    const url = `${server}/api/series/bulk?series=${some}&index=${index}&start=${start}&end=${end}`, answers = [await get(url)].flat();
    // (Nothing read must never pass as nothing different.)
    if (answers.length !== some.length || answers.some(({ data }) => !data?.length)) throw new Error(`${side(url)} has no value for a series of ${url}`);
    answers.forEach(({ data }, n) => read.set(some[n], data));
  }
  return read;
}

/** Those of the series that rest on Bitview's price: a table's note begins with their names. @param {string[]} names @param {string} index */
async function restOnPrice(names, index) {
  /** @type {Set<string>} */
  const found = new Set();
  for (const some of together(names)) {
    const { note } = await get(`${SERVER}/api/series/${some}/${index}/table?start=-1`);
    for (const name of note?.split(": ")[0].split(", ") ?? []) found.add(name);
  }
  return found;
}

/** @param {[method: string, ...params: unknown[]][]} calls @returns {Promise<any[]>} */
async function core(calls) {
  const answer = await fetch("http://127.0.0.1:8332/", {
    method: "POST",
    headers: { authorization: `Basic ${btoa(readFileSync(COOKIE, "utf8").trim())}` },
    body: JSON.stringify(calls.map(([method, ...params], id) => ({ id, method, params }))),
    timeout: false, // (Counting every coin takes Core 3 to 4 minutes, more on a busy machine; Bun gives up after 6.)
  }).catch((error) => { throw new Error(`Bitcoin Core didn't answer: ${error.message}`); });
  if (!answer.ok) throw new Error(`Bitcoin Core: ${answer.status}`);
  return (await answer.json()).map((/** @type {any} */ { result, error }) => {
    if (error) throw new Error(`Bitcoin Core: ${error.message}`);
    return result;
  });
}
/** Whole blocks, each input with the coin it spends. @param {number[]} heights */
const blocks = async (heights) =>
  core((await core(heights.map((height) => ["getblockhash", height]))).map((hash) => ["getblock", hash, 3]));

// ── Did we break a promise? ──

/** @typedef {{ name: string, kind: string, type: string, accumulation: string, indexes: string[] }} Series */
/** The series of a tree: the server's, or a client's. @param {any} node @param {Map<string, Series>} [found] */
function catalog(node, found = new Map()) {
  if (typeof node.name === "string" && node.indexes) {
    // (A name can stand at several places, each with some of its periods.)
    const indexes = new Set([found.get(node.name)?.indexes ?? [], node.indexes].flat());
    found.set(node.name, { ...node, indexes: [...indexes] });
  } else for (const key of Object.getOwnPropertyNames(node)) {
    // (A client's old names are kept but not listed: they are promises too.)
    const child = node[key];
    if (child && typeof child === "object") catalog(child, found);
  }
  return found;
}

/** All a program may lean on, a line each, what a line belongs to before it. @param {any} api @param {Map<string, Series>} series */
function promises(api, series) {
  /** @type {Set<string>} */
  const lines = new Set();
  for (const { name, kind, type, indexes } of series.values()) {
    lines.add(name).add(`${name} in ${kind}`).add(`${name} as ${type}`);
    for (const index of indexes) lines.add(`${name} by ${index}`);
  }
  /** @param {any} shape @param {string} at @param {string[]} above @returns {void} */
  const fields = (shape, at, above = []) => {
    if (!shape) return;
    lines.add(at);
    const ref = shape.$ref?.split("/").at(-1);
    if (above.includes(ref)) return;
    if (ref) return fields(api.components.schemas[ref], at, [...above, ref]);
    for (const type of [shape.type ?? []].flat()) lines.add(`${at} as ${type}`);
    for (const value of shape.enum ?? [shape.const ?? []].flat()) lines.add(`${at} = ${value}`);
    for (const [name, field] of Object.entries(shape.properties ?? {})) {
      fields(field, `${at} .${name}`, above);
      if (shape.required?.includes(name)) lines.add(`${at} .${name} always`);
    }
    for (const part of [shape.anyOf, shape.oneOf, shape.allOf].flat()) fields(part, at, above);
    for (const item of [shape.items, shape.prefixItems, shape.additionalProperties].flat()) fields(item, `${at} []`, above);
  };
  for (const [path, methods] of Object.entries(api.paths)) {
    for (const [method, { operationId, parameters = [], requestBody, responses }] of Object.entries(/** @type {any} */ (methods))) {
      const address = `${method.toUpperCase()} ${path.replace(/\{\w+\}/g, "0")}`;
      lines.add(address).add(`${address} called ${operationId}`);
      parameters.forEach((/** @type {any} */ { name, in: where, required, schema }, /** @type {number} */ n) => {
        // (A part of the address goes by its place: its name is only for the reader.)
        const at = `${address} ${where === "query" ? `?${name}` : `part ${n + 1}`}`;
        lines.add(at).add(`${at} ${required ? "needed" : "optional"}`);
        if (schema?.default !== undefined) lines.add(`${at} default ${JSON.stringify(schema.default)}`);
        fields(schema, at);
      });
      for (const [way, body] of [["takes", requestBody], ["answers", responses["200"]]]) {
        for (const [format, { schema }] of Object.entries(/** @type {any} */ (body?.content ?? {}))) {
          lines.add(`${address} ${way} ${format}`);
          fields(schema, `${address} ${way}`);
        }
      }
    }
  }
  return lines;
}

/** What is wrong with a promise gone; nothing if asking for it still leads to an answer. @param {string} line @param {Set<string>} now */
async function broken(line, now) {
  const path = /^\w+$/.test(line) ? `/api/series/${line}` : line.match(/^GET (\S+)$/)?.[1];
  if (!path) return "is gone";
  const answer = await ask(SERVER + path);
  // (Every unknown name is told where to search, which says nothing about this one.)
  const instead = (await answer.text()).match(/\/api\/(?!series\/search)[\w/{}-]*\w\}?/)?.[0];
  if (answer.ok || (instead && (now.has(`GET ${instead.replace(/\{\w+\}/g, "0")}`) || (await ask(SERVER + instead)).ok))) return;
  return "is gone, and asking for it doesn't say what to ask for instead";
}

/**
 * The names and addresses in the clients of every release since v0.13.0, which renamed or stopped most of those before it.
 * A renamed series still answers by its old name, and no list says so: only its old client knows to ask.
 */
async function past() {
  const tags = (await $`git -C ${REPO} tag --list ${"v*"} --contains v0.13.0`.quiet().text()).trim().split("\n");
  /** @type {Set<string>} */
  const lines = new Set();
  const folder = mkdtempSync(`${tmpdir()}/release-check-`);
  for (const tag of tags) {
    const client = `${folder}/${tag}/modules/bitview-client/index.js`;
    await $`mkdir ${folder}/${tag} && git -C ${REPO} archive ${tag} modules/bitview-client | tar x -C ${folder}/${tag}`.quiet();
    for (const name of catalog(new (await import(client)).BitviewClient(SERVER).series).keys()) lines.add(name);
    for (const [, address] of readFileSync(client, "utf8").matchAll(/Endpoint: `(\w+ \/[^`?]+)/g)) lines.add(address.replace(/\{\w+\}/g, "0"));
  }
  rmSync(folder, { recursive: true });
  return lines;
}

/** The series this release says it corrects, as its notes write them: `{a,b}` is either; `{word}` and `...` any, `*` any or nothing. */
function corrected() {
  const all = releases(readFileSync(`${REPO}/docs/CHANGELOG.md`, "utf8")), last = all.findIndex(({ version }) => version === lastTag);
  if (last < 0) throw new Error(`docs/CHANGELOG.md has no ${lastTag}, the last release`);
  const notes = all.slice(0, last).flatMap(({ groups }) => groups).filter(({ topic }) => topic?.text.startsWith("Series values")).flatMap(({ notes }) => notes);
  const names = notes.flatMap(({ html }) => [...html.matchAll(/<code>([\w{},*.]+)<\/code>/g)].map(([, name]) => name));
  return names.flatMap((name) => {
    const [any, said] = [/\{\w+\}|\*|\.{3}/g, name.replace(/\{(\w+(?:,\w+)+)\}/g, (_, words) => `(${words.replaceAll(",", "|")})`)];
    return /\w/.test(said.replace(any, "")) ? [new RegExp(`^${said.replace(any, (some) => (some === "*" ? "\\w*" : "\\w+"))}$`)] : [];
  });
}

/** What a value is to a program that reads it. @param {any} value @returns {string} */
const form = (value) =>
  Array.isArray(value) ? `[${[...new Set(value.map(form))].sort()}]` : value && typeof value === "object" ? `{${Object.keys(value).sort()}}` : value === null ? "null" : typeof value;
/** Whether a program that read `was` stops at `is`. (One that read nulls can read a value there; an empty list has no items to tell a form by.) @param {any} was @param {any} is */
const breaks = (was, is) => was !== null && !(Array.isArray(was) && Array.isArray(is) && !(was.length && is.length)) && form(was) !== form(is);

/** @param {number[]} heights */
async function promisesKept(heights) {
  const read = async (/** @type {string} */ server) => {
    const api = await get(`${server}/openapi.json`), series = catalog(await get(`${server}/api/series`));
    if (series.size < 10_000) throw new Error(`${side(server)} lists ${series.size} series, too few to be all`);
    return /** @type {const} */ ([api, series]);
  };
  const [[lastApi, last], [api, series], older] = await Promise.all([read(LAST), read(SERVER), past()]);
  const was = promises(lastApi, last), now = promises(api, series);
  // (The new code answers each earlier name by its own record of them: one it doesn't hold gets "not found".)
  const record = (await (await ask(`${SERVER}/changes/names.txt`)).text()).split("\n").slice(1, -1).map((line) => line.split("\t"));
  if (record.length < 10_000) throw new Error(`${SERVER}/changes/names.txt has ${record.length} names, too few to be all`);
  const recorded = new Set(record.map(([name]) => name)), again = "run scripts/api-changes.mjs again";
  for (const [name, today] of record) {
    if (/^\w+(\/\w+)?$/.test(today) && !now.has(today.replace("/", " by "))) report(`${today} in names.txt`, `is what ${name} is said to be now, and isn't served: ${again}`);
  }
  // (A note can hold the request to make instead: a formula's in backquotes, any other bare. With a `{` it is a form of one.)
  const told = record.flatMap(([, , , , , note]) => note.match(/\/api\/[^\s{`]+(?=[\s`]|$)/g) ?? []).map((request) => request.replace(/[.,:;)]+$/, ""));
  if (!told.length) throw new Error("no note of names.txt holds a request, and dozens do");
  for (const address of new Set(told)) {
    const answer = await ask(SERVER + address);
    if (!answer.ok) report(`${address} in names.txt`, `is what to ask instead of a series that is gone, and is refused (${answer.status}): ${again}`);
  }
  for (const line of now) {
    // (What was there and now needs a parameter, or answers with another type too.)
    const place = line.endsWith(" needed") ? line.split(" ?")[0] : line.match(/^(.+ answers.*) as \w+$/)?.[1];
    if (place && was.has(place) && !was.has(line)) report(line, "now, and wasn't");
  }
  /** @type {string[]} */
  const gone = [];
  for (const line of was.union(older)) {
    // (What belongs to something gone goes with it.)
    if (now.has(line) || line.endsWith(" optional") || line.startsWith(`${gone.at(-1)} `)) continue;
    gone.push(line);
    if (/^\w+$/.test(line) && !recorded.has(line)) report(line, `is gone, and names.txt doesn't say so: ${again}`);
    const how = await broken(line, now);
    if (how) report(line, how);
  }

  // Each series three ways: all its months, its last 400 days, and 400 of its blocks, each request at another place in the
  // second half of the chain (in the first, most series are still empty). A request takes 640 rows of the widest series.
  // (A day after its end, a month or day has all its blocks, on both servers.) The months begin with the chain; a series
  // without them is asked for its first 400 rows too.
  const today = new Date(Date.now() - DAY), days = Math.floor(today.getTime() / DAY) - FIRST_DAY, late = heights.slice(heights.length / 2);
  /** @type {Record<string, (request: number) => [start: number, end: number]>} */
  const ROWS = {
    month1: () => [0, (today.getUTCFullYear() - 2009) * 12 + today.getUTCMonth()],
    day1: () => [days - 400, days],
    height: (request) => [late[request % late.length], late[request % late.length] + 400],
  };
  const fine = corrected();
  /** What differs and isn't named, by index: said at the end, unless it is the price that moved. @type {Map<string, { name: string, how: string }[]>} */
  const priced = new Map();
  const both = [...series.values()].flatMap(({ name, indexes }) => {
    const shared = indexes.filter((index) => last.get(name)?.indexes.includes(index)), rows = shared.filter((index) => ROWS[index]);
    // (A series by transaction or by address has none of the three: its first rows.)
    const asked = (rows.length ? rows : shared.slice(0, 1)).map((index) => ({ name, index, first: false }));
    return rows.length && !rows.includes("month1") ? [...asked, { name, index: rows[0], first: true }] : asked;
  });
  for (const some of Map.groupBy(both, ({ index, first }) => `${index} ${first}`).values()) {
    const [{ index, first }] = some;
    let request = 0;
    for (const names of together(some.map(({ name }) => name))) {
      const [start, end] = first ? [0, 400] : ROWS[index]?.(request++) ?? [0, 1_000];
      const [before, after] = await Promise.all([values(LAST, names, index, start, end), values(SERVER, names, index, start, end)]);
      for (const [name, was] of before) {
        const is = after.get(name) ?? [];
        if (is.length !== was.length) {
          report(`${name} by ${index}`, `has ${is.length} rows from ${start} on, not ${was.length}`);
          continue;
        }
        const turned = was.findIndex((value, n) => breaks(value, is[n]));
        if (turned >= 0) report(`${form(was[turned])} is now ${form(is[turned])}`, `in ${name} by ${index}, first in row ${start + turned}. Say it in plain words under "In short", then give it a row in KNOWN`);
        const differs = was.flatMap((value, n) => (JSON.stringify(value) === JSON.stringify(is[n]) || Math.abs(is[n] / value - 1) <= (LAST_DIGITS.get(name) ?? NaN) ? [] : [n]));
        if (!differs.length || fine.some((pattern) => pattern.test(name))) continue;
        const elsewhere = differs.filter((n) => !PRICE_MOVED(index, start + n, is[n])), n = elsewhere[0] ?? differs[0];
        const how = `changed in ${differs.length} of ${was.length} rows, first ${start + n}: was ${JSON.stringify(was[n])}, is ${JSON.stringify(is[n])}. The changelog doesn't name it under "Series values"`;
        if (elsewhere.length) report(`${name} by ${index}`, how);
        else priced.getOrInsert(index, []).push({ name, how });
      }
    }
  }
  for (const [index, some] of priced) {
    const onPrice = await restOnPrice(some.map(({ name }) => name), index);
    for (const { name, how } of some) if (!onPrice.has(name)) report(`${name} by ${index}`, how);
  }
  return `${was.union(older).size} promises, and ${new Set(both.map(({ name }) => name)).size} series by month, day and block`;
}

/**
 * A new rule for reading the price goes out only with the owner's yes, once they have seen every year before and after: the
 * release it comes after, `v2026.12.4`, and the day of the yes. It counts for the release after that one alone.
 */
const NEW_PRICE_RULE = { after: "", yes: "" };
/**
 * Every block's price and every day's candle are the last release's, whatever the changelog names: a wrong one moves
 * everything in dollars. An upgraded server keeps the prices it had, which says nothing of the code: ask one whose prices
 * this code worked out, after a first sync or on data written under another rule.
 */
async function prices() {
  if (NEW_PRICE_RULE.after === lastTag && NEW_PRICE_RULE.yes) return `no price, for a new rule: the owner's yes, ${NEW_PRICE_RULE.yes}`;
  // (A few blocks back, none is replaced any more, and the last release has them too. The days end with the one before yesterday.)
  const ends = { price: ["height", Math.min(tip, lastTip) - 5], price_ohlc: ["day1", Math.floor(Date.now() / DAY) - 1 - FIRST_DAY] }, rows = 40_000;
  for (const [name, [index, end]] of Object.entries(ends)) {
    for (let start = 0; start < end; start += rows) {
      const [was, is] = (await Promise.all([LAST, SERVER].map((server) => values(server, [name], index, start, Math.min(start + rows, end))))).map((read) => read.get(name) ?? []);
      if (was.length !== is.length || was.length !== Math.min(rows, end - start)) throw new Error(`${name} by ${index} from ${start} on: ${was.length} rows before, ${is.length} now`);
      const differs = was.flatMap((value, n) => (JSON.stringify(value) === JSON.stringify(is[n]) ? [] : [n])), n = differs[0];
      if (differs.length) report(`${name} by ${index}`, `isn't the last release's in ${differs.length} of ${was.length} rows, first ${start + n}: was ${JSON.stringify(was[n])}, is ${JSON.stringify(is[n])}. A new price rule needs the owner's yes, in NEW_PRICE_RULE`);
    }
  }
  return `the price of ${ends.price[1]} blocks and ${ends.price_ohlc[1]} days`;
}

// ── Is it right? ──

const TYPES = { pubkey: "p2pk", pubkeyhash: "p2pkh", multisig: "p2ms", scripthash: "p2sh", witness_v0_keyhash: "p2wpkh", witness_v0_scripthash: "p2wsh", witness_v1_taproot: "p2tr", anchor: "p2a", nulldata: "op_return", nonstandard: "unknown_script", witness_unknown: "unknown_script" };
const BANDS = ["1_to_10_sats", "10_to_100_sats", "100_to_1k_sats", "1k_to_10k_sats", "10k_to_100k_sats", "100k_to_1m_sats", "1m_to_10m_sats", "10m_to_100m_sats", "1_to_10_btc", "10_to_100_btc", "100_to_1k_btc", "1k_to_10k_btc", "10k_to_100k_btc", "over_100k_btc"];
const FEE_RATES = ["under_0p1", "0p1_to_0p25", "0p25_to_0p5", "0p5_to_1", "1_to_2", "2_to_5", "5_to_10", "10_to_25", "25_to_50", "50_to_100", "100_to_250", "250_to_500", "500_to_1k", "over_1k"];

/**
 * Exact at every block: `parts` added up are `whole`. `within`: how far the rounding of what is served can take them apart, in
 * the unit served. `less`: what the parts leave out on purpose. `from`: their first block with a value.
 * @type {{ parts: string[], whole: string, within: number, less?: number, from?: number }[]}
 */
const SUMS = [
  { parts: ["coinblocks_created"], whole: "circulating_supply", within: 0 },
  { parts: ["sth_supply", "lth_supply"], whole: "circulating_supply", within: 2e-8 },
  { parts: ["sth_utxo_count", "lth_utxo_count"], whole: "utxo_count", within: 0 },
  { parts: ["sth_realized_cap", "lth_realized_cap"], whole: "realized_cap", within: 0.02 },
  { parts: ["awake_supply", "dormant_supply"], whole: "circulating_supply", within: 2e-8 },
  { parts: ["supply_in_profit", "supply_in_loss"], whole: "circulating_supply", within: 2e-8, from: 74_641 },
  { parts: BANDS.map((band) => `balance_${band}_supply`), whole: "address_supply", within: 1e-7 },
  { parts: ["address_supply", "p2a_supply", "p2ms_supply", "unknown_script_supply", "empty_script_supply"], whole: "circulating_supply", within: 5e-8 },
  // (The coinbase pays no fee and is in no band.)
  { parts: ["zero_fee_tx_count", ...FEE_RATES.map((rate) => `fee_rate_${rate}_sat_vb_tx_count`)], whole: "tx_count", within: 0, less: 1 },
];
/** What a coin cost on average: the price, what all of them cost, how many they are. */
const PRICES = [["realized_price", "realized_cap", "circulating_supply"], ["sth_realized_price", "sth_realized_cap", "sth_supply"], ["lth_realized_price", "lth_realized_cap", "lth_supply"]];
/** @param {number} got @param {number} right @param {number} within */
const near = (got, right, within) => Math.abs(got - right) <= within + Math.abs(right) * 1e-15;

/** @param {number[]} heights */
async function sums(heights) {
  const names = [...new Set([...SUMS.flatMap(({ parts, whole }) => [...parts, whole]), ...PRICES.flat()])];
  for (const start of heights) {
    const read = await values(SERVER, names, "height", start, start + 100);
    const at = (/** @type {string} */ name, /** @type {number} */ n) => /** @type {any[]} */ (read.get(name))[n];
    for (let n = 0; n < 100; n++) {
      for (const { parts, whole, within, less = 0, from = 0 } of SUMS) {
        if (start + n < from) continue;
        const got = parts.reduce((sum, name) => sum + at(name, n), 0), right = at(whole, n) - less;
        if (!near(got, right, within)) report(parts.length > 3 ? `${parts[0]} and the ${parts.length - 1} beside it` : parts.join(" + "), `is ${got} at block ${start + n}, not ${right} (${whole})`);
      }
      for (const [price, cap, supply] of PRICES) {
        const right = at(cap, n) / at(supply, n);
        if (at(supply, n) && !near(at(price, n), right, 0.0051)) report(price, `is ${at(price, n)} at block ${start + n}, not ${right} (${cap} / ${supply})`);
      }
    }
  }
  return `${SUMS.length + PRICES.length} sums at ${heights.length * 100} blocks`;
}

const sats = (/** @type {number} */ btc) => Math.round(btc * 1e8);
const add = (/** @type {any[]} */ list, /** @type {(item: any) => number} */ of) => list.reduce((sum, item) => sum + of(item), 0);

/** Whole blocks, counted from Core's own reading of them. @param {number[]} heights */
async function sampled(heights) {
  const kinds = [...new Set(Object.values(TYPES))];
  /** @param {any[]} scripts @param {string} side */
  const byKind = (scripts, side) => kinds.map((kind) => [`${kind}_${side}_count`, scripts.filter(({ scriptPubKey: { type, hex } }) => (hex ? /** @type {any} */ (TYPES)[type] : "empty_script") === kind).length]);
  for (const height of heights) {
    const [block] = await blocks([height]), paid = block.tx.slice(1);
    const outs = block.tx.flatMap((/** @type {any} */ tx) => tx.vout), ins = paid.flatMap((/** @type {any} */ tx) => tx.vin.map((/** @type {any} */ input) => input.prevout));
    const right = new Map([
      ["tx_count", block.tx.length],
      ["block_size", block.size],
      ["block_weight", block.weight],
      ["fees", add(paid, ({ fee }) => sats(fee)) / 1e8],
      ["coinbase", add(block.tx[0].vout, ({ value }) => sats(value)) / 1e8],
      ["tx_fee_max", paid.length ? Math.max(...paid.map((/** @type {any} */ { fee }) => sats(fee))) : undefined],
      ...byKind(outs, "output"),
      ...byKind(ins, "input").filter(([name]) => name !== "op_return_input_count"),
    ].filter(([, value]) => value !== undefined));
    const read = await values(SERVER, [...right.keys()], "height", height, height + 1);
    for (const [name, value] of right) equal(name, read.get(name)?.[0], value, `Bitcoin Core, block ${height}`);

    const page = await get(`${SERVER}/api/block/${block.hash}/txs`);
    equal("transactions on a block's first page", page.length, Math.min(25, block.tx.length), `Bitcoin Core, block ${height}`);
    page.forEach((/** @type {any} */ tx, /** @type {number} */ n) => {
      const { txid, size, weight, fee = 0, vin, vout } = block.tx[n];
      const spent = n ? tx.vin.map((/** @type {any} */ { prevout }) => prevout) : [], coins = n ? vin.map((/** @type {any} */ { prevout }) => prevout) : [];
      const fields = { txid, size, weight, fee: sats(fee) };
      for (const [name, value] of Object.entries(fields)) equal(`a transaction's ${name}`, tx[name], value, `Bitcoin Core, ${txid}`);
      for (const [side, ours, theirs] of [["output", tx.vout, vout], ["input", spent, coins]]) {
        equal(`a transaction's ${side}s`, ours.length, theirs.length, `Bitcoin Core, ${txid}`);
        theirs.forEach((/** @type {any} */ { value, scriptPubKey: { hex, address } }, /** @type {number} */ i) => {
          equal(`an ${side}'s value`, ours[i]?.value, sats(value), `Bitcoin Core, ${txid}:${i}`);
          equal(`an ${side}'s script`, ours[i]?.scriptpubkey, hex, `Bitcoin Core, ${txid}:${i}`);
          equal(`an ${side}'s address`, ours[i]?.scriptpubkey_address, address, `Bitcoin Core, ${txid}:${i}`);
        });
      }
    });
  }
  return `${heights.length} whole blocks`;
}

/** The chain's first blocks, replayed from Core: the coins, who holds them, and each day of them. */
async function replayed() {
  const END = 120_000, BATCH = 100;
  const prices = (await Promise.all(Array.from({ length: 12 }, (_, n) => values(SERVER, ["price"], "height", n * 10_000, (n + 1) * 10_000)))).flatMap((read) => read.get("price") ?? []);
  let coins = 0, supply = 0, cap = 0n, time = 0;
  /** Sats by script; coins by the block that made them. @type {Map<string, number>} */
  const balances = new Map(), moved = BANDS.map(() => 0);
  /** @type {Map<string, number>} */
  const coinbases = new Map();
  /** @type {{ txs: number, highest: number, active: Set<string> }[]} */
  const days = [];
  /** @param {any} script @param {number} value @param {number} height @param {1 | -1} sign */
  const count = ({ type, hex }, value, height, sign) => {
    coins += sign;
    supply += sign * value;
    cap += BigInt(sign * value) * BigInt(Math.round(prices[height] * 100));
    if (type !== "multisig" && type !== "nonstandard") balances.set(hex, (balances.get(hex) ?? 0) + sign * value);
  };
  /** (Six batches asked for ahead, read in order.) @type {Promise<any[]>[]} */
  const ahead = [];
  for (let start = 1, asked = 1; start < END; start += BATCH) {
    for (; asked < END && ahead.length < 6; asked += BATCH) {
      const batch = blocks(Array.from({ length: Math.min(BATCH, END - asked) }, (_, n) => asked + n));
      batch.catch(() => {}); // (Said when its turn comes: until then nobody waits for it, which would end the script.)
      ahead.push(batch);
    }
    for (const block of await /** @type {Promise<any[]>} */ (ahead.shift())) {
      time = Math.max(time, block.time);
      const day = (days[Math.floor((time * 1_000) / DAY) - FIRST_DAY] ??= { txs: 0, highest: 0, active: new Set() });
      for (const { txid, vin, vout, fee } of block.tx) {
        day.txs++;
        if (vin[0].coinbase) {
          // (Two coinbases of 2010 were made twice: the second replaced the first, never spent.)
          const first = coinbases.get(txid);
          if (first) for (const { value, scriptPubKey } of vout) count(scriptPubKey, sats(value), first, -1);
          coinbases.set(txid, block.height);
        } else {
          day.highest = Math.max(day.highest, sats(fee));
          // (What an address held just before the transaction says its band, for all it spends there.)
          for (const { prevout: { value, scriptPubKey: { hex } } } of vin) moved[Math.min(String(balances.get(hex)).length, 14) - 1] += sats(value);
          for (const { prevout: { value, height, scriptPubKey } } of vin) {
            count(scriptPubKey, sats(value), height, -1);
            day.active.add(scriptPubKey.hex);
          }
        }
        for (const { value, scriptPubKey } of vout) {
          count(scriptPubKey, sats(value), block.height, 1);
          if (balances.has(scriptPubKey.hex)) day.active.add(scriptPubKey.hex);
        }
      }
    }
  }
  const by = "replayed from Bitcoin Core's blocks";
  const right = new Map([
    ["circulating_supply", supply / 1e8],
    ["address_supply", add([...balances.values()], (value) => value) / 1e8],
    ["utxo_count", coins],
    ["realized_cap", Number((cap + 50_000_000n) / 100_000_000n) / 100],
    ...BANDS.map((band, n) => /** @type {[string, number]} */ ([`balance_${band}_transfer_volume_cumulative`, moved[n] / 1e8])),
  ]);
  const read = await values(SERVER, [...right.keys()], "height", END - 1, END);
  for (const [name, value] of right) equal(name, read.get(name)?.[0], value, `block ${END - 1}, ${by}`);

  days.pop(); // (The last one isn't over.)
  const daily = await values(SERVER, ["tx_count", "tx_fee_max", "active_address_count"], "day1", 0, days.length);
  days.forEach(({ txs, highest, active }, n) => {
    const at = (/** @type {string} */ name) => /** @type {any[]} */ (daily.get(name))[n];
    const date = new Date((FIRST_DAY + n) * DAY).toISOString().slice(0, 10);
    equal("tx_count by day1", at("tx_count"), txs, `${date}, ${by}`);
    equal("tx_fee_max by day1", at("tx_fee_max") ?? 0, highest, `${date}, ${by}`);
    equal("active_address_count by day1", at("active_address_count"), active.size, `${date}, ${by}`);
  });
  return `${END} blocks replayed`;
}

/** Whether the server has a block, within a minute. @param {{ height: number, bestblock: string }} block */
async function holds({ height, bestblock }) {
  for (let tries = 12; tries; tries--, await sleep(5_000)) {
    const answer = await ask(`${SERVER}/api/block-height/${height}`);
    if (answer.ok && (await answer.text()) === bestblock) return true;
  }
  return false;
}

/** Nothing exists after the first block, whose 50 BTC can't be spent; and today Core counts the same coins. */
async function ends() {
  const names = [...catalog(await get(`${SERVER}/api/series`)).values()].filter(({ name, indexes }) => /_supply$/.test(name) && name !== "unmined_supply" && indexes.includes("height")).map(({ name }) => name);
  for (const [name, [value]] of await values(SERVER, names, "height", 0, 1)) if (value) report(name, `is ${value} at block 0, not 0: the first block's coins can't be spent`);
  // (Core counts at its tip, for a minute: the server may be a block behind it, or on another one.)
  let set, tries = 5;
  do {
    if (!tries--) throw new Error(`the new code has no block ${set.height} ${set.bestblock}, Bitcoin Core's tip`);
    [set] = await core([["gettxoutsetinfo", "none"]]);
  } while (!(await holds(set)));
  const by = `Bitcoin Core's gettxoutsetinfo, block ${set.height}`;
  const read = await values(SERVER, ["circulating_supply", "utxo_count"], "height", set.height, set.height + 1);
  equal("circulating_supply", read.get("circulating_supply")?.[0], set.total_amount, by);
  equal("utxo_count", read.get("utxo_count")?.[0], set.txouts, by);
  return "the first block and today's coins";
}

/** A day whose fees moved, its blocks, and how much of the usual distance is a jump. */
const JUMPY = { date: "2023-11-23", first: 818_020, last: 818_166, jump: 0.5 };
/** States that jump that day: they hold coins under an hour old. */
const STATES = new Set(["age_under_1h_capital_in_profit", "age_under_1h_market_cap_in_profit", "age_under_1h_supply_in_profit", "age_under_1h_supply_in_profit_usd"]);
/** How far it moves between neighbours, over how far between any two blocks. @param {number[]} row */
function jump(row) {
  let close = 0, any = 0;
  for (let i = 1; i < row.length; i++) close += Math.abs(row[i] - row[i - 1]);
  for (let i = 0; i < row.length; i++) for (let j = i + 1; j < row.length; j++) any += Math.abs(row[i] - row[j]);
  return any && close / (row.length - 1) / (any / ((row.length * (row.length - 1)) / 2));
}

/**
 * Whether it only stands on a step: two values at most, less than a hundredth apart. A price or a ratio on the edge
 * between two steps of its grid can measure as a jump, whatever the size of the step.
 * @param {number[]} row
 */
function onStep(row) {
  const low = Math.min(...row), high = Math.max(...row);
  return new Set(row).size <= 2 && high - low < Math.max(Math.abs(low), Math.abs(high)) / 100;
}

/**
 * A series that answers a day with its last block's value says it is a state: something that lasts from one block to the
 * next, like a supply. A number about one block only (its median fee) isn't. The compiler makes each series say how its
 * blocks make a day (`PeriodWord`), but can't tell when it says wrong; the values can. On one day's blocks a state moves less
 * between neighbours than between any two blocks, and a number about one block as much.
 */
async function states() {
  const { date, first, last } = JUMPY, day = Date.parse(date) / DAY - FIRST_DAY;
  // (A trailing window is left out: it says it ends at the day's last block, and its edge can jump.)
  const levels = [...catalog(await get(`${SERVER}/api/series`)).values()].filter(({ name, accumulation, indexes }) => accumulation === "level" && !/_(24h|1w|1m|1y)(_|$)/.test(name) && indexes.includes("height") && indexes.includes("day1")).map(({ name }) => name);
  const read = await values(SERVER, levels, "height", first, last + 1);
  const jumps = levels.filter((name) => {
    const row = (read.get(name) ?? []).filter((value) => typeof value === "number");
    return !STATES.has(name) && jump(row) > JUMPY.jump && !onStep(row);
  });
  // (A count over the whole day jumps from block to block too, and rightly: its day isn't its last block.)
  const days = await values(SERVER, jumps, "day1", day, day + 1);
  for (const name of jumps) if (isDeepStrictEqual(read.get(name)?.at(-1), days.get(name)?.[0])) report(`${name} by day1`, `answers ${date} with its last block, and jumps from block to block: say how its blocks make a day, or add it to STATES if it is one`);
  return `${levels.length} states on a day's blocks`;
}

// ── The code asked is the code released ──

const { version: before, indexed_height: lastTip } = await get(`${LAST}/health`), { version: running, indexed_height: tip } = await get(`${SERVER}/health`);
/** (`v2026.12.3+a1b2c3d`; before it, `a1b2c3d`. A debug build says so after it.) @param {string} version */
const commit = (version) => version.replace("-debug", "").split("+").at(-1) ?? "";
const lastTag = (await $`git -C ${REPO} describe --tags --abbrev=0 --match ${"v*"} ${commit(before)}`.quiet().text()).trim();
if ((await $`git -C ${REPO} diff --quiet ${commit(running)} HEAD -- crates Cargo.lock`.nothrow().quiet()).exitCode) report(SERVER, `runs ${running}, whose crates/ aren't the ones about to be released`);
if (before === running) report(LAST, `runs ${before} too: it isn't on the last release any more, so nothing shows what changed`);

const heights = Array.from({ length: Math.ceil((tip - 1_000 - FROM) / STEP) }, (_, n) => FROM + n * STEP);
console.log(`${SERVER} (${running}) against ${LAST} (${before}, ${lastTag}) and Bitcoin Core, blocks ${FROM}, ${FROM + STEP}, ...`);
const parts = await Promise.allSettled([promisesKept(heights), prices(), sums(heights), sampled(heights), replayed(), ends(), states()].map(async (part) => {
  const what = await part;
  console.log(`asked: ${what}, ${(performance.now() / 1000).toFixed(0)} s`);
}));
const unread = parts.flatMap((part) => (part.status === "rejected" ? [part.reason] : []));

/** Rows whose fault is gone. @type {string[]} */
const stale = [];
for (const row of KNOWN) {
  const { times, why } = row, seen = known.get(row);
  if (seen) console.log(`known: ${why}`);
  // (A part that wasn't compared may be the one that shows it.)
  if (unread.length || seen === times) continue;
  if (seen) report(why, `was seen ${seen} times, not ${times}: something else is wrong there too, or part of it is right now`);
  else stale.push(why);
}
for (const [what, { first, times }] of wrong) console.log(`WRONG: ${what} ${first}${times > 1 ? `, and ${times - 1} times more` : ""}`);
for (const why of unread) console.log(`NOT COMPARED: ${why.message ?? why}`);
for (const why of stale) console.log(`RIGHT NOW, take its row out of KNOWN: ${why}`);
console.log(`release check: ${wrong.size} wrong, ${known.size} known${stale.length ? `, ${stale.length} no longer wrong` : ""}${unread.length ? `, ${unread.length} of ${parts.length} parts not compared` : ""}`);
process.exitCode = wrong.size || unread.length ? 1 : stale.length ? 75 : 0;
