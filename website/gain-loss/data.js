// @ts-check
// Every day since bitcoin had a price: what moved in it had gained and lost since it last moved, against what all bitcoin was worth.
import { BitviewClientBase } from "/modules/bitview-client/core.js";

/** @typedef {{ time: number, gain: number, loss: number, worth: number, price: number, block?: number, until?: number, more?: { gain: number, loss: number } }} Day  time: midnight UTC; gain, loss, worth, price: dollars; block, until: only the last 24 hours have them, their newest block and its time; more: how many days since 2010 gained more, and lost more, where the server counted them */
/** @typedef {"gain" | "loss"} Side */

export const DAY = 864e5;
/** A day as addresses and fields write it: 2026-12-24. */ export const iso = (/** @type {number} */ t) => new Date(t).toISOString().slice(0, 10);
export const FIRST = "2010-08-16";
const FLOWS = ["realized_profit", "realized_loss"];

const client = new BitviewClientBase({ baseUrl: location.origin, memCache: false, browserCache: false });
/** @param {string} path @returns {Promise<readonly { readonly start: number, readonly data: readonly number[] }[]>} */
const get = (path) => client.getJson(`/api/series/${path}`);

/** The last 24 hours, up to the newest block. @returns {Promise<Day>} */
export async function latest() {
  const answer = await get("bulk?index=height&start=-1&series=realized_profit_sum_24h,realized_loss_sum_24h,market_cap,price,timestamp");
  const [gain, loss, worth, price, until] = answer.map((s) => s.data[0]);
  return { /** Its newest block's day: a server behind, or a clock set wrong, moves no day. */ time: Math.floor((until * 1000) / DAY) * DAY, gain, loss, worth, price, block: answer[0].start, until: until * 1000 };
}

/** One figure for each side, counted by the server over the days since 2010. @param {(flow: string) => string} formula @param {string} [end] */
async function counted(formula, end = "") {
  const [gain, loss] = await Promise.all(FLOWS.map(async (flow) => /** @type {{ value: number }} */ (await client.getJson(`/api/series/compute?formula=${encodeURIComponent(formula(flow))}&index=day1&start=${FIRST}${end}`)).value));
  return { gain, loss };
}
/** An ordinary day: of all that are over the middle one, for what was gained and for what was lost, in percent as `share` below. */
export const usual = async () => ({ ...(await counted((flow) => `median(${flow} / market_cap * 100)`, "&end=-1")), worth: 100 });
/** The last 24 hours with how many days had more, asked in one go: the server sets each day against its own last 24 hours. @returns {Promise<Day>} */
export async function newest() {
  const [now, more] = await Promise.all([latest(), counted((flow) => `count(${flow} / market_cap > last(${flow}_sum_24h / market_cap))`)]);
  return { ...now, more };
}

/** All days, or the last few, oldest first; the running one is the last 24 hours. Two requests: the server answers at most 20,000 values in one. @param {Promise<Day>} live @param {string | number} [start] @returns {Promise<Day[]>} */
export async function read(live, start = FIRST) {
  const [flows, levels, now] = await Promise.all([get(`bulk?index=day1&start=${start}&series=${FLOWS}`), get(`bulk?index=day1&start=${start}&series=market_cap,price_close`), live]);
  const [gain, loss, worth, price] = [...flows, ...levels].map((s) => s.data), /** The server's rows begin with 2009. */ from = Date.UTC(2009, 0, 1 + flows[0].start);
  const days = gain.map((g, i) => /** @type {Day} */ ({ time: from + i * DAY, gain: g, loss: loss[i], worth: worth[i], price: price[i] }));
  return [...days.filter((d) => d.time < now.time && d.worth), now];
}

/** What a day, or days taken together, gained or lost, in percent of what all bitcoin was worth. @param {{ gain: number, loss: number, worth: number }} day @param {Side} side */
export const share = (day, side) => (day[side] / day.worth) * 100;

/** Days taken together: their dollars added up, against what all bitcoin was worth on average; no days at all are nothing of anything. @param {Day[]} days */
export const together = (days) => {
  const sum = (/** @type {"gain" | "loss" | "worth"} */ of) => days.reduce((all, d) => all + d[of], 0);
  return { gain: sum("gain"), loss: sum("loss"), worth: sum("worth") / days.length || 1 };
};

/** The larger side of a day, or of days taken together. @param {{ gain: number, loss: number }} day @returns {Side} */
export const larger = (day) => (day.loss > day.gain ? "loss" : "gain");

export const yearOf = (/** @type {{ time: number }} */ day) => new Date(day.time).getUTCFullYear();
/** The first moment of a day's month, UTC. @param {number} time */
export const monthOf = (time) => { const d = new Date(time); return Date.UTC(d.getUTCFullYear(), d.getUTCMonth()); };

/** A day taken apart, or the last 24 hours: how many bitcoin had gained (or kept) and how many had lost, and what all bitcoin that sat still would have. @param {Day} day */
export async function parts(day) {
  const [at, tail] = day.block ? ["height&start=-1", "_sum_24h"] : [`day1&start=${iso(day.time)}&end=${iso(day.time + DAY)}`, ""];
  const [up, down, over, under] = (await get(`bulk?index=${at}&series=transfer_volume_in_profit${tail},transfer_volume_in_loss${tail},unrealized_profit,unrealized_loss`)).map((s) => s.data[0]);
  return { sent: { gain: up, loss: down }, still: { gain: over, loss: under } };
}
