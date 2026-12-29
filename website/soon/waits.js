// @ts-check
// The past year's waits between blocks, and how long this one has lasted.
import { answered, json } from "/assets/read.js";

/** The wait its share card shows, in minutes: the one for block 981,483, on Christmas Eve 2026, 40 min 14 s by the chain's own times. */ export const POSED = 2414 / 60;
const YEAR = 365 * 86_400, ENOUGH = 57_000; // seconds; and more blocks than a year brings (52,000 or so)
const TIMES = "series/timestamp/height"; // each block's own time, seconds
let skew = 0; // how far the server's clock is ahead of this device's, ms: the wait is counted by the server's, whatever the phone thinks the time is
export const now = () => Date.now() + skew;
export const ask = async (/** @type {string} */ path) => {
  const asked = Date.now(), answer = await answered(`/api/${path}`, { limit: 15_000 }), theirs = Date.parse(answer.headers.get("date") ?? "") + 500 - (asked + Date.now()) / 2;
  if (Math.abs(theirs - skew) > 5000) skew = Math.abs(theirs) > 5000 ? theirs : 0; // (the header has whole seconds, and an answer takes a moment: up to five seconds are no difference)
  if (!answer.ok) throw new Error(`${path} answered ${answer.status}`);
  return answer.json();
};
/** Where in a list that rises the first one stands of which `is` is true: its length if there's none. @param {ArrayLike<number>} list @param {(value: number) => boolean} is */
export function first(list, is) {
  let low = 0, high = list.length;
  while (low < high) { const middle = (low + high) >> 1; if (is(list[middle])) high = middle; else low = middle + 1; }
  return low;
}

/** @type {number[]} */ let times = []; // when each block read was made, in seconds, never running back: at first the last one's, then the past year's and some before too
/** @type {number[]} */ let stamps = []; // the past year's
/** @type {Float64Array} */ let sorted = new Float64Array(); // the waits between them, shortest first
/** @type {(number | null)[]} */ let days = []; // the longest wait of each day, seconds, from January 1, 2009, as the server counts them
/** @type {{ year: number, minutes: number, at: number }[]} */ let years = []; // the longest wait of each, and when it ended, ms
let height = 0; // the highest block seen
let newest = 0; // when it came, ms

/** Reads the blocks above the highest one seen, at first the last one alone: the timer needs no other. (A server that's a block behind the last one asked has none.) @returns {Promise<boolean>} whether there are any */
export async function look() {
  const { start, data } = await ask(`${TIMES}?start=${height ? height + 1 : -1}`);
  if (!data.length || start <= height) return false;
  height = start + data.length - 1;
  newest = Math.min(data[data.length - 1] * 1000, now()); // (its miner's own time: a clock that ran ahead would hold the wait at 0 for minutes, through the blocks after it too)
  times = rising([...times, ...data]); if (count()) measure();
  return true;
}
/** Reads the year before the first block read, 200 KB, and every day's longest wait: what every other part tells of. (Blocks that come meanwhile stand after it.) */
export async function year() {
  const end = height - times.length + 1, [{ start, data }, all] = await Promise.all([ask(`${TIMES}?start=${end - ENOUGH}&end=${end}`), ask("series/block_interval_max/day1")]);
  if (start + data.length !== end) throw new Error(`${TIMES} ends before block ${end}`); // (a server some blocks behind: the gap would count as one long wait)
  days = all.data; times = rising([...data, ...times]); measure();
}
const rising = (/** @type {number[]} */ list) => { let top = 0; return list.map((at) => (top = Math.max(top, at))); };
/** What the waits come to. */
function measure() {
  const since = times[times.length - 1] - YEAR;
  stamps = times.slice(first(times, (at) => at >= since));
  sorted = Float64Array.from(stamps.slice(1), (at, i) => at - stamps[i]).sort();
  years = yearly();
}

/** Whether the newest block, by its hash, is among those read: a server a moment behind has another one. @param {string} hash */
export async function holds(hash) {
  const { start, data } = await ask("series/blockhash/height?start=-1");
  return data[0] === hash && start <= height;
}

/** @type {{ asked: number, answer: Promise<{ since?: number } | undefined> }} */ let health = { asked: 0, answer: Promise.resolve(undefined) };
/** Whether the server itself lags, or hears nothing from its node, and since when (ms): then a long wait may be its own. Asked once for the timer and the payments. */
export function behind() {
  if (Math.abs(Date.now() - health.asked) > 9_000) health = { asked: Date.now(), answer: json("/health", { limit: 8_000 }).then(({ blocks_behind, node_silent_since }) => (blocks_behind > 0 || node_silent_since !== null ? { since: Date.parse(node_silent_since) || undefined } : undefined)) };
  return health.answer;
}

/** Two days whose wait was none: the first five there were, before the second block, and hours of blocks that were replaced. */
const NONE = [Date.UTC(2009, 0, 9), Date.UTC(2010, 7, 15)];
/** The longest wait of each year, and when it ended: a finished one's from its days, the running one's from its blocks. */
function yearly() {
  const last = times[times.length - 1], running = new Date(last * 1000).getUTCFullYear(), all = new Map(), longer = (/** @type {number} */ year, /** @type {number} */ seconds, /** @type {number} */ at) => { if (seconds / 60 > (all.get(year)?.minutes ?? 0)) all.set(year, { year, minutes: seconds / 60, at }); };
  days.forEach((seconds, i) => { const at = Date.UTC(2009, 0, 1 + i), year = new Date(at).getUTCFullYear(); if (seconds && year < running && !NONE.includes(at)) longer(year, seconds, at); });
  for (let i = first(times, (at) => at >= Date.UTC(running) / 1000); i < times.length; i++) longer(running, times[i] - times[i - 1], times[i] * 1000);
  return [...all.values()];
}
/** The longest wait of each year. The minutes are exact: whoever shows them rounds them. */
export const longest = () => years;
const since2011 = () => years.filter(({ year }) => year >= 2011).map(({ minutes }) => minutes); // (only Bitcoin's first two years had waits of hours)
/** The longest wait since 2011, in minutes. */
export const record = () => Math.max(...since2011());
/** The year that last had a wait as long as this: its longest. @param {number} minutes */
export const lastAs = (minutes) => years.findLast((year) => year.minutes >= minutes) ?? years[0];

/** When the last block came, ms. */
export const last = () => newest;
/** The longest wait of each year since 2011, where the past year had none so long: minutes, shortest first. */
export const older = () => since2011().filter((minutes) => minutes * 60 > sorted[sorted.length - 1]).sort((a, b) => a - b);
/** How many minutes more the waits lasted that got this far: one from the middle of every hundredth part of them, so few lines have the true shape of all. @param {number} minutes */
export function ahead(minutes) {
  const long = [...sorted, ...older().map((wait) => wait * 60)], from = first(long, (wait) => wait > minutes * 60), left = long.length - from, n = Math.min(100, left);
  return Array.from({ length: n }, (_, i) => long[from + Math.floor(((i + 0.5) / n) * left)] / 60 - minutes);
}
/** How many waits the past year had: 0 until it is read. */
export const count = () => sorted.length;
/** The highest block seen. */
export const tip = () => height;
export const mean = () => (stamps[stamps.length - 1] - stamps[0]) / sorted.length / 60;
export const blocks = () => stamps;
/** How many waits lasted at least so many minutes. */
export const reached = (/** @type {number} */ minutes) => sorted.length - first(sorted, (wait) => wait >= minutes * 60);

/** How long the wait lasts that one walks in on, at any moment: the long ones are met more often. */
export function met() {
  let squares = 0, all = 0;
  for (const wait of sorted) { all += wait; squares += wait * wait; }
  return squares / all / 60;
}
