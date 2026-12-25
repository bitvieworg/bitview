// @ts-check
// What the page reads from Bitview, and how one day's figures stack up. Each table is read by itself, when a section that shows it comes near.
// First today's figures of all of them, a few small answers; then, for a picture through time, its history by the month: more than a phone has
// room for. Weeks come under a hand on a wide screen, and any single day with the days around it when it is asked for. What bitcoin was worth is never asked for: it is the amount at the day's price, as Bitview counts it too.
import { json } from "/assets/read.js";

/** @typedef {"bitcoin" | "cost" | "worth"} Measure @typedef {"bitcoin" | "cost"} Counted what is read, and not worked out */
/** A day's figures by table: in most the upper edge of every band, from the floor up to the whole. @typedef {Record<string, number[]>} Edges */
/** @typedef {{ edges: Edges, price: number }} Reading */

export const START = Date.UTC(2009, 0, 1), DAY = 864e5;
/** The day of the first block, 3 January 2009: before it there is nothing to show. */
export const FIRST = 2;
export const MEASURES = /** @type {Measure[]} */ (["bitcoin", "cost", "worth"]);
export const YEARS = Array.from({ length: new Date().getUTCFullYear() - 2008 }, (_, k) => 2009 + k);

const OLD = ["over_15y", "12y_to_15y", "10y_to_12y", "8y_to_10y", "7y_to_8y", "6y_to_7y", "5y_to_6y", "4y_to_5y", "3y_to_4y", "2y_to_3y", "18m_to_2y", "1y_to_18m", "9m_to_1y", "6m_to_9m", "5m_to_6m"];
const NEW = ["4m_to_5m", "3m_to_4m", "2m_to_3m", "1m_to_2m", "1w_to_1m", "1d_to_1w", "1h_to_1d", "under_1h"], AGES = [...OLD, ...NEW];
const DOWN = ["40_to_50", "30_to_40", "20_to_30", "10_to_20", "0_to_10"], UP = ["100_to_200", "200_to_300", "300_to_500", "500_to_1000", "over_1000"];
const SIZES = ["over_100k_btc", "10k_to_100k_btc", "1k_to_10k_btc", "100_to_1k_btc", "10_to_100_btc", "1_to_10_btc"], KINDS = ["p2wpkh", "p2wsh", "p2tr", "p2a", "p2sh", "p2pkh"];
const SMALL = [["1_to_10_sats", "10_to_100_sats", "100_to_1k_sats"], ["1k_to_10k_sats", "10k_to_100k_sats", "100k_to_1m_sats"], ["1m_to_10m_sats", "10m_to_100m_sats"], ["1_to_10_btc", "10_to_100_btc"], ["100_to_1k_btc", "1k_to_10k_btc", "10k_to_100k_btc", "over_100k_btc"]];
/** All coins side by side, the cheapest first: what they cost each, a step every 5% of them. */
const COSTS = ["min", ...Array.from({ length: 19 }, (_, k) => k === 9 ? "by_coin_median" : `by_coin_p${5 * k + 5}`), "max"].map((at) => `cost_basis_${at}`);
/** Every step of gain and loss, the deepest loss first. */
const TENS = Array.from({ length: 10 }, (_, k) => `${10 * k}_to_${10 * k + 10}`), STEPS = [...TENS.toReversed().map((p) => `loss_${p}`), ...[...TENS, ...UP].map((p) => `profit_${p}`)].map((p) => `${p}_percent`);
/** Bedrock's levels, the deepest first: seven under its floor, ten above it. */
const DEEP = ["below_p99_999_F", "between_p99_99_and_p99_999_Fs", "between_p99_9_and_p99_99_Fs", "between_p99_5_and_p99_9_Fs", "between_p99_and_p99_5_Fs", "between_p98_and_p99_Fs", "between_p95_and_p98_Fs"], ABOVE = ["below_p10", ...["p10_and_p20", "p20_and_p30", "p30_and_p40", "p40_and_median", "median_and_p60", "p60_and_p70", "p70_and_p80", "p80_and_p90"].map((p) => `between_${p}`), "above_p90"].map((p) => `cost_basis_above_p95_F_${p}`), LEVELS = [...DEEP, ...ABOVE].map((l) => l.replace("F", "supply_floor"));
/** The pools that made the most, and those Bitview has no name for. */
const POOLS = ["f2pool", "antpool", "btcguild", "braiinspool", "unknown"];
/** All there will ever be. */
export const MOST = 20999999.9769;
/** The ages as rows: over 10 years, 5 to 10, 2 to 5, 1 to 2, 5 to 12 months, 1 to 5, under 1. How many of `AGES` each takes. */
const RUNS = [3, 4, 3, 2, 3, 4, 4];

const sum = (/** @type {number[]} */ v) => v.reduce((a, b) => a + b, 0), climb = (/** @type {number[]} */ v, from = 0) => v.map((x) => (from += x));
const cutUp = (/** @type {number[]} */ v, /** @type {number[]} */ runs) => { let at = 0; return runs.map((n) => sum(v.slice(at, (at += n)))); };
/** Where runs of bands end. */
const ends = (/** @type {number[]} */ edges, /** @type {number[]} */ runs) => climb(runs, -1).map((k) => edges[k]);
/** The series of each measure by its own ending. */
const by = (/** @type {string[]} */ stems) => (/** @type {Counted} */ m) => stems.map((s) => `${s}_${m === "cost" ? "realized_cap" : "supply"}`);
/** Read for bitcoin alone. */
const once = (/** @type {string[]} */ ids) => (/** @type {Counted} */ m) => m === "cost" ? [] : ids;

/** What a day's own figures are, and all of it together. @typedef {{ v: number[], whole: number, price: number, edges: Edges }} Read */
/** Each table: its series, and what a day of them makes. `flat` figures aren't bitcoin, have no price and are the same in any measure. `with`: the tables it is worked out from or shown beside.
 * @type {Record<string, { ids: (m: Counted) => string[], edges: (r: Read) => number[], flat?: boolean, with?: string[] }>} */
const TABLES = {
  /** All of it, and the day's price: every other table stands on it. */
  all: { ids: (m) => m === "cost" ? ["realized_cap", "price_close"] : ["circulating_supply", "price_close", "price_ath"], edges: ({ whole }) => [whole] },
  // The last band of a run is what is left.
  age: { ids: by(AGES.map((a) => `age_${a}`)), edges: ({ v, whole }) => [...climb(v.slice(0, -1)), whole] },
  /** The part of each age that counts as in use: a share of it, 0 to 1, as Bitview measured it on that day. */
  awake: { with: ["age"], ids: () => AGES.map((a) => `age_${a}_wakefulness`), edges: ({ v, whole, edges: { age } }) => [...climb(v.map((share, i) => share * (age[i] - (age[i - 1] ?? 0)))), whole] },
  gain: { ids: (m) => [m === "cost" ? "capital_in_loss" : "supply_in_loss", ...by([...DOWN.map((p) => `loss_${p}_percent`), ...UP.map((p) => `profit_${p}_percent`)])(m)],
    edges({ v: [loss, ...v], whole, price }) { const down = v.slice(0, 5), up = v.slice(5), deepest = loss - sum(down), doubled = whole - sum(up); return price ? [deepest, ...climb(down.slice(0, -1), deepest), loss, doubled, ...climb(up.slice(0, -1), doubled), whole] : Array(12).fill(0); } },
  size: { ids: by(SIZES.map((s) => `balance_${s}`)), edges: ({ v, whole }) => [...climb(v), whole] },
  // How many addresses there are by what they hold, the most first: under 0.001 bitcoin, to 0.01, 0.1, 1, and more.
  few: { flat: true, ids: once([...SMALL[0], ...SMALL[1], ...SMALL[2], ...SMALL[3], ...SMALL[4]].map((s) => `balance_${s}_address_count`)), edges: ({ v }) => climb(cutUp(v, [5, 1, 1, 1, 6])) },
  satoshi: { ids: once(["patoshi_supply"]), edges: ({ v: [own], whole }) => [own, whole] },
  // Ever made, so a little more than there is: some was burned since.
  come: { flat: true, ids: once(["unmined_supply"]), edges: ({ v: [left] }) => [MOST - left, MOST] },
  pools: { flat: true, ids: once(["subsidy_cumulative", ...POOLS.flatMap((p) => [`pool_${p}_coinbase_cumulative`, `pool_${p}_fees_cumulative`])]), edges({ v: [made, ...v] }) { const own = POOLS.map((_, k) => v[2 * k] - v[2 * k + 1]), unknown = own.pop() ?? 0; return [...climb(own), made - unknown, made]; } },
  // Rows: how much of each is colored, then where each ends.
  losing: { with: ["age"], ids: (m) => AGES.map((a) => `age_${a}_${m === "cost" ? "capital" : "supply"}_in_loss`), edges: ({ v, price, edges: { age } }) => [...cutUp(v, RUNS).map((x) => price ? x : 0), ...ends(age, RUNS)] },
  stirs: { with: ["age", "awake"], ids: () => [], edges: ({ edges: { age, awake } }) => [...cutUp(awake.slice(0, -1).map((x, i) => x - (awake[i - 1] ?? 0)), RUNS), ...ends(age, RUNS)] },
  /** The chance that coins of each age are spent again, had they gone on moving as until that day. */
  mobile: { with: ["age"], ids: () => AGES.map((a) => `age_${a}_mobility`), edges: ({ v, whole, edges: { age } }) => [...climb(v.map((share, i) => share * (age[i] - (age[i - 1] ?? 0)))), whole] },
  // What moved before there was a price is what is left. (Bitview's next release takes it out of the discount, and from January names it `entry_unpriced`: then it is read, not worked out.)
  entry: { ids: by(["entry_discount", "entry_premium"]), edges: ({ v, whole, price }) => price ? [...climb(v), whole] : [0, 0, 0] },
  steps: { ids: by(STEPS), edges: ({ v, price }) => climb(v.map((x) => price ? x : 0)) },
  both: { ids: (m) => ["lth", "sth"].flatMap((t) => ["loss", "profit"].map((p) => `${t}_${m === "cost" ? "capital" : "supply"}_in_${p}`)), edges: ({ v, price }) => climb(v.map((x) => price ? x : 0)) },
  bedrock: { ids: (m) => LEVELS.map((l) => `bedrock_unweighted_entry_${m === "cost" ? "capital" : "supply"}_${l}`), edges: ({ v, whole }) => [...climb(v), whole] },
  again: { ids: once(["respent_address_supply", "reused_address_supply"]), edges: ({ v: [spent, paid], whole }) => [spent, paid, whole] },
  prices: { flat: true, ids: once(COSTS), edges: ({ v, price }) => price ? v : v.map(() => 0) },
  year: { ids: by(YEARS.map((y) => `vintage_${y}`)), edges: ({ v, whole }) => [...climb(v.slice(0, -1)), whole] },
  piece: { with: ["pieces"], ids: by(SMALL.flat().map((s) => `amount_${s}`)), edges: ({ v }) => climb(cutUp(v, SMALL.map((s) => s.length))) },
  /** How many pieces there are: the same in any measure. */
  pieces: { flat: true, ids: () => SMALL.flat().map((s) => `amount_${s}_utxo_count`), edges: ({ v }) => climb(cutUp(v, SMALL.map((s) => s.length))) },
  kind: { ids: by(KINDS), edges: ({ v, whole }) => [...climb(v), whole] },
  // By when its key was shown: from the start, by a payment, or not yet.
  key: { ids: once(["p2pk", "p2tr", "p2pkh", "p2sh", "p2wpkh", "p2wsh"].map((k) => `${k}_exposed_address_supply`)), edges: ({ v, whole }) => [...climb(cutUp(v, [2, 4])), whole] },
  keykind: { with: ["kind"], ids: once(["p2wpkh", "p2wsh", "p2tr", "p2sh", "p2pkh", "p2pk"].map((k) => `${k}_exposed_address_supply`)), edges: ({ v, edges: { kind } }) => [...cutUp(v, [2, 1, 1, 1, 1]), ...ends(kind, [2, 2, 1, 1, 1])] },
  keysize: { with: ["size"], ids: once([...SIZES, ...SMALL.slice(0, 3).flat()].map((s) => `balance_${s}_exposed_address_supply`)), edges: ({ v, edges: { size } }) => [...cutUp(v, [2, 1, 1, 1, 1, 8]), ...ends(size, [2, 1, 1, 1, 1, 1])] },
};
/** The most Bitview gives in one answer: figures, names, and letters of names. */
const FIGURES = 20000, NAMES = 32, LETTERS = 2048;
/** Rows of figures, one a month, a week or a day. @param {string[]} ids @param {"month1" | "week1" | "day1"} index @param {number} start @param {number} end @returns {Promise<number[][]>} */
async function rows(ids, index, start, end) {
  if (!ids.length) return Array(end - start).fill([]); // (Worked out from other tables alone.)
  const calls = [/** @type {string[]} */ ([])], most = Math.min(NAMES, Math.floor(FIGURES / (end - start)));
  for (const id of ids) { const call = /** @type {string[]} */ (calls.at(-1)); if (call.length < most && [...call, id].join().length <= LETTERS) call.push(id); else calls.push([id]); }
  const columns = (await Promise.all(calls.map((ids) => json(`/api/series/bulk?index=${index}&start=${start}${end ? `&end=${end}` : ""}&series=${ids}`)))).flat().map((/** @type {{ data: (number | null)[] }} */ s) => s.data), n = Math.min(...columns.map((c) => c.length)); // (A day may begin between two calls.)
  return Array.from({ length: n }, (_, i) => columns.map((c) => c[i] ?? 0));
}
/** Bitcoin at the day's price. @param {Reading} r @returns {Reading} */
const priced = (r) => ({ price: r.price, edges: Object.fromEntries(Object.entries(r.edges).map(([name, row]) => [name, TABLES[name].flat ? row : row.map((v) => v * r.price)])) });
/** A table and all it stands on, in the order they are worked out. @param {string} name */
const family = (name) => [...new Set(["all", ...(TABLES[name].with ?? []), name])];
/** What a section shows: a table, in a measure, and whether through time. @typedef {[string, Measure, boolean]} Want */
/** A day, and how it stacks up. @typedef {Reading & { day: number }} Step */

export function history() {
  const last = Math.floor((Date.now() - START) / DAY), AROUND = 21, WEEKS = Math.floor((last + 3) / 7) + 1;
  /** A month's figures are its last day's, a week's its Sunday's; the last ones are today's. */
  const months = [], sunday = (/** @type {number} */ week) => Math.min(7 * week + 3, last);
  for (let k = 1; (months.at(-1) ?? 0) < last; k++) months.push(Math.min((Date.UTC(2009, k, 0) - START) / DAY, last));
  /** A table's own figures as they were read, by the day. @type {Record<string, Map<number, number[]>>} */ const store = {};
  /** The days a table's history is drawn from, once it is here: the last of each month. @type {Record<string, number[]>} */ const drawn = {};
  /** And of what is at a loss, those around its worst days, which the end of a month misses. */ let peaks = /** @type {number[]} */ ([]);
  /** What was worked out from them. @type {Record<string, Map<number, Reading>>} */ const worked = {}; /** @type {Record<string, Step[]>} */ const stepped = {};
  /** @type {Record<string, number>} */ const highest = {};
  /** @type {Record<string, Promise<unknown>>} */ const asked = {};
  /** Once, and again only if it failed. @param {string} what @param {() => Promise<unknown>} ask */
  const once = (what, ask) => asked[what] ??= ask().catch((error) => { delete asked[what]; throw error; });
  const source = (/** @type {string} */ name, /** @type {Measure} */ m) => /** @type {Counted} */ (m === "cost" && !TABLES[name].flat ? m : "bitcoin"), key = (/** @type {string} */ name, /** @type {Measure} */ m) => `${source(name, m)} ${name}`;
  const there = (/** @type {string} */ name, /** @type {Measure} */ m, /** @type {number} */ day) => family(name).every((n) => store[key(n, m)]?.has(day));
  const loaded = (/** @type {string} */ name, /** @type {Measure} */ m) => family(name).every((n) => drawn[key(n, m)]);
  /** @param {string} name @param {Measure} m @param {number} day @returns {Reading | null} */
  function at(name, m, day) {
    const own = worked[`${m} ${name}`] ??= new Map(), known = own.get(day); if (known) return known;
    if (!there(name, m, day)) return null;
    /** @type {Edges} */ const edges = {}; let whole = 0, price = 0;
    for (const n of family(name)) { const v = /** @type {number[]} */ (store[key(n, m)].get(day)); if (n === "all") [whole, price] = v; edges[n] = TABLES[n].edges({ v, whole, price, edges }); }
    const reading = m === "worth" ? priced({ edges, price }) : { edges, price }; own.set(day, reading); return reading;
  }
  /** Reads the tables' own figures, many in one request, and keeps each for its day. @param {Counted} from @param {string[]} names @param {"month1" | "week1" | "day1"} index @param {number} start @param {number} end @param {(row: number) => number} dayOf */
  async function read(from, names, index, start, end, dayOf) {
    const lists = names.map((name) => TABLES[name].ids(from)), ids = [...new Set(lists.flat())], all = await rows(ids, index, start, end);
    names.forEach((name, k) => { const own = store[`${from} ${name}`] ??= new Map(), columns = lists[k].map((id) => ids.indexOf(id)); all.forEach((v, i) => { if (!own.has(dayOf(i))) own.set(dayOf(i), columns.map((c) => v[c])); }); });
  }
  /** The tables behind what is wanted, by where they are read. @param {Want[]} wants @returns {[Counted, string[]][]} */
  const behind = (wants) => /** @type {[Counted, string[]][]} */ (["bitcoin", "cost"].map((from) => [from, [...new Set(wants.flatMap(([name, m]) => family(name).filter((n) => source(n, m) === from)))]])).filter(([, names]) => names.length);
  /** A table's history by the month. @param {Counted} from @param {string} name */
  const monthly = (from, name) => once(`${from} ${name}`, async () => { await read(from, [name], "month1", 0, months.length, (i) => months[i]); drawn[`${from} ${name}`] = months.filter((day) => store[`${from} ${name}`].has(day)); });
  /** Today's figures of every table, and how much there was of it all. @param {Counted} from */
  const first = (from) => once(from, async () => {
    await Promise.all([read(from, Object.keys(TABLES).filter((name) => source(name, from) === from), "day1", -1, 0, () => last), monthly(from, "all")]);
    const all = [...store[`${from} all`].values()]; highest[from] = Math.max(...all.map(([v]) => v)); if (from === "bitcoin") highest.worth = Math.max(...all.map(([v, , top]) => v * top)); // (By the highest price until then, so that no day between two months stands out at the top.)
  });
  const load = (/** @type {Want[]} */ wants) => Promise.all(behind(wants).flatMap(([from, names]) => names.map((name) => monthly(from, name))));
  return {
    last, at, first, load, loaded,
    /** Whether anything can be shown in a measure. @param {Measure} m */ has: (m) => m in highest,
    /** The days a table's history is drawn from. @param {string} name @param {Measure} m @returns {Step[]} */
    steps: (name, m) => stepped[`${m} ${name}`] ??= (name === "gain" ? [...new Set([...drawn[key(name, m)], ...peaks])].sort((a, b) => a - b) : drawn[key(name, m)]).filter((day) => there(name, m, day)).map((day) => ({ day, .../** @type {Reading} */ (at(name, m, day)) })),
    /** The nearest day that all of what is wanted, as far as its history is here, has figures of. @param {Want[]} wants @param {number} day */
    nearest(wants, day) {
      const known = wants.filter(([name, m]) => loaded(name, m)); day = Math.max(FIRST, Math.min(last, Math.round(day)));
      for (let k = 0; k < 32; k++) for (const d of [day - k, day + k]) if (d >= FIRST && d <= last && known.every(([name, m]) => there(name, m, d))) return d;
      return day;
    },
    /** The most there has been of the whole. */
    most: (/** @type {Measure} */ m) => highest[m],
    /** Every week too, for a hand that can tell a week from the next. @param {Want[]} wants */
    weekly: (wants) => Promise.all(behind(wants).flatMap(([from, names]) => names.map((name) => once(`${from} ${name} by the week`, () => read(from, [name], "week1", 0, WEEKS, sunday))))),
    /** Sees to it that a day can be read in all that is wanted, and with `around` those beside it soon. @param {Want[]} wants @param {number} day @param {boolean} [around] */
    async near(wants, day, around = false) {
      await Promise.all(behind(wants).map(([from]) => first(from))); await load(wants.filter(([, , through]) => through));
      const lacks = (/** @type {number} */ d) => wants.filter(([name, m]) => d >= FIRST && d <= last && !there(name, m, d)), start = Math.max(0, day - AROUND);
      const days = (/** @type {Want[]} */ wants) => Promise.all(behind(wants).map(([from, names]) => read(from, names, "day1", start, Math.min(last, day + AROUND) + 1, (i) => start + i)));
      const now = lacks(day); if (now.length) { await days(now); if (lacks(day).length) throw new Error(`Bitview gave no figures for day ${day}`); }
      const soon = around && day < last ? [...new Set([-9, 9].flatMap((d) => lacks(day + d)))] : []; if (soon.length) days(soon).catch(() => {}); // (Ahead of need. A failure shows when the day itself is asked for.)
    },
    /** The highest share of the long term and of the loss, and the worst day of every downturn: found by the week, then to the day among all the weeks that come close to it, as one day can stand well over its week's Sunday. */
    async records() {
      const names = ["lth_supply_share", "supply_in_loss_share"], weeks = await rows(names, "week1", 0, WEEKS), YEAR = 52, CLOSE = 5;
      const shares = names.map((_, k) => weeks.map((v, week) => week > 2 * YEAR ? v[k] : 0)), [long, lost] = shares, around = (/** @type {number} */ week) => [Math.max(0, week - 1.5 * YEAR), week + 1.5 * YEAR];
      /** @param {0 | 1} k @param {number} week @returns {Promise<High>} */
      const highest = async (k, week) => {
        const [a, b] = around(week), close = shares[k].flatMap((v, w) => w >= a && w < b && v > shares[k][week] - CLOSE ? [sunday(w)] : []), from = close[0] - 7, days = (await rows([names[k]], "day1", from, Math.min(last, close[close.length - 1] + 7) + 1)).map(([v]) => v), share = Math.max(...days);
        return { day: from + days.indexOf(share), share: share / 100 };
      };
      const [top, ...worst] = await Promise.all([highest(0, long.indexOf(Math.max(...long))), ...lost.flatMap((v, week) => v > 50 && v === Math.max(...lost.slice(...around(week))) ? [highest(1, week)] : [])]);
      return { long: top, loss: worst.reduce((a, b) => b.share > a.share ? b : a), worst };
    },
    /** Reads the days around the worst ones, so that what is at a loss is drawn as high as they are named. @param {High[]} worst */
    async detail(worst) {
      await Promise.all(worst.map(({ day }) => read("bitcoin", ["all", "gain"], "day1", day - 7, Math.min(last, day + 7) + 1, (i) => day - 7 + i)));
      peaks = worst.flatMap(({ day }) => [-7, -3, -1, 0, 1, 3, 7].map((d) => day + d)); for (const m of ["bitcoin", "worth"]) delete stepped[`${m} gain`];
    },
  };
}
/** @typedef {ReturnType<typeof history>} History */
/** @typedef {{ day: number, share: number }} High */
