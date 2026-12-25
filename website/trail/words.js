// @ts-check
// How the page counts days, and writes days, amounts and prices.
import * as dates from "/modules/bitview-charts/dates.js";

const DAY = 864e5, ZERO = Date.UTC(2009, 0, 1);
/** A day as its number since 1 January 2009, as the server's daily series count them. */
export const dayOf = (/** @type {string} */ iso) => Math.round((Date.parse(iso) - ZERO) / DAY);
const dateOf = (/** @type {number} */ day) => new Date(ZERO + day * DAY);
export const isoOf = (/** @type {number} */ day) => dateOf(day).toISOString().slice(0, 10);
export const yearOf = (/** @type {number} */ day) => dateOf(day).getUTCFullYear();
export const monthOf = (/** @type {number} */ day) => dateOf(day).getUTCMonth();

/** "Dec 24, 2026" */
export const longDate = (/** @type {number} */ day) => dates.dated(dateOf(day));
export const monthYear = (/** @type {number} */ day) => dates.monthYear(dateOf(day));
export const month = (/** @type {number} */ day) => dates.monthName(dateOf(day));

/** The land's step along the prices, in dollars: the server's own (`agg=lin1000`). */
export const STEP = 1000;

const numbers = new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 });
export const whole = (/** @type {number} */ n) => numbers.format(n);
/** 8.49M, 312K, 940. */
export const short = (/** @type {number} */ n) => (n >= 999_500 ? `${(n / 1e6).toFixed(n >= 9.995e6 ? 1 : 2)}M` : n >= 1000 ? `${Math.round(n / 1000)}K` : whole(n));
/** An amount of dollars, its sign left out: $1.23T, $356.7B, $12M. */
export function shortDollars(/** @type {number} */ n) {
  const size = Math.abs(n);
  return size >= 1e12 ? `$${(size / 1e12).toFixed(2)}T` : size >= 1e9 ? `$${(size / 1e9).toFixed(1)}B` : size >= 1e6 ? `$${(size / 1e6).toFixed(0)}M` : `$${whole(size)}`;
}
export const percent = (/** @type {number} */ share) => `${(share * 100).toFixed(1)}%`;
export const kilo = (/** @type {number} */ steps) => (steps ? `$${steps}K` : "$0");

/** The prices from step `lo` up to `hi`: "$84–86K". */
export const range = (/** @type {number} */ lo, /** @type {number} */ hi) => (hi === 1 ? "under $1K" : hi - lo === 1 ? kilo(lo) : `$${lo}–${hi}K`);
/** The same in full: "$84,000 to $86,000". */
export const rangeInFull = (/** @type {number} */ lo, /** @type {number} */ hi) => (hi === 1 ? "under $1,000" : `$${whole(lo * STEP)} to $${whole(hi * STEP)}`);
/** How far the middle of a range stands from the price. */
export function fromPrice(/** @type {number} */ lo, /** @type {number} */ hi, /** @type {number} */ price) {
  if (lo * STEP <= price && hi * STEP > price) return "at the price";
  const far = Math.round(((((lo + hi) / 2) * STEP) / price - 1) * 100);
  return far ? `${Math.abs(far)}% ${far > 0 ? "above" : "below"} the price` : "next to the price";
}
export const capital = (/** @type {string} */ text) => text.charAt(0).toUpperCase() + text.slice(1);

export const clamp = (/** @type {number} */ value, /** @type {number} */ low, /** @type {number} */ high) => Math.min(high, Math.max(low, value));
/** What stands from `lo` up to `hi`. @param {ArrayLike<number>} values */
export function sum(values, lo = 0, hi = values.length) {
  let total = 0;
  for (let k = lo; k < hi; k++) total += values[k] ?? 0;
  return total;
}
