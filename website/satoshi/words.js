// @ts-check
// How numbers, days and waits are said. Days are UTC, as the blocks carry them, and written as on every page.
import { dated } from "/modules/bitview-charts/dates.js";
const whole = new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 });
export const count = (/** @type {number} */ n) => whole.format(n);
/** Bitcoin: whole where it's whole. */
export const bitcoin = (/** @type {number} */ n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });
/** A large number in words: "51.4 billion", "134 trillion". */
export function large(/** @type {number} */ n) {
  const [unit, name] = n >= 1e12 ? [1e12, "trillion"] : n >= 1e9 ? [1e9, "billion"] : [1e6, "million"], much = n / unit;
  return `${much.toLocaleString("en-US", { maximumFractionDigits: much < 100 ? 1 : 0 })}\u00a0${name}`;
}
/** A day, its number never apart from its month. */
export const day = (/** @type {number} */ t) => dated(t * 1000, true).replace(" ", "\u00a0");
/** A text whose lines never break between a number and the word it counts. */
export const held = (/** @type {string} */ text) => text.replace(/(\d) (?=[a-z])/g, "$1\u00a0");
const some = (/** @type {number} */ n, /** @type {string} */ what) => `${count(n)} ${what}${n === 1 ? "" : "s"}`;
/** How long between two times: "17 years and 11 months", "12 minutes". */
export function wait(/** @type {number} */ from, /** @type {number} */ to) {
  const minutes = Math.max(0, Math.round((to - from) / 60));
  if (minutes < 90) return some(minutes, "minute");
  if (minutes < 48 * 60) return some(Math.round(minutes / 60), "hour");
  const a = new Date(from * 1000), b = new Date(to * 1000);
  const months = (b.getUTCFullYear() - a.getUTCFullYear()) * 12 + b.getUTCMonth() - a.getUTCMonth() - (b.getUTCDate() < a.getUTCDate() ? 1 : 0);
  if (months < 1) return some(Math.round(minutes / 1440), "day");
  const years = Math.floor(months / 12), rest = months % 12;
  return [years && some(years, "year"), rest && some(rest, "month")].filter(Boolean).join(" and ");
}
