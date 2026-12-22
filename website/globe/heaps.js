// @ts-check
// A heap of pins for each pool whose blocks have nowhere to stand: the globe's own pins, at its size and as close
// together, so equal shares cover equal ground on both.
import { GAP, HEAD, LONG, drawPins } from "./earth.js";
import { inks } from "./inks.js";
import { count, escaped } from "./words.js";

/** @typedef {{ name: string, blocks: number, pins: number }} Heap */

/** How much ground a pin has, across, in globe radii: its site's, raised to its head. */
const ROOM = ((GAP * Math.PI) / 180) * (1 + LONG), BETWEEN = 20;
/** A heap is at most this many times as wide as high. */
const FLATTEST = 3.2;
/** Evenly spread between 0 and 1, the same each time for the same number: a heap keeps its shape as the page is drawn again. */
export const noise = (/** @type {number} */ i) => {
  const x = Math.sin(i * 127.1 + 311.7) * 43758.5453;
  return x - Math.floor(x);
};
/** How wide a heap of so many pins is, so many times as wide as high (half an ellipse, each pin with its room). */
const across = (/** @type {number} */ pins, /** @type {number} */ R, /** @type {number} */ flat) => Math.sqrt((pins * (ROOM * R) ** 2 * flat) / (Math.PI / 4));

/** The heaps in `box`, for a globe of radius R: the room decides how many stand in a row and how steep they are. */
export function drawHeaps(/** @type {HTMLElement} */ box, /** @type {Heap[]} */ heaps, /** @type {number} */ R) {
  if (!heaps.length || !R) return box.replaceChildren();
  const long = LONG * R, most = Math.max(...heaps.map(({ pins }) => pins)), roomOf = (/** @type {number} */ columns) => (box.clientWidth - BETWEEN * (columns - 1)) / columns - long * 1.4;
  const columns = [heaps.length, Math.ceil(heaps.length / 2)].find((columns) => roomOf(columns) >= across(most, R, 2)) ?? 2, flat = Math.min(FLATTEST, (FLATTEST * roomOf(columns) ** 2) / across(most, R, FLATTEST) ** 2);
  box.style.gridTemplateColumns = `repeat(${columns}, minmax(0, 1fr))`;
  box.innerHTML = heaps.map(({ name, blocks }) => `<figure><canvas aria-hidden="true"></canvas><figcaption><span>${escaped(name)}</span><span>${count(blocks)}</span></figcaption></figure>`).join("");
  box.querySelectorAll("canvas").forEach((canvas, i) => {
    const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), density = devicePixelRatio, wide = across(heaps[i].pins, R, flat), width = wide + long * 1.4, height = wide / flat + HEAD * R * 2 + 4, foot = height - HEAD * R - 1;
    canvas.style.width = `${width}px`;
    canvas.style.height = `${height}px`;
    canvas.width = width * density;
    canvas.height = height * density;
    context.scale(density, density);
    drawPins(context, mound(heaps[i].pins, width / 2, foot, wide, wide / flat, i * 1e4).map(([x, y], pin) => {
      const lean = (noise(pin + 0.3) - 0.5) * 1.5, side = x > width / 2 ? 1 : -1;
      return { i: pin, head: [x, y], foot: [x + side * Math.cos(lean) * long * 0.8, Math.min(foot, y + Math.sin(lean) * long * 0.4)], z: 1 };
    }), HEAD * R, inks);
  });
}
/** The heads of a heap, half an ellipse on the ground: each put down in the roomiest of a few spots, so they lie loose but evenly. */
function mound(/** @type {number} */ pins, /** @type {number} */ middle, /** @type {number} */ ground, /** @type {number} */ width, /** @type {number} */ height, /** @type {number} */ seed) {
  const TRIES = 14, heads = /** @type {[number, number][]} */ ([]);
  while (heads.length < pins) {
    let room = -1, put = /** @type {[number, number]} */ ([0, 0]);
    for (let i = 0; i < TRIES; i++) {
      const angle = Math.PI * noise(seed++), r = Math.sqrt(noise(seed++)), x = middle + (Math.cos(angle) * r * width) / 2, y = ground - Math.sin(angle) * r * height;
      const free = heads.reduce((least, [a, b]) => Math.min(least, (x - a) ** 2 + (y - b) ** 2), Infinity);
      if (free > room) [room, put] = [free, [x, y]];
    }
    heads.push(put);
  }
  return heads;
}
