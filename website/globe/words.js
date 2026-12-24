// @ts-check
// How the page writes its figures.
import { COUNTRIES } from "/assets/pools/places.js";

const grouped = new Intl.NumberFormat("en-US");
export const count = (/** @type {number} */ n) => grouped.format(n);
/** A share, whole; under `fine`, with one decimal. */
export const percent = (/** @type {number} */ share, fine = 0) => (share > 0 && share < 0.0005 && fine ? "under 0.1%" : `${(share * 100).toFixed(share > 0 && share < fine ? 1 : 0)}%`);
export const escaped = (/** @type {string} */ text) => text.replace(/[&<>"]/g, (character) => `&#${character.charCodeAt(0)};`);
/** What the countries with a name don’t hold: one label, on the globe, its card and the two shores. */
export const OTHERS = "Others or not known";
/** The same, short, beside a figure in a picture. */
export const REST = "All others";
/** A country's name where there's little room. */
export const brief = (/** @type {string} */ country) => (country === COUNTRIES.US ? "America" : country);
/** A sentence that never breaks inside a date or between a number and its word, nor ends on a line of one or two words. */
const MONTHS = "January|February|March|April|May|June|July|August|September|October|November|December";
export const settled = (/** @type {string} */ text) => text.replace(new RegExp(`(?<=\\d%?|block|\\b(?:${MONTHS})) (?=\\d|\\b(?:${MONTHS})\\b)|(?<=\\d) (?=bitcoin|billion|hours|pools|blocks)`, "g"), "\u00a0").replace(/ (\S+) (\S+)$/, "\u00a0$1\u00a0$2");
const SMALL = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
/** A small number in letters. */
export const spelled = (/** @type {number} */ n) => SMALL[n] ?? count(n);
