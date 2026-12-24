// @ts-check
// What a fee gets one: where it stands in the queue, how long that takes, what to pay. Rates are in sat/vB, places in vB from the front.
import { heard } from "./server.js";

const HOUR = 3600;
/** From here on no hour is given, in seconds. */
export const LONG = 20 * HOUR;
/** The lowest rate anybody pays. */
export const LEAST = 0.1;
/** A block takes so much, in vB. */
export const BLOCK = 1e6;

/** An ordinary payment, in vB. */
export const ordinary = () => heard.size.value;
/** The seconds between two blocks, as of late. */
const pace = () => (heard.pace?.timeAvg ?? 600_000) / 1000;
/** Everything waiting fits in the next block. */
export const hasRoom = () => heard.queue.vsize < BLOCK;

/** @param {number[]} values @param {number} part */
function quantile(values, part) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.floor(part * sorted.length))];
}

/** Where those stand who pay about this rate: the first of them and the last. @param {number} rate @returns {[number, number]} */
export function among(rate) {
  let sum = 0;
  for (const [least, size] of heard.queue.feeHistogram) {
    if (least <= rate) return [sum, sum + size];
    sum += size;
  }
  return [sum, sum];
}
/** The place of a rate: in the middle of those that pay about the same. @param {number} rate */
export const placeOf = (rate) => { const [from, to] = among(rate); return (from + to) / 2; };
/** The rate paid at a place. @param {number} place */
export function rateAt(place) {
  let sum = 0;
  for (const [rate, size] of heard.queue.feeHistogram) if ((sum += size) >= place) return rate;
  return heard.queue.feeHistogram.at(-1)?.[0] ?? LEAST;
}
/** The lowest rate anybody waiting pays. */
export const lowest = () => Math.max(LEAST, rateAt(Infinity));

/** How long the nth block from now takes in a given part of cases, in average gaps: blocks come at random. @param {number} part @param {number} n */
function blocksIn(part, n) {
  let low = 0, high = n + 10 * Math.sqrt(n) + 10;
  for (let turn = 0; turn < 40; turn++) {
    const middle = (low + high) / 2;
    let term = Math.exp(-middle), fewer = term;
    for (let i = 1; i < n; i++) fewer += term *= middle / i;
    if (1 - fewer < part) low = middle;
    else high = middle;
  }
  return low;
}

/**
 * How long a rate takes to land, in seconds, as the slower of two readings: the queue as it stands (`blocks`: which one from now it stands in, at the present pace), and the last day
 * played back: sent at any moment of it, how long until a block took that rate? The second counts those who arrive later and pay more, which the queue can't show.
 * A block "took" a rate that is above its lowest tenth: the very lowest got in by other means.
 * `within` is for that part of payments like it.
 * @param {number} rate @param {number} [blocks] @returns {{ usually: number, within: (part: number) => number }}
 */
export function wait(rate, blocks = Math.floor(placeOf(rate) / BLOCK) + 1) {
  const day = heard.day ?? [], waits = /** @type {number[]} */ ([]);
  // With room for everybody in the next block, what others paid yesterday says nothing.
  if (day.length >= 20 && !hasRoom()) {
    let landed = Infinity;
    for (let i = day.length - 1; i > 0; i--) {
      if (day[i].avgFee_10 <= rate) landed = day[i].timestamp;
      for (let t = day[i].timestamp - 60; t >= day[i - 1].timestamp; t -= 120) waits.push(landed - t);
    }
  }
  const past = (/** @type {number} */ part) => (waits.length ? quantile(waits, part) : 0);
  return {
    usually: Math.max(blocks * pace(), past(0.5)),
    within: (part) => Math.max(blocksIn(part, Math.min(blocks, 200)) * pace(), past(part)),
  };
}

/** A rate short enough to type: two figures, rounded up so it never lands later. @param {number} rate */
export function typed(rate) {
  const step = 10 ** (Math.floor(Math.log10(rate)) - 1);
  return Number((Math.ceil(rate / step - 1e-6) * step).toPrecision(2));
}

/**
 * What to pay now, and what to pay if one can wait (null when that saves little). Both by `wait`, like every other wait here.
 * Now: what three of four of the last day's blocks took, and enough to stand well inside the next one as the queue is.
 * Waiting: the cheapest that is usually in within the hour, rounded up, because thousands stand at exactly one rate.
 * Checked on 30 days: in by the time given in 78 and 70 of 100 cases.
 * @returns {{ now: number, later: number | null }}
 */
export function offers() {
  if (hasRoom()) return { now: typed(Math.max(LEAST, heard.fees?.minimumFee ?? LEAST)), later: null };
  const day = (heard.day ?? []).map((block) => Math.max(LEAST, block.avgFee_10));
  const now = typed(Math.max(rateAt(0.8 * BLOCK), day.length ? quantile(day, 0.75) * 1.0001 : 0));
  const tried = new Set([...day, rateAt(0.95 * BLOCK), rateAt(2.5 * BLOCK)].map((rate) => typed(rate * 1.0001)));
  const later = [...tried].sort((a, b) => a - b).find((rate) => wait(rate).usually <= HOUR);
  return { now, later: later && later <= now / 1.5 ? later : null };
}
