// @ts-check
// How the page says a date, an amount and a percent.
import { dated, monthDay } from "/modules/bitview-charts/dates.js";
/** @typedef {import("/gain-loss/data.js").Day} Day */

export const SIDES = /** @type {const} */ (["gain", "loss"]), PAST = { gain: "gained", loss: "lost" };

/** A date, never on two lines. */ const oneLine = (/** @type {string} */ said) => said.replaceAll(" ", "\u00a0");
/** The newest block is no older than any wait between two blocks: what stands there is of now. @param {Day} day */
export const fresh = (day) => Date.now() - (day.until ?? 0) < 3 * 36e5;
/** The running day in words, after "the": once no new block came for hours, by the day it reaches to. @param {Day} day */
export const span = (day) => (fresh(day) ? "last 24 hours" : `24 hours to ${near(day.until ?? 0)}`);
/** The same standing alone: "Last 24 hours". @param {Day} day */
export const title = (day) => { const said = span(day); return said[0].toUpperCase() + said.slice(1); };
export const date = (/** @type {number} */ t) => oneLine(dated(t)), near = (/** @type {number} */ t) => oneLine(monthDay(t));

/** Three figures. */ const three = (/** @type {number} */ v) => v >= 99.95 ? v.toFixed(0) : v >= 9.995 ? v.toFixed(1) : v.toFixed(2);
/** One way for the whole page, the unit a full word. @param {number} v */
export function dollars(v) {
  for (const [size, word] of /** @type {const} */ ([[1e12, "trillion"], [1e9, "billion"], [1e6, "million"]])) if (v >= size * 0.9995) return `$${three(v / size)}\u00a0${word}`;
  return `$${Math.round(v).toLocaleString("en-US")}`;
}
/** The same where a heading says "in billions" once for all beside each other. */ export const billions = (/** @type {number} */ v) => `$${three(v / 1e9)}`;
/** What one bitcoin is worth, or gained: in cents where they count. */ export const each = (/** @type {number} */ v) => (v >= 100 ? dollars(v) : v >= 0.005 ? `$${v.toFixed(2)}` : "less than a cent");
/** Two figures of a percent. */
export const percent = (/** @type {number} */ v) => `${v < 0.001 ? "under 0.001" : v.toPrecision(2)}%`;
export const list = (/** @type {string[]} */ v) => new Intl.ListFormat("en-US").format(v);
