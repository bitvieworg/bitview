// @ts-check
// What the pictures under the globe share: an Earth turned to a place, a country's outline on it, and where a spot of the
// ground is on the canvas. Each picture is drawn once for a size and stands still while the page scrolls.
import { AXIS, bearing, normal, seen, sum, view } from "./earth.js";
import { inks } from "./inks.js";
import { drawEarth, drawOutline } from "./light.js";
import { outlineOf } from "./pins.js";
import { sized } from "./relief.js";

/** @typedef {import("./earth.js").Vector} Vector */
/** @typedef {[x: number, y: number, R: number]} Ball */

/** The turn that has a country in front. */
export const turnTo = (/** @type {string} */ country) => bearing(AXIS, normal(sum(outlineOf(country))));
/** Where spots of the globe are on the canvas, `lift` radii from its middle, and how near the reader each is. */
const placer = (/** @type {number} */ turn, /** @type {Ball} */ [x, y, R]) => {
  const facing = view(AXIS, turn);
  return (/** @type {Vector} */ v, lift = 1) => {
    const [a, b, z] = seen(facing, v);
    return /** @type {[x: number, y: number, z: number]} */ ([x + a * R * lift, y - b * R * lift, z]);
  };
};
/** An Earth turned to `turn`, some countries outlined on it. */
export function drawGlobe(/** @type {CanvasRenderingContext2D} */ pen, /** @type {import("./light.js").Surface} */ earth, /** @type {number} */ turn, /** @type {Ball} */ ball, /** @type {number} */ height, /** @type {string[]} */ outlined = []) {
  const at = placer(turn, ball);
  drawEarth(pen, earth, turn, ball, height);
  for (const country of outlined) drawOutline(pen, outlineOf(country).map((v) => at(v)), inks.chalk, inks.halo.replace("rgb", "rgba").replace(")", ", 0.45)"));
  return at;
}
let queue = Promise.resolve();
/** Settles when every picture has been drawn once. */
export const allDrawn = () => queue;
/** A picture in a box: `paint` draws it and gives its words, again whenever the box changes size. Returns the redraw. The first time they wait their turn, one after the other, so that the page answers a finger between two of them. */
export function picture(/** @type {HTMLElement} */ box, /** @type {(pen: CanvasRenderingContext2D, width: number, height: number) => string} */ paint) {
  const canvas = /** @type {HTMLCanvasElement} */ (box.querySelector("canvas")), names = /** @type {HTMLElement} */ (box.querySelector(".names"));
  const draw = () => {
    const { pen, width, height } = sized(canvas);
    // (A window being measured can be a pixel wide.)
    if (width > 40) names.innerHTML = paint(pen, width, height);
  };
  let waits = true;
  new ResizeObserver(() => {
    if (!waits) return draw();
    waits = false;
    queue = queue.then(() => new Promise((next) => setTimeout(() => (draw(), next()))));
  }).observe(box);
  return draw;
}
/** A word of a picture, its middle at x, y. */
export const word = (/** @type {number} */ x, /** @type {number} */ y, /** @type {string} */ html, kind = "") => `<p class="${kind}" style="left:${x.toFixed(1)}px;top:${y.toFixed(1)}px">${html}</p>`;
