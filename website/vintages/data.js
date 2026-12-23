// @ts-check
// Every figure of the page: each year's bitcoin month by month, what it cost, and the price. A picked year comes again day by day.
import { BitviewClientBase, BitviewError } from "/modules/bitview-client/core.js";

/** @typedef {{ year: number, supply: number[], left: number, was: number, cost: number | null, change: number | null, begins: number, ends: number }} Vintage
 * supply: bitcoin that last moved in that year, at the end of each month; left: now; was: when the year ended; cost: 0 before there was a price;
 * change: today's price against the cost, 0.1 is 10% up, null when the server didn't have one of the two; begins, ends: on the page's clock. */
/** @typedef {{ time: number, left: number, price: number }} Day */

const DAY = 864e5, START = 2009, client = new BitviewClientBase({ baseUrl: location.origin, memCache: false, browserCache: false });

/** @param {string} path @returns {Promise<any>} */
async function get(path) {
  try {
    return await client.getJson(`/api/series/${path}`);
  } catch (error) {
    // (The server's own words, else ours: a browser's are "Failed to fetch".)
    throw error instanceof BitviewError ? error : new Error("This server couldn’t be reached.", { cause: error });
  }
}

/** The page's clock counts months since January 2009 began; a month's figure is that of its end, the running month's that of now. Every year so has its exact size on the day it ended.
 * @param {number[]} row @param {number} t @param {number} now */
export function at(row, t, now) {
  const last = row.length - 1;
  if (t >= now) return row[last];
  const i = Math.max(0, Math.min(last - 1, Math.floor(t - 1))), f = (t - 1 - i) / (i === last - 1 ? now - last : 1);
  return row[i] + (row[i + 1] - row[i]) * Math.max(0, Math.min(1, f));
}
/** @param {number} ms */
export const clock = (ms) => {
  const d = new Date(ms), y = d.getUTCFullYear(), m = d.getUTCMonth(), from = Date.UTC(y, m);
  return (y - START) * 12 + m + (ms - from) / (Date.UTC(y, m + 1) - from);
};
/** @param {number} t */
export const time = (t) => {
  const m = Math.floor(t), from = Date.UTC(START, m);
  return from + (t - m) * (Date.UTC(START, m + 1) - from);
};

/** The years there are bitcoin of, those that couldn't be read, the price each day and the first day it had one, what the clock says now, and how to read a year day by day. */
export async function read() {
  /** @type {string[]} */ const found = await get("search?q=vintage_supply&limit=100");
  const all = found.map((s) => Number(/^vintage_(\d{4})_supply$/.exec(s)?.[1])).filter(Boolean).sort();
  const [months, costs, [daily]] = await Promise.all([
    get(`bulk?index=month1&series=${all.map((y) => `vintage_${y}_supply`)}`),
    get(`bulk?index=month1&start=-1&series=${all.map((y) => `vintage_${y}_realized_price`)}`),
    get("bulk?index=day1&series=price"),
  ]);
  /** @type {(number | null)[][]} */ const rows = months.map((/** @type {{ data: (number | null)[] }} */ s) => s.data);
  /** @type {number[]} */ const prices = daily.data;
  const last = rows[0].length - 1, price = prices[prices.length - 1], now = Math.min(last + 1, Math.max(last + 0.01, clock(Date.now())));
  const years = all.map((year, i) => {
    const supply = rows[i].map((v) => v ?? 0), cost = costs[i].data[0], begins = (year - START) * 12, ends = Math.min(now, begins + 12);
    return { year, supply, left: supply[last], was: at(supply, ends, now), cost, change: cost == null || price == null ? null : cost ? price / cost - 1 : Infinity, begins, ends };
  });
  const day0 = Date.UTC(START, 0);
  /** @param {number} t */
  const priceAt = (t) => prices[Math.max(0, Math.min(prices.length - 1, Math.floor((time(t) - day0) / DAY)))];
  /** A year day by day: from its end, or from its beginning while it runs; and beside it other series of the same days.
   * @param {number} year @param {boolean} running @param {string[]} [others] @returns {Promise<{ days: Day[], others: number[][] }>} */
  const days = async (year, running, others = []) => {
    const [left, ...rest] = await get(`bulk?index=day1&start=${year}-${running ? "01-01" : "12-31"}&series=${[`vintage_${year}_supply`, ...others]}`);
    // (A day begun since the prices were read has the last of them.)
    return { days: left.data.map((/** @type {number} */ v, /** @type {number} */ i) => ({ time: day0 + (left.start + i) * DAY, left: v, price: prices[left.start + i] ?? price })), others: rest.map((s) => s.data) };
  };
  return { years: years.filter((y, i) => rows[i][last] !== null && y.was), missing: all.filter((_, i) => rows[i][last] === null), priceAt, priced: day0 + prices.findIndex((v) => v > 0) * DAY, now, days };
}
