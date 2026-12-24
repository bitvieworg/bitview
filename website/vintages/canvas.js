// @ts-check
// What every picture of the page is made with: its part of the page, a clean canvas, a name in a box.
import { stamp } from "./letters.js";
import { turned } from "./poster.js";
/** @typedef {import("./poster.js").Box} Box */

/** What the pictures need to know of the page: its colours, `quiet` the grey of the years that aren't picked; screen: the height of a screen with the browser's bars shown (the poster, 100svh), which stays as they come and go, so no picture changes size with them; beside: the most height for a picture that stands beside its words, whole on the screen with the way out over it, 0 where it stands under them.
 * @typedef {{ ground: string, ink: string, quiet: number[], screen: number, beside: number }} Room */

export const FACE = "-apple-system, system-ui, sans-serif";

/** A part of the page: its picture and its words. @param {string} name */
export const part = (name) => {
  const el = /** @type {HTMLElement} */ (document.querySelector(name)), find = (/** @type {string} */ inside) => /** @type {HTMLElement} */ (el.querySelector(inside));
  return { el, canvas: /** @type {HTMLCanvasElement} */ (find(":scope > canvas")), strong: find(".strong"), more: find(".more") };
};

/** Writes only what changed. @param {Element} el @param {string} text */
export const write = (el, text) => { if (el.textContent !== text) el.textContent = text; };

export const density = () => Math.min(3, devicePixelRatio);

/** A canvas as wide as its place and H high, cleared, in the page's points. @param {HTMLCanvasElement} canvas @param {number} h */
export function clean(canvas, h) {
  const w = canvas.clientWidth, d = density(), wide = Math.round(w * d), high = Math.round(h * d), c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  if (canvas.width !== wide || canvas.height !== high) { canvas.width = wide; canvas.height = high; canvas.style.height = `${h}px`; }
  c.setTransform(d, 0, 0, d, 0, 0); c.clearRect(0, 0, w, h);
  return { c, w, h };
}

/** A name in a box, on its side where the box is narrow, its cuts in proportion. @param {CanvasRenderingContext2D} c @param {string} text @param {Box} box @param {string} ink @param {string} cut */
export function put(c, text, box, ink, cut) {
  const side = turned(box.w, box.h), [w, h] = side ? [box.h, box.w] : [box.w, box.h];
  stamp(c, text, box, { ink, cut, pen: Math.max(0.9, Math.min(h * 0.085, (w / text.length) * 0.104)) }, side);
}
