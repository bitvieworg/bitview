// @ts-check
// What the pictures share: a canvas at the screen's own dots, the haze over a far field, and small helpers.

export const $ = (/** @type {string} */ s) => /** @type {HTMLElement} */ (document.querySelector(s));
export const canvas = (/** @type {string} */ s) => /** @type {HTMLCanvasElement} */ ($(s));
/** @param {string} tag @param {Record<string, any>} set @param {(Node | string)[]} inside */
export const make = (tag, set, ...inside) => { const e = Object.assign(document.createElement(tag), set); e.append(...inside); return e; };
export const strong = (/** @type {string} */ text) => make("strong", { textContent: text });
export const clamp = (/** @type {number} */ v, /** @type {number} */ low, /** @type {number} */ high) => Math.max(low, Math.min(high, v));
export const total = (/** @type {number[]} */ v) => v.reduce((a, b) => a + b, 0);
export const whole = new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 });
export const dark = matchMedia("(prefers-color-scheme: dark)");

/** How many dots a canvas's place on the screen has. @param {HTMLCanvasElement} c */
function room(c) {
  const { width, height } = c.getBoundingClientRect(), dots = Math.min(3, devicePixelRatio);
  return { dots, width: Math.round(width * dots), height: Math.round(height * dots) };
}
/** Whether a canvas is as large as its place still. @param {HTMLCanvasElement} c */
export const fits = (c) => { const { width, height } = room(c); return c.width === width && c.height === height; };

/** @typedef {ReturnType<typeof fit>} Drawing */
/** Clears a canvas and makes it as large as its place. Its colours, and its font for `letter` and `write`, are the style sheet's, so words drawn on it grow with the visitor's letters. `edge`: what a picture keeps free at its sides. @param {HTMLCanvasElement} c */
export function fit(c) {
  const { dots, width, height } = room(c), style = getComputedStyle(c), letter = parseFloat(style.fontSize) * dots;
  // (To nothing first: one that WebKit has emptied takes fills again at its old size, but no strokes.)
  c.width = 0, c.width = width, c.height = height;
  const g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d")), write = (/** @type {number} */ size) => (g.font = `${style.fontWeight} ${size}px ${style.fontFamily}`);
  g.imageSmoothingQuality = "high";
  write(letter);
  return { g, dots, width, height, letter, write, edge: 20 * dots, ground: style.getPropertyValue("--ground"), ink: style.getPropertyValue("--ink") };
}

/** How far down its picture a haze at full strength lets nothing through. */
export const HIDDEN = 0.096;
/** Where a field's coins are smaller than the screen can show they go into the ground's own tone, as at a horizon. @param {Drawing} on @param {number} strength 0 to 1 */
export function horizon({ g, width, height, ground }, strength) {
  const haze = g.createLinearGradient(0, height * HIDDEN, 0, height * 0.64);
  haze.addColorStop(0, ground), haze.addColorStop(0.412, `rgb(from ${ground} r g b / 0.69)`), haze.addColorStop(1, `rgb(from ${ground} r g b / 0)`);
  g.globalAlpha = strength, g.fillStyle = haze, g.fillRect(0, 0, width, height * 0.64), g.globalAlpha = 1;
}
