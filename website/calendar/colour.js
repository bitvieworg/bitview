// @ts-check
// What a day looks like: the nearer the price stood to its highest close, the darker by day and the lighter in the dark; the last shade is a new highest close.

export const dark = matchMedia("(prefers-color-scheme: dark)");
/** @typedef {[number, number, number]} RGB */
const hex = (/** @type {string} */ s) => s.split(" ").map((h) => /** @type {RGB} */ ([0, 2, 4].map((k) => parseInt(h.slice(k, k + 2), 16))));
// One stop each tenth of the highest close, from 10% to 100%, spaced so that neighbours are at least 7.1 apart (CIEDE2000), in the
// dark and in the light, for ordinary, red-blind and green-blind eyes alike; then the shade of a new highest close.
const HEAT = {
  dark: hex("1a0b05 371609 57230c 79330e 9c430e b8560f cf6911 e97e14 f9a043 ffc673 fff8e6"),
  light: hex("f9f2eb f9e4cd f9d2a9 fbb97d fb9e48 ea7d26 d95e03 c04c04 a33a08 87270a 340905"),
};
/** The colour of a day with nothing to show, the page's own `--bare`: every canvas carries it as its text colour, as a canvas can't read `light-dark()`. */
export const bareOn = (/** @type {HTMLCanvasElement} */ canvas) => getComputedStyle(canvas).color;
const mode = () => (dark.matches ? "dark" : "light");
function along(/** @type {RGB[]} */ stops, /** @type {number} */ t) {
  const x = Math.max(0, Math.min(1, t)) * (stops.length - 1),
    k = Math.min(stops.length - 2, Math.floor(x)),
    f = x - k;
  return /** @type {RGB} */ (stops[k].map((c, q) => Math.round(c + (stops[k + 1][q] - c) * f)));
}
/** The colour of a price standing at `share` of its highest close so far. */
export const heat = (/** @type {number} */ share) => {
  const s = HEAT[mode()];
  return share >= 1 ? s[10] : along(s.slice(0, 10), (share - 0.1) / 0.9);
};
export const css = (/** @type {RGB} */ c) => `rgb(${c.join(" ")})`;
/** The gauge under the picture: the same colours as a CSS gradient, the new highest close as its last 4%. */
const GAUGE = 0.96;
export const gauge = () => {
  const s = HEAT[mode()].map(css);
  return `linear-gradient(to right, ${s
    .slice(0, 10)
    .map((c, k) => `${c} ${((k / 9) * GAUGE * 100).toFixed(2)}%`)
    .join(", ")}, ${s[10]} ${GAUGE * 100}%)`;
};

const light = (/** @type {RGB} */ c) => {
  const [r, g, b] = c.map((v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const INKS = /** @type {RGB[]} */ ([
  [8, 9, 14],
  [255, 255, 255],
]);
/** The ink that reads best on a colour: 4.5 to 1 or better on every shade here. */
export const inkOn = (/** @type {RGB} */ c) => {
  const l = light(c);
  return (l + 0.05) / (light(INKS[0]) + 0.05) > 1.05 / (l + 0.05) ? INKS[0] : INKS[1];
};
