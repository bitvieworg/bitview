// @ts-check
import { ALL, COIN, byYear, known } from "./chain.js";

/* ---- Colour: green while it is dollars, orange at one bitcoin, deep red at all of them, and nothing but the page beyond. ---- */
export const dark = matchMedia("(prefers-color-scheme: dark)");
export const hex = (/** @type {string} */ c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
export const mix = (/** @type {string} */ a, /** @type {string} */ b, /** @type {number} */ t) => "#" + hex(a).map((v, i) => Math.round(v + (hex(b)[i] - v) * t).toString(16).padStart(2, "0")).join("");
export const ramp = (/** @type {string[]} */ c, /** @type {number} */ t) => { const x = Math.min(1, Math.max(0, t)) * (c.length - 1), i = Math.min(c.length - 2, Math.floor(x)); return mix(c[i], c[i + 1], x - i); };
const light = (/** @type {string} */ c) => hex(c).map((v) => (v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
export const inkOn = (/** @type {string} */ c) => light(c) > 0.205 ? look.dark : look.light;
/** The colours and the sizes of its letters, from the top of the page's stylesheet. `grow`: how much larger the reader has set all text. */
const paint = () => {
  const style = getComputedStyle(document.documentElement), list = (/** @type {string} */ name) => style.getPropertyValue(`--${name}`).trim().split(/\s+/);
  const plain = (/** @type {string} */ name) => parseFloat(list(name)[0]), grow = /** @type {HTMLElement} */ (document.querySelector("#short")).offsetWidth / 10 / plain("text"), size = (/** @type {string} */ name) => plain(name) * grow;
  return { grow, small: size("small"), text: size("text"), name: size("name"), num: size("num"), shade: list("shade")[0], fire: list("fire"), forest: list("forest"), dark: list("dark-ink")[0], light: list("light-ink")[0], green: list("green"), orange: list("orange"), other: list("other")[0], ground: list("ground")[0], sprout: list("sprout"), ember: list("ember") };
};

/* ---- The drawing: one list of circles, smallest first, the same at every scale. ---- */
/** @typedef {{ to: number, fill: string, seed?: boolean }} Band */
/** @type {Band[]} */
let bands = [];
export let look = /** @type {ReturnType<typeof paint>} */ ({});
export let first = 0; // the first dot's amount
export let each = 0; // what each ring of one bitcoin holds
export function compose() {
  const { price, now, made } = known, p = look = paint(), mined = now?.circulating_supply ?? ALL;
  const years = made ? byYear(made) : Array.from({ length: Math.ceil(mined / COIN / 1e6) }, (_, i) => Math.min(mined, (i + 1) * 1e6 * COIN));
  // The largest of $1, $5, $10, $50… that goes 3,500 times into one bitcoin: fewer, and its far edge is on the first screen; many more, and it is ten screens away.
  const most = price ? price / 3500 : 0, ten = 10 ** Math.floor(Math.log10(most));
  first = price ? ten * (most >= 5 * ten ? 5 : 1) * (COIN / price) : COIN / 5000;
  const seeds = [1, 5, 15, 40, 80, 150, 300, 550, ...Array.from({ length: 60 }, (_, i) => 1000 * (i + 1))].filter((n) => n < first * 0.97), { sprout, ember: EMBER } = p;
  // Tenfold from the dot to the largest ball of the first screen, then rings that hold as much as that ball, every other one a little aside so each can be seen.
  const tens = [1, 10, 100];
  each = [1, 2, 5, 10].map((k) => k * 100 * first).find((v) => COIN / v < 130) ?? COIN / 100;
  const count = Math.ceil(COIN / each - 1e-9);
  const EDGES = [2, 3, 4, 5, 6, 7, 8, 9, 10, 25, 50, 100, 200, 300, 500, 750, ...Array.from({ length: 19 }, (_, i) => 1000 + 500 * i)];
  bands = [
    ...seeds.map((to, i) => ({ to, fill: i ? ramp(sprout, i / seeds.length) : inkOn(ramp(sprout, 1 / seeds.length)), seed: true })),
    ...tens.map((k, i) => ({ to: first * k, fill: p.green[i] })),
    ...Array.from({ length: count }, (_, i) => {
      const t = i / (count - 1), fill = ramp(p.orange, t);
      return { to: Math.min(COIN, each * (i + 1)), fill: i % 2 || i === count - 1 ? fill : mix(fill, p.other, 0.08) };
    }).filter((b) => b.to > first * /** @type {number} */ (tens.at(-1))),
    ...EDGES.map((n, i) => ({ to: n * COIN, fill: mix(ramp(EMBER, 0.2 + (0.26 * i) / EDGES.length), i % 2 ? EMBER[3] : EMBER[0], n > 10 ? 0.07 : 0.1) })),
    // From here on a ring is a year's coins. Its colour steps down with each halving, nearly every four years.
    ...years.map((to, i) => ({ to, fill: mix(ramp(EMBER, 0.6 + 0.115 * Math.floor(i / 4)), i % 2 ? EMBER[0] : p.shade, i % 2 ? 0.08 : 0.16) })),
    { to: Infinity, fill: p.ground },
  ];
}
/** The circles that show, outermost first: the first one is the ground of all. Inside the first dot nothing shows until there is room for it.
 * @param {number} unit one bitcoin's radius @param {number} near @param {number} far how far from the middle the nearest and the farthest point in view are */
export function showing(unit, near, far) {
  const out = [], room = Math.min(1, Math.max(0, (unit * Math.sqrt(first / COIN) - 30) / 90));
  for (let i = bands.length - 1; i >= 0; i--) {
    const b = bands[i], r = unit * Math.sqrt(b.to / COIN);
    if (b.seed && !room) break;
    if (r > far && i && unit * Math.sqrt(bands[i - 1].to / COIN) >= far) continue; // (the one inside it hides it)
    if (r <= near || r < 0.4) break;
    out.push({ r, fill: b.seed && room < 1 ? mix(look.green[0], b.fill, room) : b.fill });
  }
  return out;
}
export const fillAt = (/** @type {number} */ v) => /** @type {Band} */ (bands.find((b) => b.to > v)).fill;

/** The two lines from one circle to another below it, and what lies between them. @param {number} x @param {number} y1 @param {number} r1 @param {number} y2 @param {number} r2 @param {string} ink @param {string} tint */
export const cone = (x, y1, r1, y2, r2, ink, tint) => {
  const sin = (r1 - r2) / (y2 - y1), cos = Math.sqrt(1 - sin * sin), side = (/** @type {number} */ k) => `${x + k * r1 * cos} ${y1 + r1 * sin}`, foot = (/** @type {number} */ k) => `${x + k * r2 * cos} ${y2 + r2 * sin}`;
  return `<path d="M${side(-1)}L${foot(-1)}L${foot(1)}L${side(1)}Z" fill="${tint}" fill-opacity=".4"/><path d="M${side(-1)}L${foot(-1)}M${side(1)}L${foot(1)}" stroke="${ink}" stroke-width="2" fill="none"/>`;
};
/** Words along a ring round 0 0, centred at its foot, or over its top. @param {string} id @param {number} r @param {string} html @param {number} px @param {string} ink */
export const curved = (id, r, html, px, ink, over = false) => `<path id="${id}" d="M${-r} 0A${r} ${r} 0 0 ${+over} ${r} 0" fill="none"/><text font-size="${Math.min(px, (2.7 * r) / (0.55 * html.length))}" fill="${ink}" text-anchor="middle"><textPath href="#${id}" startOffset="50%">${html}</textPath></text>`;
/** The whole circle of an amount, so wide. @param {number} v @param {number} x @param {number} y @param {number} r */
export const disc = (v, x, y, r) => showing(r / Math.sqrt(v / COIN), 0, r * 0.999).map((c) => `<circle cx="${x}" cy="${y}" r="${Math.min(r, c.r)}" fill="${c.fill}"/>`).join("");
