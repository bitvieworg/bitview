// @ts-check
// What every drawing below the timer is made of: a sharp canvas, the waits' own light, and when to draw.

export const $ = (/** @type {string} */ query) => /** @type {any} */ (document.querySelector(query));
export const TURN = Math.PI * 2, calm = matchMedia("(prefers-reduced-motion: reduce)"), dark = matchMedia("(prefers-color-scheme: dark)");
export const whole = (/** @type {number} */ n) => n.toLocaleString("en-US");
/** Minutes in words, to the nearest one. (A wait that's still running is counted in whole minutes, so its caller cuts it down.) */
export const minutes = (/** @type {number} */ n) => ((n = Math.round(n)) ? `${n} minute${n === 1 ? "" : "s"}` : "less than a minute");
export const colour = (/** @type {string} */ name) => getComputedStyle(document.documentElement).getPropertyValue(name);
export const clamp = (/** @type {number} */ t) => Math.min(1, Math.max(0, t));

/** The disc's colour, in the timer and in yesterday's ring: the ground's own at night. */
export const middle = (/** @type {string} */ ground, night = dark.matches) => (night ? ground : "#fcfdfd");

/** Said to who can't see it, and only what's worth breaking in for: a block. */
export const announce = (/** @type {string} */ words) => { $("#heard").textContent = words; };

/** The clock's own light, by minutes: gold for the short, violet for the long. */
const LIGHT = { true: [[0, 255, 206, 116], [6, 255, 160, 60], [13, 255, 104, 62], [22, 236, 66, 116], [34, 158, 88, 244], [60, 114, 98, 255]], false: [[0, 255, 176, 40], [6, 250, 138, 20], [13, 246, 92, 48], [22, 222, 52, 106], [34, 136, 70, 222], [60, 80, 66, 226]] };
export function light(/** @type {number} */ at, alpha = 1, night = dark.matches) {
  const stops = LIGHT[/** @type {"true" | "false"} */ (String(night))], k = Math.max(1, stops.findIndex((s) => s[0] >= at)), z = at >= 60 ? stops.length - 1 : k, a = stops[z - 1], b = stops[z], p = clamp((at - a[0]) / (b[0] - a[0]));
  return `rgb(${[1, 2, 3].map((n) => Math.round(a[n] + (b[n] - a[n]) * p)).join(" ")} / ${alpha})`;
}
/** Fills in what a sentence of the page has room for, in its order: the words stand in index.html. @param {string} query @param {(string | number)[]} values */
export const figures = (query, ...values) => $(query).querySelectorAll("i").forEach((/** @type {HTMLElement} */ place, /** @type {number} */ i) => { place.textContent = String(values[i]); place.className = "in"; });
/** A picture whose answer didn't come says so in its place. @param {HTMLElement} canvas @param {boolean} value */
export const lost = (canvas, value) => canvas.parentElement?.classList.toggle("lost", value);
/** A canvas at the screen's own sharpness. @returns {[CanvasRenderingContext2D, number, number]} */
export function sheet(/** @type {HTMLCanvasElement} */ canvas) {
  // (Through 0: after WebKit has emptied a canvas, one kept at its size brings back fills and no strokes.)
  const { clientWidth: w, clientHeight: h } = canvas, c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), sharp = devicePixelRatio;
  canvas.width = 0; canvas.width = Math.round(w * sharp); canvas.height = Math.round(h * sharp); c.scale(sharp, sharp);
  return [c, w, h];
}
/** Runs `step` with 0 to 1 for so long; at once under reduced motion. */
export const play = (/** @type {number} */ ms, /** @type {(p: number) => void} */ step) => new Promise((done) => {
  if (calm.matches) { step(1); return done(0); }
  const t0 = performance.now(), go = (/** @type {number} */ t) => { const p = clamp((t - t0) / ms); step(p); if (p < 1) requestAnimationFrame(go); else done(0); };
  requestAnimationFrame(go);
});
/** @type {Map<Element, () => void>} */ export const drawings = new Map();
/** Draws a canvas now and whenever its width has changed; while it isn't shown it has none. @param {HTMLCanvasElement} canvas @param {() => void} draw */
export function keep(canvas, draw) { drawings.set(canvas, () => canvas.clientWidth && draw()); seen.observe(canvas); }
const seen = new ResizeObserver((entries) => { for (const { target } of entries) if (/** @type {HTMLCanvasElement} */ (target).width !== Math.round(target.clientWidth * devicePixelRatio)) drawings.get(target)?.(); });
