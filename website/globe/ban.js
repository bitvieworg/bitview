// @ts-check
// China close up, before its government drove the mining machines out and a year later: a pin for each hundredth of the
// blocks its pools found, and an empty ring for each that was gone.
import { AXIS, bearing, normal, sum } from "./earth.js";
import { FIRST } from "./data.js";
import { inks } from "./inks.js";
import { LACQUER, drawPins } from "./light.js";
import { drawGlobe, picture, word } from "./near.js";
import { outlineOf } from "./pins.js";
import { COUNTRIES } from "/assets/pools/places.js";

/** A pin's head, in radii of the globe. */
const HEAD = 0.0118;
const monthOf = (/** @type {number} */ year, /** @type {number} */ month) => (year - FIRST) * 12 + month - 1;
const [BEFORE, AFTER] = [monthOf(2021, 5), monthOf(2022, 5)];
const hundredths = (/** @type {import("./data.js").Years} */ { countries }, /** @type {number} */ month) => Math.round(countries[COUNTRIES.CN][month] * 100);
export const banLine = (/** @type {import("./data.js").Years} */ years) => `In May 2021, as the ban began, China’s pools found ${hundredths(years, BEFORE)}% of all blocks. That July, Cambridge University counted no mining machines there, though it thinks some ran on unseen. In May 2022, China’s pools still found ${hundredths(years, AFTER)}%. Each pin is 1% of a month’s blocks, and the ${hundredths(years, BEFORE) - hundredths(years, AFTER)} empty rings are what was gone a year later.`;

/** @param {HTMLElement} box @param {import("./data.js").Years} years @param {Record<string, import("./earth.js").Vector[]>} stands @param {import("./light.js").Surface} earth */
export const drawBan = (box, years, stands, earth) => picture(box, (pen, width, height) => {
  const [before, after] = [hundredths(years, BEFORE), hundredths(years, AFTER)], places = stands[COUNTRIES.CN], R = Math.min(width * 1.2, height * 1.2), long = 0.016;
  // (China's middle in the middle of the picture, a little low: its pins lean up from it.)
  const turn = bearing(AXIS, normal(sum(outlineOf(COUNTRIES.CN)))), up = normal(sum(places)), low = up[0] * AXIS.up[0] + up[1] * AXIS.up[1] + up[2] * AXIS.up[2], y = height * 0.46 + low * R;
  const at = drawGlobe(pen, earth, turn, [width / 2, y, R], height, [COUNTRIES.CN]), r = Math.max(3.4, HEAD * R);
  // (A ring as large as a pin's head, where the head was, the ground seen through it: filled dark, it was read as a second kind of pin, 12-24. The pins are short here, so that none covers one.)
  for (const v of places.slice(after, before)) {
    const [x, y] = at(v, 1 + long);
    pen.beginPath();
    pen.arc(x, y, r * 0.86, 0, 7);
    for (const [wide, colour] of /** @type {const} */ ([[0.75, "#3a1503"], [0.4, LACQUER.orange[1]]])) {
      Object.assign(pen, { lineWidth: r * wide, strokeStyle: colour });
      pen.stroke();
    }
  }
  const pins = places.slice(0, after).map((v) => {
    const [x, y, z] = at(v), [hx, hy] = at(v, 1 + long);
    return { up: 1, stands: 1, z, foot: /** @type {[number, number]} */ ([x, y]), head: /** @type {[number, number]} */ ([hx, hy]) };
  }).sort((a, b) => a.foot[1] - b.foot[1]);
  drawPins(pen, pins, r, inks.stem);
  return word(0, height - 50, `<b>${before}%</b>of blocks, May 2021`, "sum from") + word(width, height - 50, `<b>${after}%</b>of blocks, May 2022`, "sum to");
});
