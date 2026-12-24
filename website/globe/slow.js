// @ts-check
// A usual day and the slowest since 2009, four weeks apart: the same Earth twice, with a pin round its rim for each block, at the hour it was found.
import { dated } from "/modules/bitview-charts/dates.js";
import { series } from "./data.js";
import { inks } from "./inks.js";
import { LACQUER, drawPins } from "./light.js";
import { drawGlobe, picture, turnTo, word } from "./near.js";
import { COUNTRIES } from "/assets/pools/places.js";

const DAY = 86_400, TAU = 2 * Math.PI;
/** The two days (UTC, seconds), and the blocks among which theirs are. */
const DAYS = [{ at: Date.UTC(2021, 4, 30) / 1000, from: 685425, to: 685590 }, { at: Date.UTC(2021, 5, 27) / 1000, from: 688925, to: 689000 }];
/** @typedef {{ at: number, times: number[] }} Day */
/** @returns {Promise<Day[]>} */
export const readSlow = () => Promise.all(DAYS.map(async ({ at, from, to }) => {
  const [{ data }] = await series(["timestamp_monotonic"], `index=height&start=${from}&end=${to}`);
  return { at, times: data.filter((/** @type {number} */ time) => time >= at && time < at + DAY) };
}));

/** @param {HTMLElement} box @param {Day[]} days @param {import("./light.js").Surface} earth */
export const drawSlow = (box, days, earth) => picture(box, (pen, width, height) => {
  const turn = turnTo(COUNTRIES.CN), beside = width > height, [wide, high] = beside ? [width / 2, height] : [width, height / 2], room = Math.min(wide / 2 - 8, high / 2 - 8), long = room * 0.27, R = room - long - 4, r = Math.max(2.6, room * 0.021);
  return days.map(({ at, times }, i) => {
    const [x, y] = beside ? [wide * (i + 0.5), high / 2] : [width / 2, high * (i + 0.5)], spot = (/** @type {number} */ a, /** @type {number} */ far) => /** @type {[number, number]} */ ([x + Math.cos(a) * far, y + Math.sin(a) * far]);
    drawGlobe(pen, earth, turn, [x, y, R], height, [COUNTRIES.CN]);
    // (All in one colour: by country, five of six readers asked what the colours were, and here it doesn’t matter.)
    drawPins(pen, times.map((time) => {
      const a = ((time - at) / DAY) * TAU - TAU / 4;
      return { up: 1, stands: 1, z: 1, foot: spot(a, R), head: spot(a, R + long) };
    }), r, inks.post, LACQUER.gold);
    return word(x, y + R * 0.3, `<b>${times.length}</b>blocks<br>${dated(at * 1000)}`, "on found");
  }).join("");
});
