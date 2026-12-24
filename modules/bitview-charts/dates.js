// @ts-check
// How a date is written, the one way on every page and chart: US English, in UTC, a clock's hours to 24. `when` is a Date,
// milliseconds or an ISO day; `long` spells the month out, for a sentence.

/** @typedef {Date | number | string} When */

const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const WEEKDAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const two = (/** @type {number} */ n) => String(n).padStart(2, "0");

/** "Thu" */
export const weekday = (/** @type {When} */ when, long = false) => WEEKDAYS[new Date(when).getUTCDay()].slice(0, long ? undefined : 3);
/** "Nov" */
export const monthName = (/** @type {When} */ when, long = false) => MONTHS[new Date(when).getUTCMonth()].slice(0, long ? undefined : 3);
/** "Nov 2026" */
export const monthYear = (/** @type {When} */ when, long = false) => `${monthName(when, long)} ${new Date(when).getUTCFullYear()}`;
/** "Nov 19" */
export const monthDay = (/** @type {When} */ when, long = false) => `${monthName(when, long)} ${new Date(when).getUTCDate()}`;
/** "Nov 19, 2026" */
export const dated = (/** @type {When} */ when, long = false) => `${monthDay(when, long)}, ${new Date(when).getUTCFullYear()}`;
/** "14:43" */
export const clock = (/** @type {When} */ when) => ((at) => `${two(at.getUTCHours())}:${two(at.getUTCMinutes())}`)(new Date(when));
/** "Nov 19, 2026, 14:43" */
export const timed = (/** @type {When} */ when) => `${dated(when)}, ${clock(when)}`;
/** A moment moved so that the functions above write it as the visitor's own clock has it. */
export const local = (/** @type {When} */ when) => ((at) => at.getTime() - at.getTimezoneOffset() * 60000)(new Date(when));
