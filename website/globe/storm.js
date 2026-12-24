// @ts-check
// Two winter storms, seen from America's largest pool: a stem for each day, in a row on the horizon over the United States,
// with a bead for each block it found that day. The day of the storm is the gap in the middle, and its number stands in it.
// (Rooted in the country itself, the days were read as places by three readers of three, 12-24.)
import { monthDay, dated } from "/modules/bitview-charts/dates.js";
import { lacquerOf } from "./colours.js";
import { series } from "./data.js";
import { AXIS, bearing, unit } from "./earth.js";
import { inks } from "./inks.js";
import { drawBead } from "./light.js";
import { drawGlobe, picture, word } from "./near.js";
import { chosen, slider } from "./slide.js";
import { COUNTRIES } from "/assets/pools/places.js";

const DAY = 86_400_000, DAYS = 13, MIDDLE = 6;
/** The first of each storm's thirteen days: the seventh is the one with the fewest blocks. */
const FROM = [Date.UTC(2022, 11, 18), Date.UTC(2026, 0, 19)];
/** The middle of the country, and how far to each side of it the stems stand, in radii of the globe. */
const HEART = unit(-98, 39.5), WIDE = 0.5;
/** How far the outermost stems lean out (radians), and the bare stem under the first bead, in beads. */
const LEAN = 0.1, BARE = 1.6;

/** The pool's blocks on each day of both storms. @returns {Promise<number[][]>} */
export const readStorms = () => Promise.all(FROM.map(async (from) => {
  const day = (/** @type {number} */ k) => new Date(from + k * DAY).toISOString().slice(0, 10);
  return (await series(["pool_foundryusa_block_count"], `index=day1&start=${day(0)}&end=${day(DAYS)}`))[0].data;
}));

/** @param {HTMLElement} box @param {HTMLElement} choice @param {number[][]} storms @param {import("./light.js").Surface} earth */
export function drawStorm(box, choice, storms, earth) {
  const slide = slider(), most = Math.max(...storms.flat()), lacquer = lacquerOf(COUNTRIES.US);
  /** Which storm, how far from the first to the second, and the day being read. */
  let storm = 0, k = 0, read = MIDDLE, feet = /** @type {number[]} */ ([]);
  const draw = picture(box, (pen, width, height) => {
    // (The globe shows down to the country's southern coast, and the highest stem has all the sky.)
    const R = Math.min(width * 0.75, height * 0.56), gap = (4 * WIDE * R) / (DAYS - 1), figure = Math.min(46, gap * 0.72), top = height - R * 0.78, step = (top - 14) / (most + BARE), r = Math.min(step * 0.54, 6);
    // (The number has the room its two neighbours leave, however large the letters are.)
    box.style.setProperty("--figure", figure + "px");
    const at = drawGlobe(pen, earth, bearing(AXIS, HEART), [width / 2, top + R, R], height, [COUNTRIES.US]), [cx, cy] = at(HEART);
    const days = storms[0].map((before, i) => {
      const n = before * (1 - k) + storms[1][i] * k, side = (2 * i) / (DAYS - 1) - 1, a = LEAN * side, x = width / 2 + side * WIDE * R, y = top + R - Math.sqrt(1 - (side * WIDE) ** 2) * R + 2;
      return { n, x, y, up: (/** @type {number} */ beads) => /** @type {[number, number]} */ ([x + Math.sin(a) * step * beads, y - Math.cos(a) * step * beads]) };
    });
    feet = days.map(({ x }) => x);
    for (const { n, x, y, up } of days) {
      Object.assign(pen, { lineWidth: Math.max(1.4, r * 0.7), lineCap: "round", strokeStyle: inks.post });
      pen.beginPath();
      pen.moveTo(x, y);
      pen.lineTo(...up(BARE + n - 0.5));
      pen.stroke();
      for (let bead = 0; bead < n; bead++) drawBead(pen, ...up(BARE + bead), r * Math.min(1, n - bead), lacquer);
    }
    const { n, x, y, up } = days[read], [tx, ty] = up(BARE + n), on = (/** @type {number} */ i) => monthDay(FROM[storm] + i * DAY);
    return word(tx, ty - figure * 0.55, `<b>${Math.round(n)}</b>`, "count") + word(x, y + 20, `<b>${on(read)}</b>`, "on") + [0, DAYS - 1].filter((i) => Math.abs(i - read) > 2).map((i) => word(days[i].x, days[i].y + 20, on(i), "on")).join("") + word(cx, cy, COUNTRIES.US, "on");
  });
  const say = () => Object.assign(box, { ariaValueNow: String(read), ariaValueText: `${dated(FROM[storm] + read * DAY, true)}: ${storms[storm][read]} blocks` });
  const to = (/** @type {number} */ day) => {
    const now = Math.min(DAYS - 1, Math.max(0, day));
    if (now === read) return;
    read = now;
    say();
    draw();
  };
  const nearest = (/** @type {number} */ clientX) => {
    const x = clientX - box.getBoundingClientRect().left;
    return feet.reduce((best, foot, i) => (Math.abs(foot - x) < Math.abs(feet[best] - x) ? i : best), 0);
  };
  Object.assign(box, { ariaValueMin: "0", ariaValueMax: String(DAYS - 1) });
  box.addEventListener("pointerdown", (event) => event.isPrimary && box.setPointerCapture(event.pointerId));
  box.addEventListener("pointermove", (event) => event.isPrimary && box.hasPointerCapture(event.pointerId) && to(nearest(event.clientX)));
  box.addEventListener("click", ({ clientX }) => to(nearest(clientX)));
  box.addEventListener("keydown", (event) => {
    const next = { ArrowLeft: read - 1, ArrowDown: read - 1, ArrowRight: read + 1, ArrowUp: read + 1, Home: 0, End: DAYS - 1 }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    to(next);
  });
  chosen(choice, (value) => {
    [storm, read] = [value, MIDDLE];
    say();
    slide({ from: k, to: storm }, (now) => ((k = Math.min(1, Math.max(0, now))), draw()));
  });
  say();
  return draw;
}
