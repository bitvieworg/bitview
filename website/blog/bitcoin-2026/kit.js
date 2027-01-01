// @ts-check
// What the film and the pictures of this post draw with: letters of any width, easing, fields of words. Canvas 2D alone.
import faces from "./glyphs.js";

/** @typedef {CanvasRenderingContext2D} C */
/** Rows of words: each its text, its part of the height, its own colour if it has one. @typedef {[string, number, string?][]} Rows */
/** @typedef {"black" | "bold"} Face */
/** @typedef {{ o: string, p: number[][], a: number[] }} Glyph */

export const W = 1080, TAU = Math.PI * 2;
export const INK = "#0a0a0a", WHITE = "#ffffff", DARK = "#12103a", ORANGE = "#ff5b00", LIME = "#b8f04a", SKY = "#8be0ff", GREEN = "#0a7a4e", LEAF = "#0fa468", PINK = "#ff7ab8", YELLOW = "#ffd400", RED = "#ff3b2f", LILAC = "#c4b0ff", VIOLET = "#7a2cff";
/** A colour a month. */
export const MONTHS = [PINK, YELLOW, GREEN, LILAC, RED, SKY, "#1c2bd9", "#ffb08a", INK, LIME, VIOLET, ORANGE];

export const clamp = (/** @type {number} */ v, a = 0, b = 1) => Math.min(b, Math.max(a, v)), mix = (/** @type {number} */ a, /** @type {number} */ b, /** @type {number} */ p) => a + (b - a) * p;
export const part = (/** @type {number} */ t, /** @type {number} */ a, /** @type {number} */ b) => clamp((t - a) / (b - a)), smooth = (/** @type {number} */ p) => p * p * p * (p * (6 * p - 15) + 10), out = (/** @type {number} */ p) => 1 - (1 - p) ** 4;
/** From 0 to 1, past it and back, as something let go: t seconds since. */
export const spring = (/** @type {number} */ t, f = 2.2, z = 5) => (t <= 0 ? 0 : 1 - Math.exp(-z * t) * Math.cos(TAU * f * t));
/** A number from 0 to 1 that is always the same for the same n. */
export const chance = (/** @type {number} */ n) => { const s = Math.sin(n * 127.1 + 311.7) * 43758.5453; return s - Math.floor(s); };

/** The two widths a width lies between, of the three drawn, and how far it is from one to the other. @param {any[]} three @param {number} width @returns {[any, any, number]} */
const between = (three, width) => (width <= 100 ? [three[0], three[1], (width - 62) / 38] : [three[1], three[2], (width - 100) / 25]);
/** A narrow $ closes up into a blob: it never goes under the middle width. @param {string} letter @param {number} width */
const open = (letter, width) => (letter === "$" ? Math.max(100, width) : width);
/** A pair is pulled together less where its letters are narrow, as the pairs are those of the middle width; what pushes it apart stays. @param {number} kern @param {number} narrow */
const pull = (kern, narrow) => kern * (kern < 0 ? Math.min(1, narrow) ** 2 : 1);
/** Where each letter of a text begins, and where it ends, at 1000 units to the em. @param {string} text @param {number} width @param {Face} face @param {number} track @param {number} [gap] room added to a space @returns {[number[], number]} */
const run = (text, width, face, track, gap = 0) => {
  const { glyphs, kern } = /** @type {{ glyphs: Record<string, Glyph>, kern: Record<string, number> }} */ (faces[face]), xs = [];
  let x = 0;
  for (let i = 0; i < text.length; i++) {
    xs.push(x);
    if (!glyphs[text[i]]) throw new Error(`glyphs.js has no ${face} "${text[i]}"`);
    const { a } = glyphs[text[i]], [low, high, p] = between(a, open(text[i], width)), own = mix(low, high, p), next = text[i + 1] ?? "";
    // (A full stop or a comma isn't pulled under the letter before it: stretched, they touched.)
    x += own + track + (text[i] === " " ? gap : 0) + (next === "." || next === "," ? 0 : pull(kern[text[i] + next] ?? 0, own / a[1]));
  }
  return [xs, x - track];
};
/** How wide words come out at a size. @param {string} text @param {number} size @param {number} track */
export const wide = (text, size, track) => (run(text, 100, "black", track)[1] * size) / 1000;
/** @param {C} c @param {string} letter @param {number} width @param {Face} face @param {number} x @param {number} y @param {number} sx @param {number} sy */
const trace = (c, letter, width, face, x, y, sx, sy) => {
  const { o, p: three } = /** @type {Record<string, Glyph>} */ (faces[face].glyphs)[letter], [a, b, p] = between(three, open(letter, width));
  let i = 0;
  const point = () => /** @type {[number, number]} */ ([x + mix(a[i], b[i], p) * sx, y - mix(a[++i], b[i++], p) * sy]);
  for (const op of o.split(" "))
    if (op === "m1") c.moveTo(...point());
    else if (op === "l1") c.lineTo(...point());
    else if (op === "q2") c.quadraticCurveTo(...point(), ...point());
    else c.closePath();
};
/** Words on the baseline y, from x on; anchor 1 ends them there. Gives their width. @param {C} c @param {string} text @param {number} x @param {number} y @param {number} size @param {string} color @param {{ face?: Face, track?: number, anchor?: number }} [how] */
export function words(c, text, x, y, size, color, { face = "black", track = face === "bold" ? -8 : -20, anchor = 0 } = {}) {
  const [xs, end] = run(text, 100, face, track), k = size / 1000;
  (c.fillStyle = color), c.beginPath();
  for (let i = 0; i < text.length; i++) if (text[i] !== " ") trace(c, text[i], 100, face, x + (xs[i] - end * anchor) * k, y, k, k);
  c.fill();
  return end * k;
}
/** The height of Archivo's capitals and figures. */
const CAPITALS = 686;
/** How far words reach over the capitals and under the line, in parts of the capitals' height: an O's curve, a Q's tail. @param {string} text */
const reach = (text) => {
  const ys = [...text].flatMap((letter) => /** @type {Record<string, Glyph>} */ (faces.black.glyphs)[letter].p[0].filter((_, i) => i % 2));
  return [Math.max(0, ...ys) / CAPITALS - 1, -Math.min(0, ...ys) / CAPITALS].map((v) => Math.max(0, v));
};
/** Capitals and figures that fill a box exactly, from the first one's left edge to the last one's right: the nearest width the letters have, and pulled for the rest. @param {C} c @param {string} text @param {number} x @param {number} y @param {number} w @param {number} h @param {string} color */
export function fill(c, text, x, y, w, h, color) {
  if (w < 1 || h < 1) return;
  const sy = h / CAPITALS, want = w / sy, [low, middle, high] = [62, 100, 125].map((width) => run(text, width, "black", 14, 84)[1]);
  const width = want <= low ? 62 : want >= high ? 125 : want < middle ? 62 + (38 * (want - low)) / (middle - low) : 100 + (25 * (want - middle)) / (high - middle), [xs] = run(text, width, "black", 14, 84);
  const across = (/** @type {string} */ letter) => { const [a, b, p] = between(/** @type {Record<string, Glyph>} */ (faces.black.glyphs)[letter].p, open(letter, width)); return a.filter((/** @type {number} */ _, /** @type {number} */ i) => i % 2 === 0).map((/** @type {number} */ v, /** @type {number} */ i) => mix(v, b[2 * i], p)); };
  const left = Math.min(...across(text[0])), sx = w / (xs[xs.length - 1] + Math.max(...across(text[text.length - 1])) - left);
  (c.fillStyle = color), c.beginPath();
  for (let i = 0; i < text.length; i++) if (text[i] !== " ") trace(c, text[i], width, "black", x + (xs[i] - left) * sx, y + h, sx, sy);
  c.fill();
}
/**
 * Rows of words that fill a box, each its part of the height; the row being read stands up, one every `beat` seconds from `from` on, t the clock.
 * What reaches out of a row, a Q's tail or an O's curve, stays out of the gap. A row of one space is a wider gap.
 * @param {C} c @param {Rows} rows @param {number} x @param {number} y @param {number} w @param {number} h @param {string} color @param {{ gap?: number, t?: number, from?: number, beat?: number, lift?: number }} [how]
 */
export function sign(c, rows, x, y, w, h, color, { gap = 30, t = 0, from = -99, beat = 0.42, lift = 0.5 } = {}) {
  const parts = rows.map(([, k], i) => k * (1 + lift * Math.exp(-((((t - from) / beat - i - 0.5) / 0.75) ** 2)))), all = parts.reduce((a, b) => a + b), room = h - gap * (rows.length - 1);
  rows.forEach(([text, , own], i) => {
    const tall = (room * parts[i]) / all;
    if (text !== " ") { const [up, down] = reach(text), high = Math.min(tall, (tall + gap / 3) / (1 + up + down)); fill(c, text, x, y + Math.max(0, high * up - gap / 6), w, high, own ?? color); }
    y += tall + gap;
  });
}
export const rect = (/** @type {C} */ c, /** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ w, /** @type {number} */ h, /** @type {string} */ color) => { (c.fillStyle = color), c.fillRect(x, y, w, h); };
export const clipped = (/** @type {C} */ c, /** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ w, /** @type {number} */ h, /** @type {() => void} */ draw) => { c.save(), c.beginPath(), c.rect(x, y, w, h), c.clip(), draw(), c.restore(); };
/** @param {C} c @param {Iterable<number[]>} list where each is, and how big if not r @param {number} r @param {string} color */
export const dots = (c, list, r, color) => {
  (c.fillStyle = color), c.beginPath();
  for (const [x, y, own = r] of list) c.moveTo(x + own, y), c.arc(x, y, own, 0, TAU);
  c.fill();
};
/** n coins lying on a floor, `per` a row, each row in the gaps of the one under it: where, how big, its place in its row, and which row. @param {number} n @param {number} per @param {number} r @param {number} floor */
export const heap = (n, per, r, floor) => {
  /** @type {number[][]} */
  const at = [];
  for (let row = 0; at.length < n; row++) {
    const odd = row % 2, x = W / 2 - (per - 1) * r * 1.02 + odd * r * 1.02;
    for (let i = Math.min(per - odd, n - at.length), k = 0; k < i; k++) at.push([x + k * r * 2.04, floor - r - row * r * 1.77, r, k, row]);
  }
  return at;
};
/** An eye, open from 0 to 1, its pupil `look` off its middle. @param {C} c @param {number} x @param {number} y @param {number} size @param {number} open @param {[number, number]} look */
export const eye = (c, x, y, size, open, look) => {
  for (const [r, color, dx, dy] of /** @type {[number, string, number, number][]} */ ([[size, WHITE, 0, 0], [size * 0.4, INK, ...look]])) (c.fillStyle = color), c.beginPath(), c.ellipse(x + dx, y + dy * open, r, r * open, 0, 0, TAU), c.fill();
};
/** Bitview's sign, w wide, its middle at x, y. @param {C} c @param {number} x @param {number} y @param {number} w @param {string} color */
export const mark = (c, x, y, w, color) => {
  const k = w / 1.26;
  (c.fillStyle = color), c.beginPath();
  for (const [, op, at] of faces.mark.matchAll(/([MLZ])([^MLZ]*)/g)) {
    const [a, b] = at.trim().split(/\s+/).map(Number);
    if (op === "M") c.moveTo(x + a * k, y + b * k);
    else if (op === "L") c.lineTo(x + a * k, y + b * k);
    else c.closePath();
  }
  c.fill("evenodd");
};
/** A number of millions as the pictures say it: 216.1 MILLION; a smaller one whole. @param {number} v */
export const millions = (v) => (v < 1e6 ? v.toLocaleString("en-US") : `${(v / 1e6).toFixed(1)} MILLION`);
