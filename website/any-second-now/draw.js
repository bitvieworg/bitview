// @ts-check
// What every drawing below the timer is made of: a sharp canvas, the waits' own light, and when to draw.

export const $ = (/** @type {string} */ query) => /** @type {any} */ (document.querySelector(query));
export const TURN = Math.PI * 2, calm = matchMedia("(prefers-reduced-motion: reduce)"), dark = matchMedia("(prefers-color-scheme: dark)");
export const whole = (/** @type {number} */ n) => n.toLocaleString("en-US");
/** Minutes in words, to the nearest one. (A wait that's still running is counted in whole minutes, so its caller cuts it down.) */
export const minutes = (/** @type {number} */ n) => ((n = Math.round(n)), `${n} minute${n === 1 ? "" : "s"}`);
export const colour = (/** @type {string} */ name) => getComputedStyle(document.documentElement).getPropertyValue(name);
export const clamp = (/** @type {number} */ t) => Math.min(1, Math.max(0, t));

/** Said to who can't see it, and only what's worth breaking in for: a block. */
export const announce = (/** @type {string} */ words) => { $("#heard").textContent = words; };

/** The clock's own light, by minutes: gold for the short, violet for the long. */
const LIGHT = { true: [[0, 255, 206, 116], [6, 255, 160, 60], [13, 255, 104, 62], [22, 236, 66, 116], [34, 158, 88, 244], [60, 114, 98, 255]], false: [[0, 255, 176, 40], [6, 250, 138, 20], [13, 246, 92, 48], [22, 222, 52, 106], [34, 136, 70, 222], [60, 80, 66, 226]] };
export function light(/** @type {number} */ at, alpha = 1) {
  const stops = LIGHT[/** @type {"true" | "false"} */ (String(dark.matches))], k = Math.max(1, stops.findIndex((s) => s[0] >= at)), z = at >= 60 ? stops.length - 1 : k, a = stops[z - 1], b = stops[z], p = clamp((at - a[0]) / (b[0] - a[0]));
  return `rgb(${[1, 2, 3].map((n) => Math.round(a[n] + (b[n] - a[n]) * p)).join(" ")} / ${alpha})`;
}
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
/** A round plate like the clock's face, `r` its radius, at the middle of `c`. */
export function plate(/** @type {CanvasRenderingContext2D} */ c, /** @type {number} */ r) {
  const night = dark.matches, sharp = devicePixelRatio, disc = (/** @type {number} */ radius) => { c.beginPath(); c.arc(0, 0, radius, 0, TURN); };
  const f = c.createLinearGradient(-r * 0.6, -r, r * 0.6, r); (night ? ["#3a3d47", "#1b1d24", "#0c0d11"] : ["#fff", "#e3e6ea", "#b9bec6"]).forEach((s, i) => f.addColorStop(i / 2, s));
  c.save(); c.shadowColor = night ? "#000" : "#26304a66"; c.shadowBlur = r * 0.06 * sharp; c.shadowOffsetX = r * 0.015 * sharp; c.shadowOffsetY = r * 0.03 * sharp; c.fillStyle = f; disc(r); c.fill(); c.restore();
  const e = c.createLinearGradient(-r * 0.6, -r, r * 0.6, r); (night ? ["#8d92a0", "#2a2c34", "#4a4d58"] : ["#fff", "#aab0b9", "#7f858f"]).forEach((s, i) => e.addColorStop(i / 2, s)); c.strokeStyle = e; c.lineWidth = Math.max(1, r * 0.012); disc(r * 0.994); c.stroke();
  c.fillStyle = night ? "#121318" : "#f8f9fa"; disc(r * 0.95); c.fill();
}
