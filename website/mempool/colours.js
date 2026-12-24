// @ts-check
// The page's colours. Each group has one by its turn, the next to go first; below the first screen it also has five tones, one for each step of an amount. Orange is yours alone.

/** @typedef {[number, number, number]} RGB */

/** From here on a payment has the next tone, in dollars: five tones, each of them there in the live queue (measured 23 December 2026). */
const STEPS = [10, 100, 1e4, 1e6];
/** @param {number} usd */
export const toneOf = (usd) => STEPS.filter((from) => usd >= from).length;

/** @param {string} hex @returns {RGB} */
const rgb = (hex) => /** @type {RGB} */ ([1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)));
export const INK = "#0b0d1c";
/** What can be read on a colour. @param {RGB} colour */
export const inkOn = ([r, g, b]) => (r * 0.299 + g * 0.587 + b * 0.114 > 105 ? INK : "#ffffff");

// The line on the first screen. Its strongest end is its front: cream at night, ink by day.
export const NIGHT = {
  track: "#1b1d26",
  you: "#ff6b14",
  groups: ["#fff0d9", "#5fdcb4", "#3aaef0", "#958fff", "#d79bff", "#8fd6e8", "#b9c0d6", "#6f7690"].map(rgb),
};
export const DAY = {
  track: "#ebecf2",
  you: "#ff5c00",
  groups: ["#171b45", "#13c295", "#3ba4f5", "#8f8aff", "#cf8cf7", "#6fc7de", "#a3abc6", "#c9cede"].map(rgb),
};
/** The colour of the group `k`: those far back share the last one. @param {typeof DAY} look @param {number} k */
export const groupColour = (look, k) => look.groups[Math.min(k, look.groups.length - 1)];

// One row a group, the smallest amounts first. Even steps of lightness, every one readable (4.5) under ink or white.
/** @param {string[]} rows */
const tones = (rows) => rows.map((row) => row.split(" "));
const NIGHT_TONES = tones([
  "#b59036 #d2ac54 #ecc56e #f1e0bb #fff8e8",
  "#008969 #00af87 #00d6a6 #49f8c6 #dbfff0",
  "#057db4 #0ba0e5 #61c2ff #b0deff #edf7fe",
  "#6c59e3 #8a81fe #aeadfe #d2d3ff #f4f4ff",
  "#974ac4 #ba6de9 #d69aff #e8cafe #f9f2ff",
  "#178297 #44a4ba #6ac7dd #8be8ff #e5f9ff",
  "#6c748d #8c94af #aeb7d2 #ced7f3 #f2f5ff",
]);
const DAY_TONES = tones([
  "#c3cefe #98a6ea #7581c2 #505b99 #282e68",
  "#01f4bc #0fc899 #0a9d78 #057256 #02402f",
  "#abd6fe #55b2fe #078cde #0065a3 #01385d",
  "#caccfe #9f9eff #7a6df8 #5843cb #330292",
  "#e6c0fe #d183ff #ad59db #852db0 #500170",
  "#75e3ff #41bcd9 #0896b1 #006c80 #033c48",
  "#c5d0f3 #a0a9cb #7c85a5 #565f7d #2c344f",
]);
/** A group's tone as the style of an element, by day and by night: `--of` fills it, `--on` is what can be read there. @param {number} k @param {number} tone @param {number} [dayTone] */
export function paint(k, tone, dayTone = tone) {
  const row = Math.min(k, DAY_TONES.length - 1), day = DAY_TONES[row][dayTone], night = NIGHT_TONES[row][tone];
  return `--of:light-dark(${day},${night});--on:light-dark(${inkOn(rgb(day))},${inkOn(rgb(night))})`;
}
