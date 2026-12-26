// @ts-check
// What the page reads from Bitview's server, and the ages it is read at.
import { json } from "/assets/read.js";

/** Every age the server keeps apart: its name in a series, how it begins in words, and the days at which it ends. */
export const AGES = /** @type {const} */ ([
  ["under_1h", "", 1 / 24], ["1h_to_1d", "an hour", 1], ["1d_to_1w", "a day", 7], ["1w_to_1m", "a week", 30],
  ["1m_to_2m", "a month", 60], ["2m_to_3m", "2 months", 90], ["3m_to_4m", "3 months", 120], ["4m_to_5m", "4 months", 150],
  ["5m_to_6m", "5 months", 180], ["6m_to_9m", "6 months", 270], ["9m_to_1y", "9 months", 365], ["1y_to_18m", "a year", 547.5],
  ["18m_to_2y", "1½ years", 730], ["2y_to_3y", "2 years", 1095], ["3y_to_4y", "3 years", 1460], ["4y_to_5y", "4 years", 1825],
  ["5y_to_6y", "5 years", 2190], ["6y_to_7y", "6 years", 2555], ["7y_to_8y", "7 years", 2920], ["8y_to_10y", "8 years", 3650],
  ["10y_to_12y", "10 years", 4380], ["12y_to_15y", "12 years", 5475], ["over_15y", "15 years", Infinity],
]);
export const LAST = AGES.length - 1;
/** How many of them, the first, are under a day old. */
export const YOUNG = 2;
/** Days in the middle of each age, for the look of its coins. */
export const DAYS = AGES.map(([, , end], i) => Math.sqrt((i ? AGES[i - 1][2] : 0.01) * Math.min(end, 7000)));

/** @typedef {{ days: string[], came: number[], went: number[] }} Turned what reached 15 years on each day, and what older than that moved */

/** One question to the server. One that hangs (seen on December 24, 2026: numbers that never came) is given up after three silent seconds and asked once more, past the browser's own store. @param {string} url */
const ask = (url) => json(url, { limit: 3000 }).catch((error) => { if (!error.silent) throw error; return json(url, { cache: "no-store" }); });
/** The values of some series, 32 at most, a list for each. @param {readonly string[]} series @param {string} days which, as the server counts them @returns {Promise<any[][]>} */
const values = async (series, days) => (await ask(`/api/series/bulk?index=day1&${days}&series=${series}`)).map((/** @type {{ data: any[] }} */ s) => s.data);
/** The newest value of each. @param {readonly string[]} series @returns {Promise<number[]>} */
const latest = async (series) => (await values(series, "start=-1")).map(([v]) => v);
const ofAges = (/** @type {string} */ what) => AGES.map(([age]) => `age_${age}_${what}`);
const middleOf = (/** @type {number[]} */ v) => v.toSorted((a, b) => a - b)[v.length >> 1];

/** At each age the chance that a coin moves within a day. An average would be what a few great days make of it: over 15 years old, four days hold most of all that ever moved. So it is the middle one of the past year's whole days, and nothing where that saw less than one bitcoin move. */
async function usual() {
  const year = (/** @type {string} */ what) => values(ofAges(what).slice(YOUNG), "start=-366&end=-1");
  const [[moved1h, moved1d, stayed1h, stayed1d], lay, went] = await Promise.all([latest(["transfer_volume_sum_1y", "aged_out_supply_sum_1y"].flatMap((s) => ofAges(s).slice(0, YOUNG))), year("supply"), year("transfer_volume")]);
  // Under a day old a coin moves more than once a day: there the chance is what didn't get through to its first day.
  const hour = stayed1h / (stayed1h + moved1h), day = stayed1d / (stayed1d + moved1d);
  return [1 - hour * day, 1 - day, ...went.map((moved, i) => (middleOf(moved) < 1 ? 0 : middleOf(moved.map((v, k) => v / lay[i][k]))))];
}

/** What each part of the page needs, asked at once and waited for apart: a late answer holds up its own part alone. */
export const read = () => ({
  usual: usual(),
  /** All bitcoin by the time it has lain. */
  all: latest(ofAges("supply")),
  /** The latest block's new bitcoin; all there are and all to come. */
  born: Promise.all([ask("/api/series/bulk?index=height&start=-1&series=subsidy"), latest(["circulating_supply", "unmined_supply"])]).then(([[block], supply]) => [block.data[0], ...supply]),
  /** What moved on each of the last 1,092 whole days. */
  week: values(["date", "transfer_volume"], "start=-1093&end=-1").then(([days, moved]) => ({ days, moved })),
  /** Fifteen years untouched, each day of the past year, today too (366 days: twelve whole months can be that long). @type {Promise<Turned>} */
  turned: values(["date", "age_12y_to_15y_aged_out_supply", "age_over_15y_transfer_volume"], "start=-366").then(([days, came, went]) => ({ days, came, went })),
  /** A bitcoin's average price when those untouched for over 15 years last moved, and now. */
  worth: latest(["age_over_15y_realized_price", "price"]),
});
