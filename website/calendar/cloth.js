// @ts-check
// Where a day stands: its year, its place in a leap year; and the rows still, on a day's share card.
import { isoOf } from "./days.js";

/** @typedef {import("./colour.js").RGB} RGB */
/** `first` is the year of the top strip (0 is 2009). @typedef {{ x0: number, y0: number, day: number, year: number, gap: number, first: number }} Grid */
/** @typedef {{ width: number, height: number, x0: number, y0: number, first?: number }} Frame */

const LEAP = 366;
export const BORN = 2;
/** Each day's year (0 is 2009) and its place in a leap year, so one line is one date in every year; AT is the way back. */
export const YEAR = /** @type {number[]} */ ([]),
  PLACE = /** @type {number[]} */ ([]),
  AT = /** @type {number[][]} */ ([]);
export const FIRST_OF = Array.from({ length: 12 }, (_, m) => (Date.UTC(2024, m, 1) - Date.UTC(2024, 0, 1)) / 864e5);
export function places(/** @type {number} */ n) {
  for (let i = YEAR.length; i < n; i++) {
    const [y, m, d] = isoOf(i).split("-").map(Number),
      p = FIRST_OF[m - 1] + d - 1;
    YEAR[i] = y - 2009;
    PLACE[i] = p;
    (AT[y - 2009] ??= [])[p] = i;
  }
}
/** The day at a place in a year: the nearest one that exists. */
export function dayAt(/** @type {number} */ year, /** @type {number} */ place) {
  const strip = AT[Math.max(0, Math.min(AT.length - 1, year))];
  let p = Math.max(0, Math.min(LEAP - 1, place));
  while (p > 0 && strip[p] === undefined) p--;
  return Math.max(BORN, strip[p] ?? BORN);
}
// ---- The same, still, on a day's share card (day.js)
/** @param {Frame} f */
export function gridOf({ width, height, x0, y0, first = 0 }) {
  const gap = height - y0 > 500 ? 3 : 2;
  return /** @type {Grid} */ ({ x0, y0, day: (width - x0) / LEAP, year: (height - y0 + gap) / (AT.length - first), gap, first });
}
/**
 * Paints the threads; a day with nothing to show stays the page's own ground. A day is one pixel of a small picture, which is then stretched, so a cloth costs one pass over the days.
 * @param {CanvasRenderingContext2D} c @param {Grid} g @param {number} n days there are @param {(i: number) => RGB | null} colour
 */
export function weave(c, g, n, colour) {
  const years = AT.length,
    small = document.createElement("canvas");
  small.width = LEAP;
  small.height = years;
  const q = /** @type {CanvasRenderingContext2D} */ (small.getContext("2d")),
    px = q.createImageData(small.width, small.height);
  for (let y = 0; y < years; y++)
    for (let p = 0; p < LEAP; p++) {
      const i = AT[y][p] ?? (p === 59 ? AT[y][58] : undefined),
        v = i === undefined || i < BORN || i >= n ? null : colour(i);
      if (v) px.data.set([...v, 255], 4 * (y * LEAP + p));
    }
  q.putImageData(px, 0, 0);
  c.imageSmoothingEnabled = false;
  const k = c.getTransform().a,
    snap = (/** @type {number} */ v) => Math.round(v * k) / k,
    far = snap(g.x0 + LEAP * g.day);
  for (let y = g.first; y < years; y++) {
    const top = snap(g.y0 + (y - g.first) * g.year);
    c.drawImage(small, 0, y, LEAP, 1, g.x0, top, far - g.x0, snap(g.y0 + (y - g.first + 1) * g.year - g.gap) - top);
  }
}

