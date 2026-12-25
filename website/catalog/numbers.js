// @ts-check
/** What there is to show: every number with its place, its name and its values. Nothing here draws. Names, order and words are subjects/'s, until the server serves them. */
import { json } from "/assets/read.js";
import { BitviewClientBase } from "/modules/bitview-client/core.js";
import { watchLivePrice } from "/modules/live-price/index.js";
import { weeksOf } from "./line.js";
import { begins, brief as written, dayOf, shortDate, single, write } from "./values.js";

/** @typedef {[string, ...number[]]} Numbered an id, then whose it is where the subject has that, then its place in each row of choices
 * @typedef {{ name: string, says: string, type: string, after: string, dated: "week1" | "day1" | "", rows: string[][], short?: string, gloss?: string, share?: boolean, as?: Record<string, string>, line?: string, own?: Record<string, string>, of?: string, base?: string, each?: number, rank?: string, numbers: Numbered[] }} Paper
 * line: the few words a sheet says it in, # in them for its plainest number; own: another's of its numbers, by id; of: the formula its days are worked out by; base: the series it is worked out from, where it is none itself
 * @typedef {{ parts: Record<string, string>, lines?: Record<string, string>, ask?: string, whose?: { name: string, say?: string, of: string[] }[], first: string[], groups: { name: string, papers: Paper[] }[] }} Inside
 * @typedef {{ word: string, short: string, note: string, family: number }} Whose
 * @typedef {{ name: string, slug: string, face: string, of?: string, says: string, after: string }} Subject says: what its name is of, on the front; after: what stands after its figure in a sentence
 * @typedef {{ s: Subject, file: Inside, p: Paper, n: Numbered }} Shown a number, and where it stands
 * @typedef {{ type: string, value: any, block?: any, price?: any }} Life block: what it was at the last block, price: what one bitcoin cost at that block, where it moves with it */

const client = new BitviewClientBase({ baseUrl: location.origin, memCache: false, browserCache: false });
/** What one bitcoin costs now, 0 until it is known or while it can't be told: "now" is this price only; the series ends at the last block. Told again each time it changes. */
export let livePrice = 0;
/** Whether a number moves with the price from one second to the next: the price itself, and how far it is from an earlier one. @param {string} id */
export const moves = (id) => /^price(_drawdown|_return_\w+)?$/.test(id);
/** Such numbers at the live price, each worked out from what it was at its block's: the one place where this is done, so a page never says it two ways. */
const carry = () => {
  for (const [id, now] of today) if (moves(id)) now.value = !livePrice || !now.price || now.block == null ? now.block : id === "price" ? livePrice : Math.min(id === "price_drawdown" ? 0 : Infinity, ((1 + now.block / 100) * livePrice / now.price - 1) * 100);
};
/** The price being watched, until it is no longer: told of once there is a first answer. @type {{ first: Promise<void>, stop: () => void } | null} */
let watched = null;
/** Asks for the price every ten seconds, for as long as something shown moves with it. Watched anew, the last one known stands until the answer, a moment later. @param {boolean} on @returns {Promise<void> | undefined} */
export function watchPrice(on) {
  if (!on) return void (watched?.stop(), (watched = null));
  if (watched) return watched.first;
  const { promise, resolve } = /** @type {PromiseWithResolvers<void>} */ (Promise.withResolvers());
  setTimeout(resolve, 1500); // (A page never waits longer for it: it then has the last block's, and says so.)
  watched = { first: promise, stop: watchLivePrice({ getLivePrice: (options) => client.getJson("/api/oracle/price", options) }, 10_000, ({ price, missedSince }) => { livePrice = missedSince ? 0 : price ?? 0; carry(); resolve(); dispatchEvent(new Event("price")); }) };
  return promise;
}
/** @type {Map<string, Promise<any>>} */
const kept = new Map();
/** Reads once and keeps it; a read that failed is asked again by whoever needs it next. @param {string} path of the API, or one of the page's own files */
export function read(path) {
  const before = kept.get(path);
  if (before) return before;
  const answer = path.startsWith("/api/") ? client.getJson(path) : json(new URL(path, import.meta.url).href);
  kept.set(path, answer);
  answer.catch(() => kept.delete(path));
  return answer;
}
/** How long what was read stands: "in the last 24 hours" is never of this morning. */
const FRESH = 10 * 60_000;
let since = Date.now();
export const stale = () => Date.now() - since > FRESH;
/** Forgets what the server said, for it to be asked again; the page's own files stay. */
export function forget() {
  for (const path of kept.keys()) if (path.startsWith("/api/")) kept.delete(path);
  lives.clear(), daily.clear(), today.clear(), gone.clear(), since = Date.now();
}
/** The last day the server has, 0 before it told: a page says its days by this one, never by the visitor's clock. */
let newest = 0;
/** The server takes 32 numbers in one question. One it no longer has (404), or has by no day (400), fails them all: asked in halves, only that one stays without a value.
 * @param {string[]} ids @param {string} how @returns {Promise<{ type: string, data: any[], end?: number }[]>} */
const bulk = async (ids, how) => {
  const apart = async (/** @type {number} */ at) => (await Promise.all([bulk(ids.slice(0, at), how), bulk(ids.slice(at), how)])).flat();
  if (ids.length > 32) return apart(32);
  return ids.length ? read(`/api/series/bulk?${how}&series=${ids}`).catch((error) => { if (error.status !== 404 && error.status !== 400) throw error; return ids.length > 1 ? apart(ids.length >> 1) : [{ type: "", data: [] }]; }) : [];
};
/** A candle counts as its close. @param {any} v */
const plain = (v) => (Array.isArray(v) ? v.at(-1) : v);

/** Every day of a number worked out by a formula, # in it for the number. @param {string} id @param {string} of */
const worked = async (id, of) => (await read(`/api/series/compute?index=day1&formula=${encodeURIComponent(of.replace("#", id))}`)).data;
/** Whole lives, of each week the average of its days, and what each is now: the two are never mixed. */
export const lives = /** @type {Map<string, number[]>} */ (new Map());
export const today = /** @type {Map<string, Life>} */ (new Map());
/** The same lives by the day, for a finger to read; not of those read by the week. */
export const daily = /** @type {Map<string, (number | null)[]>} */ (new Map());
/** Those the server gives no value of by the day: not in `today`, nor asked for again until all is. @type {Set<string>} */
const gone = new Set();
/** Whether all a row shows of a number has been read. @param {string} id */
export const known = (id) => lives.has(id) && (today.has(id) || gone.has(id));
/** The number a hill is drawn from. (A candle's is its closes: the price, a quarter of the size. Three whole lives, candles among them, are more than the server gives at once.) @param {string} id */
const drawnFrom = (id) => (id === "price_ohlc" ? "price" : id);
/** Reads them in sets, each kept as it comes: one that fails takes no other with it, and once all are done the first failure is told.
 * @param {{ id: string, dated: string, full?: boolean, share?: boolean, of?: string }[]} asked full: only a day that is over says something, so it stands at yesterday; share: a part of something, 0.05, written 5%
 * @param {{ many?: boolean, kept?: () => void }} [how] many: too many to read by the day: each week then stands at its last; kept: hears of each set */
export async function fetchLines(asked, { many = false, kept = () => {} } = {}) {
  const made = asked.filter((a) => a.of && !lives.has(a.id));
  asked = asked.filter((a) => !a.of);
  const full = new Set(asked.filter((a) => a.full).map((a) => a.id)), share = new Set(asked.filter((a) => a.share).map((a) => a.id));
  const sets = [
    ...made.map(async ({ id, of = "" }) => { const days = await worked(id, of).catch((error) => { if (error.status !== 404) throw error; return []; }); daily.set(id, days); lives.set(id, weeksOf(days)); today.set(id, { type: "FeeDollars", value: days.at(-1) }); }),
    ...["week1", "day1"].flatMap((index) => {
      const ids = asked.filter((a) => (many && a.dated === "week1" ? "week1" : "day1") === index && a.dated && !lives.has(a.id)).map((a) => a.id), from = [...new Set(ids.map(drawnFrom))], days = index === "day1", size = days ? 3 : from.length; // (Three whole lives by the day are all the server gives at once.)
      return Array.from({ length: Math.ceil(from.length / size) }, async (_, i) => {
        const set = from.slice(i * size, (i + 1) * size), all = await bulk(set, `index=${index}`);
        for (const id of ids) {
          const { type, data, end } = all[set.indexOf(drawnFrom(id))] ?? {};
          if (!data) continue;
          const life = (full.has(id) && days ? data.slice(0, -1) : data).map(plain);
          lives.set(id, days ? weeksOf(life) : life.map(Number));
          // (Its last day is what it is now, but for what moves with the price, which needs the price of the same answer beside it.)
          if (days) daily.set(id, life), moves(id) || stands(id, type, life.at(-1), end, share);
        }
      });
    }),
    fetchToday(asked.filter((a) => a.dated && (moves(a.id) || (many && a.dated === "week1"))).map((a) => a.id), full, share),
  ];
  const failed = (await Promise.allSettled(sets.map((set) => set.then(kept)))).find((set) => set.status === "rejected");
  if (failed) throw failed.reason;
}
/** Keeps what a number is now. @param {string} id @param {string} type "" where the server has none @param {any} value @param {number} [end] one past the last day the server has @param {Set<string>} [share] @param {any} [price] */
function stands(id, type, value, end = 0, share, price) {
  if (!type) return void gone.add(id);
  newest = Math.max(newest, end - 1);
  today.set(id, { type: share?.has(id) ? "Share" : type, value: value ?? null, block: value ?? null, price });
}
/** What each is now. @param {string[]} asked @param {Set<string>} [full] @param {Set<string>} [share] */
export async function fetchToday(asked, full, share) {
  const lacking = asked.filter((id) => !today.has(id) && !gone.has(id)), ids = [...new Set(lacking.some(moves) ? ["price", ...lacking] : lacking)];
  const [all] = await Promise.all([bulk(ids, "index=day1&start=-2"), lacking.some(moves) && watchPrice(true)]);
  // (The price beside each that moves with it is of the same answer: read a block apart, "down 44%" would be off by what the price did in between.)
  const price = plain(all[ids.indexOf("price")]?.data.at(-1));
  all.forEach(({ type, data, end }, i) => stands(ids[i], type, plain(data.at(full?.has(ids[i]) ? -2 : -1)), end, share, price));
  carry();
}

/** Whether a number's day is worked out over the whole day, or taken from its last block: only the first can be held against other days. Its description says which; one not asked, or without an answer, isn't here. @type {Map<string, boolean>} */
const wholeDay = new Map();
/** @param {string} id */
const learn = async (id) => wholeDay.set(id, /any other period (is worked out over all of it|has the (highest|lowest) of its blocks)/.test((await read(`/api/series/${id}`)).description ?? ""));
/** Whether only a day that is over says something of it: how many blocks the largest pool found, or how many addresses were used, means nothing an hour into a day. @param {Shown} x */
export const fullDay = (x) => (/^(Count32|PoolSlug)$/.test(x.p.type) && !!wholeDay.get(x.n[0])) || x.p.rows.some((row, r) => row[spot(x, r)] === "day");

/** The seven, each with the number the front shows of it. Here, not asked for: they stand on the first screen whatever the server does. @type {Subject[]} */
export const subjects = [
  { name: "Price", slug: "price", face: "price", says: "", after: "for one bitcoin" },
  { name: "Coins", slug: "coins", face: "circulating_supply", says: "", after: "exist" },
  { name: "Fees", slug: "fees", face: "tx_fee_median", of: "tx_fee_median * price / 100000000", says: "typically paid", after: "or less is what half of all payments paid today" },
  { name: "Transactions", slug: "transactions", face: "tx_count_sum_24h", says: "a day", after: "sent on Bitcoin in the last 24 hours" },
  { name: "Addresses", slug: "addresses", face: "funded_address_count", says: "with bitcoin", after: "hold bitcoin" },
  { name: "Mining", slug: "mining", face: "coinbase_sum_24h_usd", says: "income a day", after: "paid to Bitcoin miners in the last 24 hours" },
  { name: "Holders", slug: "holders", face: "age_over_6m_supply_share", says: ", coins unmoved for 6 months", after: "of coins unmoved in 6 months" },
];
/** The subjects' files, once read. @type {Map<Subject, Inside>} */
export const files = new Map();
/** @param {Subject} s */
export const inside = async (s) => {
  if (!files.has(s)) {
    /** @type {Inside} */
    const file = await read(`subjects/${s.slug}.json`);
    const plainest = file.groups.flatMap((g) => g.papers).filter((p) => p.dated).map((p) => ({ s, file, p, n: p.numbers[0] }));
    await Promise.all(plainest.filter(oneBlock).map((x) => learn(x.n[0]).catch(() => {})));
    files.set(s, file);
  }
  return /** @type {Inside} */ (files.get(s));
};
/** How many different numbers there are, 0 where the server doesn't say. @type {Promise<number>} */
export const count = read("/api/series/count").then((all) => all.distinct, () => 0);

/** @type {WeakMap<Inside, Map<string, { p: Paper, n: Numbered }>>} */
const places = new WeakMap();
/** Every number of a subject by its id. @param {Inside} file */
export function placesIn(file) {
  let all = places.get(file);
  if (!all) places.set(file, (all = new Map(file.groups.flatMap((g) => g.papers.flatMap((p) => p.numbers.map((n) => /** @type {const} */ ([n[0], { p, n }])))))));
  return all;
}

/** Where a number has its first row of choices. @param {Inside} file */
const before = (file) => (file.whose ? 2 : 1);
/** A number's place in one of its rows, -1 for none. @param {Shown} x @param {number} r */
export const spot = ({ file, n }, r) => Number(n[r + before(file)]);
/** @param {Inside} file @param {string} key */
export const wordOf = (file, key) => file.parts[key].split("|")[0];
const titled = (/** @type {Inside} */ file, /** @type {string} */ key) => file.parts[key].split("|").at(-1) ?? "";
/** @param {Inside} file @returns {Whose[]} */
export const whoseIn = (file) => (file.whose ?? []).flatMap((f, family) => f.of.map((member) => { const [short, note = ""] = member.split("|"); return { word: (f.say ?? "#").replace("#", short), short, note, family }; }));
/** The word for whose a number is, "" for everybody's. @param {Shown} x */
export const whoseOf = ({ file, n }) => (file.whose && n[1] ? whoseIn(file)[n[1]].word : "");

/** A number's name, and what its choices add to it. A choice with … goes around the name: "Awake …". One of many alike (a pool) has its own name.
 * @param {Shown} x @returns {{ name: string, adds: string[] }} */
export function title(x) {
  const { file, p } = x, says = p.rows.flatMap((row, r) => { const key = row[spot(x, r)]; return !key || (p.each && !r) ? [] : [titled(file, key)]; }).filter((t) => t && !p.name.toLowerCase().includes(t));
  const name = p.each ? titled(file, p.rows[0][spot(x, 0)]) : p.name, small = /^[A-Z][a-z’]/.test(name) ? name[0].toLowerCase() + name.slice(1) : name, around = says.find((t) => t.includes("…")), who = whoseOf(x);
  // (These two are named after what they measure: "Supply in loss when rare", "Rare against realized price".)
  const rare = says[0] && (p.name === "Rare for its own past" ? `${says[0][0].toUpperCase()}${says[0].slice(1)} when rare` : p.name === "Rare against one price" ? `Rare against ${says[0]}` : "");
  if (rare) return { name: rare, adds: [...says.slice(1), ...(who ? [who] : [])] };
  return { name: around ? around.replace("…", around.startsWith("…") ? name : small) : name, adds: [...says.filter((t) => t !== around), ...(who ? [who] : [])] };
}
/** What a number is, in a sentence: some of a paper's choices have one of their own. @param {Shown} x */
export const saysOf = (x) => x.p.rows.map((row, r) => x.p.as?.[row[spot(x, r)]]).find(Boolean) ?? x.p.says;
/** Whether a number is one block's, or a day's not over yet: not to be held against whole days. @param {Shown} x */
export const oneBlock = (x) => !wholeDay.get(x.n[0]) && (x.p.type === "Count32" || x.p.rows.some((row, r) => /^\d?(block|today|tx|flag)(:|$)/.test(row[spot(x, r)] ?? "")) || (x.p.rows.some((row) => row[0] === "tx") && !over(x)));
/** A choice of how long a number is counted over. @param {string | undefined} key */
const isWindow = (key) => /^(\d?\d+[hdwmy]|\d?cumulative)$/.test(key ?? "");
/** The row of choices that says over how long it is counted, -1 for none. @param {Shown} x */
const windowRow = (x) => x.p.rows.findIndex((row, r) => row.some(isWindow) && row[spot(x, r)]);
/** How that is said: "in 24 hours", "since 2009". @param {Shown} x */
const over = (x) => { const key = x.p.rows[windowRow(x)]?.[spot(x, windowRow(x))]; return key && isWindow(key) ? titled(x.file, key) : ""; };
/** The price’s highest moment of each day: its record is of any moment, its days are written as they ended. @returns {Promise<number[]>} */
export const highs = async () => (await read("/api/series/price_high/day1")).data.map(Number);
/** The newest day, or the one before it: "today" and "yesterday" while the server keeps up, known before any figure is, so no line changes when the figures come. @param {0 | 1} back */
export const daySaid = (back) => (!newest || newest === dayOf(Date.now()) ? ["today", "yesterday"][back] : `on ${shortDate(newest - back)}`);
/** Whose day it is, where no choice says it. (A server that doesn't tell leaves it unsaid.) @param {Shown} x */
const when = (x) => { const whole = wholeDay.get(x.n[0]); return !x.p.dated || fullDay(x) || whole == null || over(x) ? "" : whole ? daySaid(0) : oneBlock(x) ? "in the last block" : ""; };
/** Which of its numbers a line is, what that means where the name alone would say nothing, and over how long. @param {Shown} x */
export const which = (x) => [...title(x).adds.filter((a) => a !== over(x)), x.p.gloss, span(x)].filter((a) => a != null && a !== "");
/** What a figure is of: "in 24 hours", "today". @param {Shown} x */
export const span = (x) => over(x) || per(x) || when(x);
/** The same number counted over a week, a month or a year, where it has one. @param {Shown} x @param {string} window "1y" @returns {Shown | null} */
const counted = (x, window) => { const r = windowRow(x), c = x.p.rows[r]?.findIndex((key) => key.replace(/^2(?=1)/, "") === window) ?? -1; return c < 0 ? null : chosen(x, r + before(x.file), c); };
/** What stands with a value that adds up, "in 24 hours", "in a week", or that is a whole day's, "yesterday". An average or a middle one is no sum. @param {Shown} x */
export const per = (x) => (fullDay(x) ? daySaid(1) : !x.p.after || x.p.rows.some((row, r) => /^\d?(avg|min|max|median|p\d+)$/.test(row[spot(x, r)] ?? "")) ? "" : over(x) || (oneBlock(x) ? "" : x.p.after));
/** What a line says under its name, but for what its page says for all: whose. @param {Shown} x */
export const gloss = (x) => (x.p.each ? "" : which(x).filter((a) => a !== whoseOf(x) && a !== `in ${x.p.type.toLowerCase()}`).join(", "));
/** Whether its days can stand as a shape: some have none, some are a name for each day. @param {Shown} x */
export const drawable = (x) => x.p.dated !== "" && x.p.type !== "PoolSlug";
/** The name as a line has it under its heading. @param {Paper} p */
export const lineName = (p) => p.short ?? p.name;
/** The few words a sheet says a number in, # in them for it: its own, or its paper's where it is the plainest of its kind, whoever's coins. @param {Shown} x */
export const lineOf = (x) => x.p.own?.[x.n[0]] || (plainest(x) && x.p.line) || "#";
/** @param {Shown} x */
export const plainest = ({ file, p, n }) => { const choices = (/** @type {Numbered} */ m) => m.slice(before(file) + (p.each ? 1 : 0)).join(); return choices(n) === choices(p.numbers[0]); };
/** What its choices change about what it means. @param {Shown} x */
export const extra = (x) => x.p.rows.flatMap((row, r) => x.file.lines?.[row[spot(x, r)]] ?? []).join(" ");

/** The number that has one choice more, and as many of the others as there can be. @param {Shown} x @param {number} at its place in the number (1 is whose, or the first row) @param {number} choice @returns {Shown | null} */
export function chosen(x, at, choice) {
  const all = x.p.numbers.filter((n) => n[at] === choice), same = (/** @type {Numbered} */ n) => n.reduce((/** @type {number} */ sum, v, i) => sum + (i > 0 && v === x.n[i] ? (i === 1 ? 9 : 1) : 0), 0);
  return all.length ? { ...x, n: all.reduce((best, n) => (same(n) > same(best) ? n : best)) } : null;
}
/** The numbers one row of choices leads to, itself among them. @param {Shown} x @param {number} r */
export const choicesOf = (x, r) => x.p.rows[r].flatMap((key, c) => {
  const to = chosen(x, r + before(x.file), c);
  return !to || (x.file.whose && to.n[1] !== x.n[1]) ? [] : [{ word: wordOf(x.file, key), x: to, on: spot(x, r) === c }];
});

/** Over how long it can be counted, itself among them. @param {Shown} x */
export const windows = (x) => { const r = windowRow(x); return r < 0 ? [] : choicesOf(x, r).map((c) => ({ ...c, word: titled(x.file, x.p.rows[r][spot(c.x, r)]) })); };

/** Every other row of choices that says something about this number, itself among them. One that only applies after another choice waits for that; one that can be added to it as it stands is offered. @param {Shown} x */
export const offers = (x) => x.p.rows.flatMap((_, r) => {
  const all = r === windowRow(x) ? [] : choicesOf(x, r), at = r + before(x.file);
  if (all.some((c) => c.on)) return all.length > 1 ? [all] : [];
  const added = all.filter((c) => c.x.n.every((v, i) => !i || i === at || v === x.n[i]));
  return added.length ? [[{ word: "as it is", x, on: true }, ...added]] : [];
});

/** A subject's lines by group, for the coins chosen: the plainest number of each paper; those only an estimate of some coins last. @param {Subject} s @param {Inside} file @param {number} w
 * @returns {{ name: string, shown: Shown[] }[]} */
export function linesOf(s, file, w) {
  const groups = file.groups.map((g) => ({ name: g.name, shown: g.papers.flatMap((p) => {
    const n = file.whose ? p.numbers.find((n) => n[1] === w) : p.numbers[0], x = n && { s, file, p, n };
    if (x && p.each) return p.rows[0].slice(0, p.each).map((_, c) => /** @type {Shown} */ (chosen(x, before(file), c)));
    return x ? [x] : [];
  }).sort((a, b) => Number(!!extra(a)) - Number(!!extra(b))) }));
  const few = file.first.flatMap((id) => { const at = placesIn(file).get(id), x = at && { s, file, ...at }, to = x && (!file.whose || at.n[1] === w ? x : w ? chosen(x, 1, w) : null); return to && (!file.whose || to.n[1] === w) ? [to] : []; });
  const all = few.length ? [{ name: "", shown: few }, ...groups.map((g) => ({ ...g, shown: g.shown.filter((x) => !few.some((y) => y.n === x.n)) }))] : groups;
  return all.filter((g) => g.shown.length);
}
/** A number by its id, in the first subject that has it. @param {string} id @param {Subject} [s] @returns {Shown | null} */
export function find(id, s) {
  for (const subject of s ? [s] : subjects) { const file = files.get(subject), at = file && placesIn(file).get(id); if (at) return { s: subject, file, ...at }; }
  return null;
}
const words = (/** @type {string} */ t) => t.toLowerCase().match(/[a-z0-9]+/g) ?? [];
/** One or many, it is the same word: fee, fees, address, addresses. @param {string} word */
const one = (word) => word.replace(/sses$/, "ss").replace(/([^s])s$/, "$1");
/** What answers once in a list: a paper, or one of many alike. @param {Shown} x */
const once = (x) => (x.p.each ? x.p.rows[0][spot(x, 0)] : x.p);
/** Words that only join others. */
const JOINS = /^(a|an|and|by|for|in|of|on|per|the|to)$/;
/** The lists' own lines that hold every word typed, in their name or in the heading they stand under ("pool", "mining pool"); one named with these words alone, in any order, goes first ("transaction fee", Fee per transaction), then one that begins with them, the shortest before the rest. @param {string} typed @returns {Shown[]} */
function listed(typed) {
  const telling = (/** @type {string} */ said) => words(said).filter((w) => !JOINS.test(w)).map(one), asked = telling(typed);
  if (!asked.length) return [];
  const place = (/** @type {string} */ said) => { const all = telling(said), at = asked.map((a) => all.findIndex((w) => w.startsWith(a))); return at.includes(-1) ? Infinity : new Set(at).size === all.length ? -1 : at[0] ? 2 : 0; };
  const lines = subjects.flatMap((s) => linesOf(s, /** @type {Inside} */ (files.get(s)), 0).flatMap((g) => g.shown.map((x) => { const { name } = title(x); return { x, at: Math.min(x.p.each ? Infinity : place(name), place(`${g.name} ${s.name} ${x.p.gloss ?? ""}`) + 1), more: x.p.each ? 1 : words(name).length }; })));
  return lines.filter(({ at }) => at < Infinity).sort((a, b) => a.at - b.at || a.more - b.more).map(({ x }) => x);
}
/** @type {Record<string, string>} */
const WINDOWS = { year: "1y", yearly: "1y", annual: "1y", month: "1m", monthly: "1m", week: "1w", weekly: "1w" };
/** What people call what stands here under another name; and words of a question that name nothing ("how much does it cost to send bitcoin"). @type {Record<string, string>} */
const SAID = { cost: "fee", payment: "transaction", send: "transaction", sending: "transaction", ...Object.fromEntries("how much what does do is it i a an the bitcoin btc".split(" ").map((w) => [w, ""])) };
/** Whole questions, and names no number here has, by what they are after. @type {[RegExp, string][]} */
const ASKED = [
  [/^how many (bitcoins?|btc|coins)\b(?!.*\b(left|remain\w*|lost|day)\b)/, "supply"],
  [/\b(left|remain\w*)\b/, "still to be mined"],
  [/^(how much|what) (is|are|does) (a |an |one |1 )?(bitcoins?|btc)( worth| cost)?$/, "price"],
  [/\b(people|own|owners?|users?|wallets?)\b/, "addresses"],
  [/^miners?$/, "mining"],
  [/^hodlers?$/, "holders"],
  [/^whole ?coin(er)?s?$/, "addresses with 1 btc or more"],
  [/\blost\b/, "burned"],
  [/\breward\b/, "new coins"],
  [/\b(usual|typical) (payment|fee)s?\b|\baverage payments?\b/, "fees"],
];
/** What was typed, answered by the lists' own lines, then by the server's search in its order; a paper answers once, with the first of its numbers found, and one named just as typed comes first.
 * Who types a subject's name gets its own number, the same for a year, then what people ask first of it. A year, a month or a week typed with the rest is how long it is counted over.
 * met: whether the first is what was asked for. The server will say so itself (after the 24th); until then, that every word typed begins one of its own. @param {string} typed @returns {Promise<{ found: Shown[], met: boolean }>} */
export async function answers(typed) {
  // (Every number opens on what it is now, and most count a day: to say so asks for nothing more.)
  const asking = words(typed).join(" "), plain = asking.replace(/\b(now|current(ly)?|today|latest|daily|(per|a|each|every) day)\b/g, "").trim(), after = ASKED.find(([question]) => question.test(plain))?.[1] ?? plain;
  if (after && after !== asking) return answers(after);
  const said = words(typed), window = said.map((w) => WINDOWS[w]).find(Boolean), rest = said.filter((w) => !WINDOWS[w] && !/^(last|past|this|over|in|for|per|the|an?|1)$/.test(w)).join(" ");
  if (window && rest) {
    await Promise.all(subjects.map(inside));
    if (!listed(typed).length) { const { found, met } = await answers(rest); return { found: [...new Map(found.map((x) => counted(x, window) ?? x).map((x) => [x.n[0], x])).values()], met }; }
  }
  const [ids] = await Promise.all([read(`/api/series/search?q=${encodeURIComponent(typed)}`), Promise.all(subjects.map(inside))]), own = listed(typed), found = new Map(own.map((x) => [once(x), x]));
  for (const id of /** @type {string[]} */ (ids)) {
    let x = find(id);
    if (!x) continue;
    // One block's or one transaction's own is shown as a day's, like everything else in a list.
    const { p, file } = x, r = p.rows.findIndex((row, r) => /^\d?(block|today|tx|flag)(:|$)/.test(row[spot(/** @type {Shown} */ (x), r)] ?? ""));
    if (r >= 0) x = chosen(x, r + before(file), Number(p.numbers[0][r + before(file)])) ?? x;
    // Nor is one of many alike shown to who didn't ask for it by name, or in bitcoin what everywhere else stands in dollars.
    if (p.each && !words(title(x).name).some((w) => words(typed).some((t) => t.length > 2 && w.startsWith(t)))) continue;
    const u = p.rows.findIndex((row) => /^\d?(usd|btc)$/.test(row[0])), unit = u < 0 ? -1 : Number(p.numbers[0][u + before(file)]);
    if (unit >= 0 && spot(x, u) >= 0 && !/btc|bitcoin|usd|dollar/i.test(typed)) x = chosen(x, u + before(file), unit) ?? x;
    if (!found.has(once(x))) found.set(once(x), x);
  }
  const [word, ...more] = words(typed), asked = word && !more.length && subjects.find((s) => one(s.slug) === one(word));
  if (asked) {
    const file = /** @type {Inside} */ (files.get(asked)), face = find(asked.face, asked), few = linesOf(asked, file, 0)[0].shown.filter((x) => x.p !== face?.p), first = [face, face && counted(face, "1y"), ...few].filter((x) => !!x), had = new Set(first.map(once));
    return { found: [...first, ...[...found].flatMap(([p, x]) => (had.has(p) ? [] : [x]))], met: true };
  }
  const all = [...found.values()], named = all.findIndex((x) => words(title(x).name).join(" ") === words(typed).join(" "));
  // (Its name alone asks for the plainest of its numbers, everybody's.)
  if (named >= 0) { const [x] = all.splice(named, 1), id = x.p.numbers[0][0]; all.unshift(x.p.each ? x : find(id) ?? x); }
  const first = all[0] ? words([title(all[0]).name, ...title(all[0]).adds, all[0].s.name, all[0].p.says, all[0].n[0]].join(" ")) : [];
  const met = own.length > 0 || said.every((w) => first.some((o) => o.startsWith(w) || w.startsWith(o) && o.length > 3)), meant = said.map((w) => SAID[w] ?? SAID[one(w)] ?? w).filter(Boolean).join(" ");
  if (!met && meant && meant !== said.join(" ")) { const other = await answers(meant); if (other.met) return other; }
  return { found: [...new Map(all.map((x) => [x.n[0], x])).values()], met };
}

/** @param {string} slug */
const poolName = (slug) => files.get(subjects[5])?.parts[`pool:${slug}`]?.split("|")[0] ?? slug;

/** A value in a line; a pool by its name. @param {string} type @param {any} v @param {any} [beside] */
export const brief = (type, v, beside) => (type === "PoolSlug" ? poolName(v ?? "") || "none" : written(type, v, beside));

/** What a number that has no days is counted by, the finest first. @type {Record<string, string>} */
const EACH = { height: "block", tx_index: "transaction", txin_index: "input", txout_index: "output", op_return_output_index: "OP_RETURN", p2ms_output_index: "bare multisig output", empty_script_output_index: "empty script", unknown_script_output_index: "unknown script", difficulty_epoch: "difficulty period", halving_epoch: "halving" };
/** One number whole: its days where it has any, its value, what that is and how it stands against its past. @param {Shown} x */
export async function numberOf(x) {
  const id = x.p.base ?? x.n[0];
  if (x.p.dated) await learn(id).catch(() => {});
  // (One for each transaction may have a total a day beside; that is no transaction's.)
  const about = await read(`/api/series/${id}`), dated = about.indexes.includes("day1") && !about.indexes.includes("tx_index"), by = Object.keys(EACH).find((index) => about.indexes.includes(index)) ?? about.indexes[0];
  const [every, latest, many] = dated ? [x.p.of ? await worked(id, x.p.of) : (await read(`/api/series/${id}/day1`)).data] : [null, await read(`/api/series/${id}/${by}/latest`), await read(`/api/series/${id}/${by}/len`)];
  const type = x.p.share ? "Share" : dated && x.p.of ? "FeeDollars" : about.type, itself = dated && x.p.of ? write(about.type, (await read(`/api/series/bulk?index=day1&start=-2&series=${id}`))[0].data.at(-1)) : "";
  /** @type {(number | null)[] | null} */
  const life = !every || typeof every.at(-1) === "string" ? null : every.map(plain);
  if (every) newest = Math.max(newest, every.length - 1);
  if (fullDay(x)) life?.pop();
  if (life && moves(id)) { await fetchToday([id]); life[life.length - 1] = today.get(id)?.value ?? null; }
  const tops = id === "price" && life ? await highs() : life;
  if (tops && id === "price") tops[tops.length - 1] = Math.max(Number(tops[tops.length - 1]), livePrice);
  if (about.type === "PoolSlug") await inside(subjects[5]);
  const said = (/** @type {any} */ v) => (about.type === "PoolSlug" ? poolName(v) : single(write(type, v))), meaning = (await read("sentences.json")).reduce((/** @type {string} */ all, /** @type {[string, string]} */ [was, now]) => all.replace(new RegExp(was, "g"), now), about.description ?? "");
  if (!life) return { type, itself, meaning, life, tops: life, start: 0, value: said(every ? every.at(fullDay(x) ? -2 : -1) : latest), stands: every ? (fullDay(x) ? "" : "Up to the last block.") : `The latest of ${brief("", many)}: there is one for each ${EACH[by] ?? by.replace(/_(address|output)_index$/, "").toUpperCase()}.` };
  // What each block adds, a day has in all: the last block's own is the number, where it is known, and today, not over yet, isn't drawn.
  const adds = about.accumulation === "flow", blocks = adds && about.indexes.includes("height"), last = life.findLastIndex((v) => v != null);
  const value = said(blocks ? await read(`/api/series/${id}/height/latest`) : life[last]);
  if (adds) life.pop();
  const stands = blocks ? "In the last block. The line adds up each day’s blocks." : adds ? "Up to the last block. The line stops at the last full day." : oneBlock(x) ? "In the last block." : "";
  return { type, itself, meaning, life, tops, start: begins(life), value, stands, over: adds };
}
