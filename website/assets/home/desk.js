// @ts-check
// Studio's mixing desk: thirty channels, thirty months. The fader stands where the price stood that month, and its lamps play the same month's payments, day after day, a lamp for each 48,000.
import { over, sheet } from "./living.js";
import boards from "./desk.json" with { type: "json" };
const DAY = 1100, CHANNELS = 30;  // DAY: how long one plays, ms
const level = (/** @type {number} */ day, /** @type {number} */ i) => boards.days.charCodeAt((day % 30) * CHANNELS + i) - 65;

/** @param {import("./living.js").Poster} poster */
export default async function desk(poster) {
  const at = /** @type {Record<string, any>} */ (boards.studio)[poster.name];
  if (!at) return;
  const lamps = await sheet(`${poster.name}-lamps.webp`), [x, y, w] = at.box, scale = lamps.naturalWidth / w, half = lamps.naturalHeight / 2, p = at.plane, c = document.createElement("canvas"), g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d"));
  if (poster.signal.aborted) return;
  c.width = Math.round(w * scale); c.height = Math.round(at.box[3] * scale); over(poster, at.size, at.box, c);
  const shown = Array.from({ length: CHANNELS }, (_, i) => level(0, i));
  let runs = 0, played = 0, last = 0;
  /** Channel i's lamp k in the canvas, between the lamps at the halves. @param {number} i @param {number} k @returns {[number, number]} */
  const spot = (i, k) => { const z = p[6] * i + p[7] * k + 1; return [((p[0] * i + p[1] * k + p[2]) / z - x) * scale, ((p[3] * i + p[4] * k + p[5]) / z - y) * scale]; };
  /** Lights channel i's lamps up to `to`, or puts them out down to it. @param {number} i @param {number} from @param {number} to */
  function light(i, from, to) {
    const on = to > from, low = Math.min(from, to) - .5, high = Math.max(from, to) - .5;
    g.save(); g.beginPath(); g.moveTo(...spot(i - .5, low)); g.lineTo(...spot(i + .5, low)); g.lineTo(...spot(i + .5, high)); g.lineTo(...spot(i - .5, high)); g.closePath(); g.clip();
    g.drawImage(lamps, 0, on ? half : 0, lamps.naturalWidth, half, 0, 0, lamps.naturalWidth, half); g.restore();
  }
  /** @param {number} t */
  function step(t) {
    played += Math.min(50, t - (last || t)); last = t;
    for (let i = 0; i < CHANNELS; i++) {
      // Each a little after the one on its left; up faster than down, as a meter's needle is.
      const on = Math.max(0, played / DAY - i * .02), day = Math.floor(on), a = level(day, i), b = level(day + 1, i), part = Math.min(1, (on - day) * (b > a ? 2.2 : 1.25)), now = Math.round(a + (b - a) * part * part * (3 - 2 * part));
      if (now !== shown[i]) { light(i, shown[i], now); shown[i] = now; }
    }
    runs = requestAnimationFrame(step);
  }
  poster.lives(.35, (now) => { cancelAnimationFrame(runs); last = 0; if (now) runs = requestAnimationFrame(step); });
}
