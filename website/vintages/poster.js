// @ts-check
// The picture: all bitcoin is one sheet, and each year's name takes as much of it as the bitcoin that last moved in that year. It reads like lines of text, 2009 first.

/** @typedef {{ x: number, y: number, w: number, h: number }} Box */

/** Colour says how a year is doing: today's price against its cost, in powers of ten. Blue under it, warm over it. @type {[number, number[]][]} */
const DOING = [[-2.1, [40, 196, 240]], [-1.7, [0, 160, 236]], [-1.3, [0, 128, 226]], [-0.9, [0, 84, 214]], [-0.5, [16, 38, 190]], [-0.32, [24, 66, 240]], [-0.18, [52, 122, 255]], [-0.1, [112, 184, 255]], [-0.001, [128, 196, 255]], [0, [255, 208, 96]], [0.2, [255, 200, 74]], [0.27, [255, 176, 46]],
  [0.58, [255, 132, 26]], [0.8, [255, 92, 28]], [0.95, [246, 54, 36]], [1.9, [246, 44, 62]], [2.3, [208, 18, 92]], [3.8, [178, 24, 122]], [6, [140, 34, 140]]];
/** @param {number | null} change */
export function colour(change) {
  if (change === null) return [128, 128, 128];
  const v = Math.min(6, Math.max(-2.1, Math.log10(1 + change))), i = Math.max(1, DOING.findIndex(([at]) => at >= v)), [a, from] = DOING[i - 1], [b, to] = DOING[i], t = (v - a) / (b - a);
  return from.map((f, k) => Math.round(f + (to[k] - f) * t));
}
/** The plain name of a year's colour. @param {number} change */
export const hue = (change) => { const v = Math.log10(1 + change); return change < 0 ? "blue" : v < 0.42 ? "gold" : v < 0.88 ? "orange" : v < 3 ? "red" : "purple"; };
const SHAPE = 2.7; // how wide a year's name is for its height, at its best
export const LEAST = 0.006; const NARROW = 0.04; // a name is never drawn at less than this share of the sheet, nor this share of its line: under it, it can't be read or tapped
/** A name in a box this narrow stands on its side: a new year in January, beside the whole year before it. @param {number} w @param {number} h */
export const turned = (w, h) => h > 4 * w;

/** Where each year stands on a sheet W by H, given its bitcoin. Breaks the years into lines so that the names keep their shape as well as they can; a line is as tall as its years are big.
 * `broken` is where the lines start. @param {number[]} amounts @param {number} w @param {number} h @returns {{ boxes: Box[], broken: string }} */
export function lines(amounts, w, h) {
  if (amounts.includes(0)) { // a year with nothing left takes no room: it waits where the next one begins
    const some = amounts.filter(Boolean), { boxes, broken } = lines(some, w, h); let k = 0;
    return { boxes: amounts.map((v) => (v ? boxes[k++] : { x: boxes[k]?.x ?? w, y: boxes[k]?.y ?? h, w: 0, h: 0 })), broken };
  }
  const real = amounts.reduce((s, v) => s + v, 0), sizes = amounts.map((v) => Math.max(LEAST * real, v)), all = sizes.reduce((s, v) => s + v, 0), upTo = [0];
  for (const v of sizes) upTo.push(upTo[upTo.length - 1] + v);
  const tall = (/** @type {number} */ a, /** @type {number} */ b) => ((upTo[b] - upTo[a]) / all) * h, wide = (/** @type {number} */ i, /** @type {number} */ a, /** @type {number} */ b) => Math.max(NARROW, sizes[i] / (upTo[b] - upTo[a])) * w;
  const shape = (/** @type {number} */ w, /** @type {number} */ h) => (turned(w, h) ? h / w : w / h);
  /** best[b]: the least bent way to set the first b years, and where its last line starts @type {[number, number][]} */
  const best = [[0, 0]];
  for (let b = 1; b <= sizes.length; b++) {
    best.push([Infinity, 0]);
    for (let a = 0; a < b; a++) { let bent = best[a][0]; for (let i = a; i < b; i++) bent += Math.log(shape(wide(i, a, b), tall(a, b)) / SHAPE) ** 2; if (bent < best[b][0]) best[b] = [bent, a]; }
  }
  /** @type {Box[]} */ const boxes = []; let broken = "";
  for (let b = sizes.length; b > 0; b = best[b][1]) {
    const a = best[b][1], line = [], high = tall(a, b); let full = 0, x = 0;
    for (let i = a; i < b; i++) full += wide(i, a, b);
    for (let i = a; i < b; i++) { const long = (wide(i, a, b) / full) * w; line.push({ x, y: (upTo[a] / all) * h, w: long, h: high }); x += long; }
    boxes.unshift(...line); broken += `${a} `;
  }
  return { boxes, broken };
}
