// @ts-check
// What the page reads from the chain, how it is said, and every size there is.
import { BitviewClientBase, BitviewError } from "/modules/bitview-client/core.js";

export const COIN = 1e8, ALL = 21e6 * COIN, PIZZAS = 10_000 * COIN, PIZZA_BLOCK = 57_043; // (paid in a1075db5…5d48d, 22 May 2010)
export const CROWD = 1000 * COIN; // from here on each address is a dot
export const PEOPLE = 8.3e9; // alive in 2026: the United Nations’ estimate (World Population Prospects 2024), the one number here that isn’t the chain’s
export const STUCK = 2615.67 * COIN; // in 25 payments whose own rule can only fail, 2,609.36 of it in one block, 28 October 2011: counted over the chain at block 981,369; the server has no series of it yet. Such a coin never comes back, so “at least” stays true
export const MOST = 500_000 * COIN, MOST_DAY = Date.UTC(2011, 10, 16); // the most one address ever got at once (29a3efd3…3bdbcf, block 153,509, which moved 50,000 to another besides): every block that moved more than that in all was read, at block 981,429
export const DUST = 294; // satoshis: Bitcoin Core passes no smaller amount on to today's usual kind of address (3 satoshis for each of the 98 bytes it takes)
export const DAY = (/** @type {number} */ i) => Date.UTC(2009, 0, 1 + i); // the chain's days are counted from there
export const dayAt = (/** @type {number} */ ms) => (ms - DAY(0)) / 864e5;
export const SERIES = ["tx_fee_median", "tx_fee_max", "subsidy", "burned_cumulative", "circulating_supply", "unmined_supply", "block_size_cumulative",
  "subsidy_sum_24h", "subsidy_sum_1y", "fees_cumulative", "transfer_volume_sum_24h", "patoshi_supply", "supply_in_loss", "age_over_15y_supply"];

/** What has been read so far, amounts in satoshis.
 * @type {{ price?: number | null, addresses?: ReturnType<typeof holders> | null, now?: Record<string, number> | null, height?: number, made?: number[] | null, days?: number[] | null, at?: Date }} `made`: all there was at the end of each day since 1 January 2009; `days`: each one's price; `at`: when the price was read */
export const known = {};

/** Addresses by what they hold, from the breakdown's steps: how many hold an amount or more, and the amount a share of them reach. @param {any} d */
export function holders(d) {
  const edges = d.edges.map((/** @type {number} */ e) => e * COIN), n = edges.map(() => 0), held = edges.map(() => 0);
  for (const g of d.groups) g.bins.bin.forEach((/** @type {number} */ b, /** @type {number} */ i) => { n[b] += g.bins.count[i]; held[b] += g.bins.supply[i] * COIN; });
  const over = [...n, 0];
  for (let i = n.length - 1; i >= 0; i--) over[i] += over[i + 1];
  const last = n.findLastIndex(Boolean), top = n[last] === 1 ? held[last] : null;
  return {
    count: d.count, top,
    /** Between two steps the count is read off a straight line on the steps' own scale. @param {number} v */
    over(v) {
      const i = edges.findLastIndex((/** @type {number} */ e) => e <= v * (1 + 1e-9));
      if (i <= 0) return over[1];
      if (i >= n.length - 1) return 0;
      const t = Math.max(0, Math.log(v / edges[i]) / Math.log(edges[i + 1] / edges[i]));
      return top && v <= top ? Math.max(1, Math.round(over[i] - n[i] * t)) : i >= last && top ? 0 : Math.round(over[i] - n[i] * t);
    },
    /** About what each address from one amount to another holds: spread evenly over its step, a step being some 15% wide. @param {number} from @param {number} to */
    each: (from, to) => edges.flatMap((/** @type {number} */ e, /** @type {number} */ i) => e * 1.001 < from || e * 1.001 > to ? [] : Array.from({ length: n[i] }, (_, j) => n[i] === 1 ? held[i] : e * (edges[i + 1] / e) ** ((j + 0.5) / n[i]))),
    /** How many of the fullest addresses hold so much together. @param {number} want */
    fullest(want) {
      let i = n.length - 1, sum = 0;
      for (; i >= 0 && sum + held[i] < want; i--) sum += held[i];
      return i < 0 ? d.count : over[i + 1] + Math.round(n[i] * (want - sum) / held[i]);
    },
    /** @param {number} share */
    reach(share) {
      const want = d.count * share, i = over.findLastIndex((c) => c >= want);
      return edges[i] * (edges[i + 1] / edges[i]) ** ((over[i] - want) / n[i]);
    },
  };
}

/* ---- Reading: each answer on its own; a missing one leaves its sizes out until it is asked for again. ---- */
const client = new BitviewClientBase({ baseUrl: location.origin, memCache: false, browserCache: false });
/** @param {string} path @returns {Promise<any>} */
async function get(path) {
  try {
    return await client.getJson(path);
  } catch (error) {
    // (The server's own words, which come with a code, else ours: a browser's are "Failed to fetch", and what stands before the server answers with a page of its own.)
    if (error instanceof BitviewError && error.code) throw error;
    throw new Error(error instanceof BitviewError ? `The server answered ${error.status}.` : "This server couldn’t be reached.", { cause: error });
  }
}
/** @type {Record<string, () => Promise<Partial<typeof known>>>} */
const READS = {
  "the price": async () => ({ price: (await get("/api/v1/prices")).USD, at: new Date() }),
  addresses: async () => ({ addresses: holders(await get("/api/address/breakdown")) }),
  supply: async () => {
    /** @type {{ type: string, start: number, data: number[] }[]} */ const all = await get(`/api/series/bulk?index=height&start=-1&series=${SERIES}`);
    return { height: all[0].start, now: Object.fromEntries(all.map((s, i) => [SERIES[i], s.type === "Bitcoin" ? s.data[0] * COIN : s.data[0]])) };
  },
  "each day’s supply and price": async () => {
    /** @type {{ data: number[] }[]} */ const [supply, price] = await get("/api/series/bulk?index=day1&start=0&series=circulating_supply,price_close");
    return { made: supply.data.map((v) => v * COIN), days: price.data };
  },
};
const got = new Set();
/** Why what is missing is missing, by its name. @type {Map<string, Error>} */
export const missing = new Map();
let since = 0; // when everything was last asked for
const aged = () => Date.now() - since > 600_000;
/** Whether something is missing, or all of it is ten minutes old. */
export const old = () => missing.size > 0 || aged();
/** Asks for what isn't there yet, or for everything once it is old: the price, and all the rest at once, each as what it adds to `known`. */
export function ask() {
  if (aged()) { got.clear(); since = Date.now(); }
  missing.clear();
  const take = async (/** @type {string} */ what) => {
    try {
      const found = got.has(what) ? {} : await READS[what]();
      got.add(what);
      return found;
    } catch (error) {
      missing.set(what, /** @type {Error} */ (error));
      return {};
    }
  };
  const [price, ...rest] = Object.keys(READS).map(take);
  return { price, rest: Promise.all(rest).then((all) => /** @type {Partial<typeof known>} */ (Object.assign({}, ...all))) };
}

/** All there was at the end of each year, then so far in this one; or each day's price, the same way. @param {number[]} days */
export const byYear = (days) => {
  const out = [];
  for (let y = 2010; ; y++) {
    const at = dayAt(Date.UTC(y, 0)) - 1;
    if (at >= days.length) return [...out, /** @type {number} */ (days.at(-1))];
    out.push(days[at]);
  }
};

/* ---- Words ---- */
export const group = (/** @type {number} */ n, digits = 0) => n.toLocaleString("en-US", { maximumFractionDigits: digits });
export const three = (/** @type {number} */ n) => n.toLocaleString("en-US", { maximumSignificantDigits: 3 });
export const big = (/** @type {number} */ n) => n >= 1e12 ? `${three(n / 1e12)}\u00a0trillion` : n >= 1e9 ? `${three(n / 1e9)}\u00a0billion` : n >= 1e6 ? `${three(n / 1e6)}\u00a0million` : null;
export const coins = (/** @type {number} */ v) => v < 1e5 ? `${group(v)}\u00a0${Math.round(v) === 1 ? "satoshi" : "satoshis"}` : `${v >= 100 * COIN ? group(v / COIN) : v >= COIN ? group(v / COIN, 3) : three(v / COIN)}\u00a0bitcoin`;
export const usd = (/** @type {number} */ v) => {
  if (!known.price) return "";
  const d = (v / COIN) * known.price;
  return "$" + (big(d) ?? (d < 0.01 ? d.toFixed(5) : d < 9.995 ? d.toFixed(2).replace(".00", "") : group(d)));
};
export const people = (/** @type {number} */ v) => {
  if (!known.addresses) return "";
  const n = known.addresses.over(v);
  return n === 0 ? "No address holds this much" : n === 1 ? "1 address holds this much or more" : `${big(n) ?? (n > 1000 ? three(n) : n)} addresses hold this much or more`;
};

/* ---- The sizes a walk stops at: each on the one it names in `on`, the first ones first where two are too close. ---- */
/** @typedef {{ v: number, name: string, note?: string, on: string }} Size */
/** @returns {Size[]} */
export function sizes() {
  const { price, addresses, now } = known, dollar = price ? COIN / price : 0, over = (/** @type {number} */ n) => group(addresses?.over(n * COIN) ?? 0);
  return /** @type {Size[]} */ ([
    { v: dollar, name: "One dollar", note: "", on: "tiny" },
    { v: now?.tx_fee_median, name: "Usual fee in the latest block", note: "Half the transactions paid less", on: "tiny" },
    { v: now?.tx_fee_max, name: "Biggest fee in the latest block", on: "tiny" },
    { v: price && 5 * dollar, name: "Five dollars", note: "", on: "tiny" },
    { v: 50 * COIN, name: "Made every 10 minutes in 2009", note: now ? `Today it’s ${group(now.subsidy / COIN, 3)}\u00a0bitcoin` : undefined, on: "mid" },
    { v: addresses ? CROWD : 0, name: `${over(CROWD / COIN)} addresses each hold at least`, note: "Each dot is one of them.<br>Lower dots hold more", on: "mid" },
    { v: now && now.burned_cumulative + STUCK, name: "Gone for good: at least", note: "Most of it lost in one mistake,<br>in 2011", on: "mid" },
    { v: addresses ? 5000 * COIN : 0, name: `${over(5000)} addresses each hold at least`, on: "mid" },
  ].filter((s) => s.v));
}
/** The amounts on no walk, smallest first, for the list before the last circle. */
export function others() {
  const { price, addresses, now, days } = known;
  if (!now) return [];
  const top = addresses?.top, then = days?.[dayAt(MOST_DAY)], dearer = price && days ? days.slice(-1000).filter((d) => d > price).length : 0;
  return /** @type {{ v: number, name: string, note?: string }[]} */ ([
    { v: DUST, name: "Payments below this rarely go through", note: "Far too small to see here" },
    { v: now.subsidy_sum_24h, name: "New coins in the last 24 hours", note: `On most days it’s about ${group((now.subsidy / COIN) * 144)}\u00a0bitcoin` },
    { v: top, name: "The most any one address holds", note: top && `One of every ${group(now.circulating_supply / top)} bitcoin there are` },
    { v: now.subsidy_sum_1y, name: "New coins in the last 365 days" },
    { v: now.fees_cumulative, name: "All the fees ever paid" },
    { v: MOST, name: "The most ever moved to one address at once", note: then ? `It was worth $${big((MOST / COIN) * then)} then, in November 2011` : "In November 2011" },
    { v: now.patoshi_supply, name: "Likely held by Satoshi, who invented bitcoin", note: `Spread over about ${group(+(now.patoshi_supply / COIN / 50).toPrecision(2))} addresses` },
    { v: now.transfer_volume_sum_24h, name: "Moved in the last 24 hours", note: "Some moved many times, and some only went back to the sender as change" },
    { v: now.age_over_15y_supply, name: "Not moved for 15 years or more" },
    { v: now.supply_in_loss, name: "Worth less today than when they last moved", note: dearer > 500 ? `On ${dearer === 1000 ? "every one" : dearer} of the last 1,000 days, a bitcoin cost more than now` : undefined },
  ]).filter((o) => o.v).sort((a, b) => a.v - b.v);
}
