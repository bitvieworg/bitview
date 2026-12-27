// @ts-check
// Home's rows as home.mjs writes them into index.html: which apps stand in which row, how large, and, at each width of the page, where every app's picture lies in its card, so that all that
// must be seen of it stands clear of the name. The look is assets/home/home.css's; the sentences are lines.js's; what a picture measures is home-pictures.mjs's.
import { FLAG } from "../website/assets/home/flag.js";

/** @typedef {[left: number, top: number, right: number, bottom: number]} Box parts of a picture's width and height */
/** @typedef {"tall" | "square" | "broad" | "wide"} Shape */
/** @typedef {{ see: Partial<Record<Shape, Box>>, ink?: "day" | "pale" | "mud" | "lit", views?: string[], only?: Shape, lies?: boolean }} Poster
 * `see`: what must be seen of its picture, for each shape it is drawn in (`posters/NAME-SHAPE.webp`, or `-dark` and `-light` of it; a drawing is an `.svg`). `ink`, the words on it: white, but `day` black by day,
 * `pale` always black, `mud` Bottoms' own, `lit` white though it has a picture for day too. `views`: it has a picture for each of several answers (page.js's `called`), the first until one is known.
 * `only`: the one shape its card takes. `lies`: the page behind it begins with this very picture, and home.css says where it lies there (`.NAME-lies`). */

/** @type {Record<string, Poster>} */
export const POSTERS = {
  growth: { see: { tall: [0.02, 0.07, 0.96, 0.79], broad: [0.17, 0.08, 0.9, 0.74] } },
  midlines: { see: { tall: [0.2, 0.07, 0.6, 0.63] } },
  never: { see: { tall: [0.16, 0.07, 0.84, 0.6] }, views: ["never", "sunk"] },
  bottoms: { see: { tall: [0.26, 0.22, 0.8, 0.65] }, ink: "mud" },
  pendulum: { see: { tall: [0.08, 0, 0.9, 0.63], broad: [0.21, 0, 0.82, 0.76] }, ink: "pale" },
  bedrock: { see: { tall: [0.02, 0.14, 0.82, 0.45] } },
  explorer: { see: { tall: [0.15, 0.2, 0.7, 0.52] } },
  // (Its wide one is 126 KB.)
  tide: { see: { tall: [0.35, 0.2, 0.65, 0.66] }, ink: "day" },
  size: { see: { tall: [0.03, 0, 0.95, 0.71], square: [0.28, 0, 0.71, 0.5] }, ink: "pale" },
  rate: { see: { tall: [0.037, 0.055, 0.962, 0.457] } },
  stack: { see: { tall: [0.03, 0.13, 0.97, 0.68], square: [0.19, 0.04, 0.81, 0.6], broad: [0.44, 0.19, 0.93, 0.82] } },
  oracle: { see: { tall: [0.13, 0.06, 0.88, 0.71], square: [0.25, 0.04, 0.74, 0.66] } },
  miners: { see: { tall: [0, 0.02, 0.95, 0.7], broad: [0.06, 0.03, 0.83, 0.57] } },
  "any-second-now": { see: { tall: [0.14, 0.07, 0.86, 0.6], wide: [0.55, 0.06, 0.9, 0.7] } },
  globe: { see: { tall: [0.15, 0, 0.95, 0.7], wide: [0.24, 0.02, 0.92, 0.86] }, views: ["globe-china", "globe-america", "globe"] },
  satoshi: { see: { tall: [0.22, 0.07, 0.75, 0.54], wide: [0.56, 0.05, 0.84, 0.7] }, ink: "day" },
  settled: { see: { tall: [0.09, 0.07, 0.975, 0.565] }, ink: "day" },
  hourglass: { see: { tall: [0.27, 0.05, 0.73, 0.71] }, ink: "lit", lies: true },
  calendar: { see: { tall: [0.05, 0.02, 0.95, 0.735], wide: [0.49, 0.04, 0.965, 0.92] } },
  oops: { see: { tall: [0.15, 0, 0.97, 0.59] }, ink: "day" },
  lost: { see: { tall: [0.06, 0.06, 0.94, 0.64] }, ink: "day" },
  patina: { see: { tall: [0.3, 0.1, 0.7, 0.7], wide: [0.5, 0.1, 0.87, 0.8] }, ink: "day" },
  exposed: { see: { tall: [0.12, 0.12, 0.9, 0.775], square: [0.27, 0.118, 0.75, 0.708], broad: [0.53, 0.26, 0.87, 0.88] } },
  trail: { see: { tall: [0.02, 0.02, 0.98, 0.76], broad: [0.14, 0.04, 0.9, 0.76] } },
  distribution: { see: { tall: [0.05, 0.07, 1, 0.66], square: [0.05, 0.05, 1, 0.56], broad: [0.05, 0.07, 1, 0.6] }, ink: "day" },
  "gain-loss": { see: { tall: [0.22, 0.01, 0.98, 0.72], broad: [0.29, 0.09, 0.83, 0.63] }, views: ["loss", "loss-far", "even", "gain", "gain-far"] },
  // (The tray that fills its card best.)
  vintages: { see: { tall: [0.02, 0.05, 0.98, 0.7], square: [0.1, 0.07, 0.91, 0.76] }, ink: "day", only: "square" },
  studio: { see: { tall: [0, 0, 1, 0.5], broad: [0.02, 0.2, 1, 0.66] } },
  catalog: { see: { tall: [0.02, 0, 1, 0.68], broad: [0.44, 0.07, 0.98, 0.51] }, ink: "pale" },
  blog: { see: { tall: [0.03, 0.1, 0.97, 0.57], broad: [0.51, 0.07, 0.975, 0.71] }, ink: "pale" },
};
/** Its name stands in its picture, in the eclipse: where that is, its middle and its width. @type {Partial<Record<Shape, [x: number, y: number, radius: number]>>} */
const SUN = { tall: [0.5, 0.344, 0.32], wide: [0.72, 0.385, 0.149] };

/** Where a number stands in its app's tall picture, should it be among the ten (home-top.json), in hundredths of the card: from the left, from the top, and how high; `sky`: how much of its own the picture gets over it, in points of a card 195 high. `ink`: by night, and by day,
 * where white can't be read. What is in front of it there is cut from it (home-pictures.mjs). @type {Record<string, { at: [left: number, top: number, high: number], sky: number, ink?: string[] }>} */
const NUMBERS = {
  studio: { at: [8, 5, 43], sky: 42 },
  exposed: { at: [5, 5, 41], sky: 36 },
  bedrock: { at: [7, 5, 44], sky: 30 },
  trail: { at: [47, 6, 46], sky: 0, ink: ["#ffffff", "#0c4a4e"] },
  pendulum: { at: [7, 6, 44], sky: 22, ink: ["#171310"] },
  bottoms: { at: [7, 5, 44], sky: 0 },
  explorer: { at: [8, 5, 37], sky: 62 },
  growth: { at: [6, 5, 43], sky: 10 },
  oracle: { at: [6, 4.5, 40], sky: 60 },
  miners: { at: [6, 5, 35], sky: 44 },
};

/** @typedef {"tall" | "small" | "two" | "large" | "pairs" | "wide"} Kind `two` and `pairs`: the first app over the page's whole width, the others under it, in `pairs` the next one large, then two by two */
/** The rows, top to bottom. `name` left out: lines.js says it, with a figure (`price`). @type {{ id: string, name?: string, kind: Kind, apps: string[] }[]} */
export const ROWS = [
  { id: "mining", name: "Who makes new bitcoin, and when", kind: "two", apps: ["miners", "any-second-now", "globe"] },
  { id: "value", kind: "tall", apps: ["growth", "midlines", "never", "bottoms", "pendulum", "bedrock"] },
  { id: "data", name: "Dig into the data", kind: "wide", apps: ["studio", "catalog", "blog"] },
  { id: "answers", name: "Quick answers", kind: "small", apps: ["explorer", "tide", "size", "rate", "stack", "oracle"] },
  { id: "coins", name: "Who holds, who spends", kind: "pairs", apps: ["gain-loss", "lost", "exposed", "patina", "distribution", "trail"] },
  { id: "history", name: "Since 2009", kind: "large", apps: ["settled", "satoshi", "hourglass", "calendar", "oops", "vintages"] },
];
/** Those over the page's whole width. */
const WHOLE = new Set(ROWS.filter(({ kind }) => kind === "two" || kind === "pairs").map(({ apps }) => apps[0]));
export const APPS = ROWS.flatMap(({ apps }) => apps);

/** The widths the page is laid out at: the room (px) it is reckoned for, its side and the gap between two cards, and for each kind of row how many cards the room shows and how high one is for its width.
 * `whole`: how high the one over the whole width is. `pairs`: the large card's and the small ones' part of the room, and the large one's height for its width.
 * @type {{ media: string, room: number, side: number, gap: number, tall: number[], small: number[], two: number[], large: number[], wide: number[], pairs: number[], whole: number }[]} */
const WIDTHS = [
  { media: "(width<390px)", room: 338, side: 20, gap: 10, tall: [2.2, 1.9], small: [2.4, 1.75], two: [2, 1.6], large: [1.7, 1.62], wide: [1.18, 0.74], pairs: [0.5, 0.415, 2.45], whole: 1.12 },
  { media: "(390px<=width<600px)", room: 402, side: 20, gap: 10, tall: [2.2, 1.84], small: [2.5, 1.7], two: [2, 1.52], large: [1.7, 1.62], wide: [1.18, 0.7], pairs: [0.5, 0.415, 2.35], whole: 1.06 },
  { media: "(600px<=width<900px)", room: 669, side: 20, gap: 10, tall: [3.3, 1.8], small: [3.7, 1.56], two: [2, 1.12], large: [2.55, 1.56], wide: [1.6, 0.66], pairs: [0.4, 0.33, 2.17], whole: 0.7 },
  { media: "(900px<=width<1200px)", room: 951, side: 48, gap: 10, tall: [4.6, 1.72], small: [5.3, 1.52], two: [2, 0.66], large: [3.6, 1.5], wide: [2.35, 0.64], pairs: [0.33, 0.29, 2.1], whole: 0.495 },
  { media: "(width>=1200px)", room: 1470, side: 48, gap: 12, tall: [6, 1.72], small: [6, 1.36], two: [2, 0.55], large: [5, 1.5], wide: [3, 0.62], pairs: [0.36, 0.309, 1.42], whole: 0.475 },
];
/** Beside a picture that fills the right of a lying card its words keep to this part of the width. @type {Record<string, number>} */
const COLUMN = { globe: 0.31, "any-second-now": 0.27 };
/** Between what must be seen of a picture and the name (px). */
const GAP = 10;
/** What a picture may lose of what must be seen before it is said, as a part of its card's shorter side. (Not asked of one over the whole width, whose words stand beside it, nor of the ten, which give their number the room.) */
const CUT = 0.1;

const clamp = (/** @type {number} */ low, /** @type {number} */ v, /** @type {number} */ high) => Math.max(low, Math.min(v, high));
const f4 = (/** @type {number} */ v) => v.toFixed(4);
const linear = (/** @type {number} */ v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const light = (/** @type {number[]} */ [r, g, b]) => 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
/** The light of a black ink, and of Bottoms' own. */
const BLACK = 0.008, MUD = light([6, 54, 60]);

/** One width of the page: the CSS of its rows, and how large each app's card is there (px). @param {typeof WIDTHS[number]} at */
function sized(at) {
  const { room: page, side, gap } = at, room = page - side, large = /** @type {Record<string, [number, number]>} */ ({});
  let css = `:root{--gutter:${gap}px}`;
  for (const { kind, apps: [...apps] } of ROWS) {
    if (WHOLE.has(apps[0])) large[/** @type {string} */ (apps.shift())] = [page, page * at.whole];
    if (kind === "pairs") {
      const [first, rest, high] = at.pairs, wide = at === WIDTHS.at(-1), inner = room - (wide ? side : 0), w = inner * first, sw = inner * rest, sh = (w * high - gap) / 2, whole = wide ? "(100vw - var(--left) - var(--right))" : "var(--room)";
      css += `.pairs{--hi:${high};--poster:calc(${whole}*${first});--stack:calc(${whole}*${rest})}.pairs li:first-child{--shape:1/${high}}.pairs li:not(:first-child){--shape:${sw.toFixed(1)}/${sh.toFixed(1)}}`;
      for (const app of apps) large[app] = app === apps[0] ? [w, w * high] : [sw, sh];
      continue;
    }
    // (As many as fill the room to its other side, or some more, the last cut by the screen's edge.)
    const [across, high] = at[kind], full = Number.isInteger(across), gaps = Math.ceil(across) - 1, w = (room - (full ? side : 0) - gaps * gap) / across;
    css += `.${kind}{--poster:calc((${full ? "100vw - var(--left) - var(--right)" : "var(--room)"} - ${gaps}*var(--gutter))/${across});--shape:1/${high}}`;
    for (const app of apps) large[app] = [w, w * high];
  }
  css += `.whole .p{--shape:1/${at.whole}}`;
  return { css, large };
}

/** A drawn name's proportions: how wide for its height, and what of it hangs under its letters' foot, as a part of its width. */
export function proportions(/** @type {string} */ svg) {
  const [, y, w, h] = /** @type {RegExpMatchArray} */ (svg.match(/viewBox="([^"]+)"/))[1].split(" ").map(Number);
  return { ratio: w / h, under: y ? Math.max(0, y + h) / w : 0 };
}

/** A name is drawn once in the page, on top or on its card in the rows, and every other card has that drawing once more: sent each time they were a third of the page. @param {string} svg @param {string} app */
export const drawnOnce = (svg, app) => svg.replace(/(<svg[^>]*>)([^]*)(<\/svg>)/, (_, opens, inside, ends) => `${opens}<g id="name-${app}">${inside}</g>${ends}`);
const drawnAgain = (/** @type {string} */ svg, /** @type {string} */ app) => svg.replace(/(<svg[^>]*>)[^]*(<\/svg>)/, (_, opens, ends) => `${opens}<use href="#name-${app}"/>${ends}`);

/**
 * Home's rows, of what they are made of.
 * @param {object} of
 * @param {string[]} of.ten the apps opened most, most first
 * @param {string[]} of.above those whose names are drawn on top of the page
 * @param {string} of.begins the script that writes "Go back to" (home-begins.js)
 * @param {string} of.pins Miners' three largest groups (page.js)
 * @param {(app: string) => string} of.named an app's name
 * @param {(app: string) => string} of.said its sentence with the last known figures, as HTML
 * @param {(app: string) => string} of.view its picture's name with those
 * @param {(app: string) => any[] | null} of.figures
 * @param {(app: string) => string} of.title its name as a drawing
 * @param {import("./home-pictures.mjs").Posters} of.posters
 * @param {(text: string, strong: boolean) => number} of.wide how wide a text stands at 1 px
 * @param {(what: string) => void} of.wrong
 */
export function rows({ ten, above, begins, pins, named, said, view, figures, title, posters, wide, wrong }) {
  /** An app's picture in a shape, by night and by day, one where it has one for both. (Space is black by day too: Globe's for the day ends in white.) */
  const drawn = (/** @type {string} */ app, /** @type {string} */ shape, name = view(app)) => {
    const file = (/** @type {string} */ look) => `posters/${name}-${shape}${look}${posters.has(`posters/${name}-${shape}${look}.svg`) ? ".svg" : ".webp"}`;
    return posters.has(file("-dark")) ? { night: file("-dark"), day: app === "globe" ? null : file("-light") } : { night: file(""), day: null };
  };
  /** How many lines a sentence takes; in five per cent less room, so a figure that grows a little changes nothing. */
  function lines(/** @type {string} */ text, /** @type {number} */ size, /** @type {number} */ room) {
    let count = 1, x = 0, strong = false;
    for (const part of text.split(/(<\/?b>)/)) {
      if (/^<\/?b>$/.test(part)) { strong = part === "<b>"; continue; }
      for (const [word] of part.matchAll(/[^ ]+ */g)) {
        if (x && x + wide(word.trimEnd(), strong) * size > room * 0.95) count++, (x = 0);
        x += wide(word, strong) * size;
      }
    }
    return count;
  }
  /** @typedef {{ name: number, near: number, high: number, right: number, css: string }} Foot */
  /** How a card of w by h speaks: its name in its own size, as wide as it likes up to fifteen hundredths of the card's height; its figure as large as this card lets it, beside its words where they then take two lines at most, over them where
   * the card is narrow. (Nothing is levelled between cards. Of a small card's width the figure has 22 hundredths: at 30 it was read before the name, at 20 it was too thin.)
   * @param {string} app @param {number} w @param {number} h @param {typeof WIDTHS[number]} at @returns {Foot} */
  function foot(app, w, h, at) {
    const whole = WHOLE.has(app), edge = clamp(14, 0.06 * w, 20), left = whole ? at.side : edge, column = w > 1.25 * h ? COLUMN[app] : 0, { ratio } = proportions(title(app)), text = said(app), figure = app === "rate" ? undefined : /^<b>(.*?)<\/b>/.exec(text)?.[1], rest = text.replace(/^<b>.*?<\/b>/, "");
    // (Miners' stacks fill the left of a wide card: its words stand over the open water, home.css.)
    const room = column ? column * w - left : app === "miners" && w >= 900 ? 0.36 * w - left : w - left - edge;
    const name = Math.min(room * (w > 1.25 * h ? 0.6 : 1), ratio * 0.15 * h, ratio * (w >= 900 ? 110 : 72)) / ratio, size = column ? clamp(13, room / 8.8, 17) : whole ? (w < 900 || app === "miners" ? 18 : 22) : clamp(13, 3 + 0.066 * w, 17);
    let fig = 0, beside = false, em = 0;
    if (figure) {
      // (Its unit is set at .46 of it.)
      em = figure.split(/(<small>.*?<\/small>)/).reduce((sum, part) => sum + wide(part.replace(/<.*?>/g, ""), true) * (part.startsWith("<small>") ? 0.46 : 1), 0) * 1.04;
      const large = w > 280 ? Math.min(0.16 * w, whole ? 64 : 56) : 0;
      beside = large > 0 && lines(rest, size, room - em * large - 12) <= 2;
      fig = beside ? large : Math.min((whole ? 0.3 : 0.22) * w, whole ? 72 : 60, room / em);
    }
    const words = lines(rest, size, beside ? room - em * fig - 12 : Math.min(room + 4, 430)) * size * 1.25;
    // (Each a share of the card, so it holds between two widths.)
    const share = (/** @type {number} */ v, least = 0) => `clamp(${least}px,${((v / w) * 100).toFixed(3)}cqw,${(v * 1.35).toFixed(1)}px)`;
    return {
      name, near: clamp(8, 0.054 * w, 16), right: column ? left + room : 0, high: (beside ? Math.max(fig * 1.02, words) : (fig && fig * 1.02 + 2) + words) + (app === "miners" ? 8 + 13 * 1.4 : 0),
      css: `${column ? `;--column:${(column * 100).toFixed(0)}cqw` : ""};--name-high:${share(name)};--fig:${share(fig)};--size:${share(size, 13)}${beside ? ";--as:flex" : ""}`,
    };
  }
  /** The name's right edge and how high the words stand, as home.css sets them; without a foot, its name alone. @param {string} app @param {number} w @param {number} h @param {{ side?: number, foot?: Foot }} [how] */
  function words(app, w, h, { side = 0, foot } = {}) {
    const edge = clamp(14, 0.06 * w, 20), left = side || edge, under = clamp(12, 0.055 * w, 24), { ratio, under: hangs } = proportions(title(app));
    if (!foot) { const name = Math.min(w - left - edge, ratio * 0.15 * h, ratio * 110); return { right: left + name, high: name / ratio + under }; }
    const name = app === "any-second-now" ? 0 : ratio * foot.name;
    return { right: Math.max(left + name, foot.right), high: (name && foot.name - hangs * name + foot.near) + foot.high + under };
  }
  /**
   * Which of an app's pictures, how large and where, in a card of w by h: all that must be seen stands clear of the name, over it or to its right, never cut at a side, as large as that allows, and of two that do it alike the
   * lighter file; the picture always covers the whole width. Under the picture, and over it (`sky`: that much at least, px), its ground goes on in its own colour.
   * @param {string} app @param {number} w @param {number} h @param {{ side?: number, foot?: Foot, only?: Shape, sky?: number }} how
   */
  function lay(app, w, h, { side, foot, only, sky = 0 }) {
    let best = { cost: Infinity, shape: /** @type {Shape} */ ("tall"), x: 0, y: 0, wide: 0, high: 0, out: 0, veil: 1 };
    const { right, high } = words(app, w, h, { side, foot });
    for (const [key, [x0, y0, x1, y1]] of Object.entries(POSTERS[app].see)) {
      const shape = /** @type {Shape} */ (key), file = drawn(app, shape).night;
      if (only ? shape !== only : posters.of(file).small) continue; // (one that is there small alone is for "Go back to")
      const { width: W, height: H, bytes } = posters.of(file);
      for (const [beside, fx, fy] of [[false, 0, h - high - GAP], [true, right + GAP, h - 8]].map((it) => /** @type {[boolean, number, number]} */ (it))) {
        if (w - fx < 0.3 * w) continue;
        const air = 0.035 * w, left = fx + (x0 > 0 || fx ? air : 0), end = w - (x1 < 1 ? air : 0), top = sky || (y0 > 0 ? air : 0);
        // (Hourglass, a thin thing in much air, may leave its card's sides to its ground; Calendar's wide sheet keeps a rim at its right.)
        const fits = Math.min((end - left) / ((x1 - x0) * W), (fy - top) / ((y1 - y0) * H)), least = (w / W) * (app === "hourglass" ? 0.72 : 1), s = Math.max(least, Math.min(fits, Math.max(least, (h - sky) / H)));
        const middle = (left + end) / 2 - ((x0 + x1) / 2) * W * s, x = W * s < w ? middle : clamp(w - W * s - (app === "calendar" && shape === "wide" ? air : 0), middle, 0);
        let y = Math.min((top + fy) / 2 - ((y0 + y1) / 2) * H * s, top - y0 * H * s + 0.5 * Math.max(0, fy - top - (y1 - y0) * H * s));
        y = Math.max(clamp(Math.min(top - y0 * H * s, sky), y, sky), Math.min(h - H * s, fy - y1 * H * s, sky));
        const out = Math.max(0, left - (x + x0 * W * s)) + Math.max(0, x + x1 * W * s - end) + Math.max(0, top - (y + y0 * H * s)) * 0.5 + Math.max(0, y + y1 * H * s - fy);
        const empty = Math.max(0, h - high - (y + H * s)) + Math.max(0, h - (y + H * s)) * 0.15;
        const cost = (8 * Math.max(0, out - 1)) / Math.min(w, h) + bytes / 3e5 + (1 - Math.min(1, s / fits)) + (2 * empty) / h - (0.25 * (x1 - x0) * (y1 - y0) * W * H * s * s) / (w * h);
        if (cost < best.cost) best = { cost, shape, x, y, wide: W * s, high: H * s, out, veil: beside ? (right + 3 * GAP) / w : 1 };
      }
    }
    return best;
  }
  /** A picture's own ground where it ends, or begins: taken toward black until white words read on it (5 to 1), or toward white under dark ones (8 to 1). @param {number[]} colour @param {number} ink how light the words are */
  function ground(colour, ink) {
    const [to, least] = ink < 0.5 ? [255, 8] : [0, 5];
    while ((Math.max(ink, light(colour)) + 0.05) / (Math.min(ink, light(colour)) + 0.05) < least) colour = colour.map((v) => v + (to - v) * 0.05);
    return colour;
  }
  const hex = (/** @type {number[]} */ colour) => "#" + colour.map((v) => Math.round(v).toString(16).padStart(2, "0")).join("");
  /** (Under a white name Lost's by night, and Gain and loss', made a fog of their foot: half as light, and the moon's dust, under a thin name, a quarter.) @type {Record<string, number>} */
  const DEEPER = { lost: 0.42, "gain-loss": 0.24 };
  /** Where a card's picture lies, as CSS (home.css takes it from there), which shape it is and how wide (px). @param {string} app @param {number} w @param {number} h @param {{ side?: number, foot?: Foot, only?: Shape, sky?: number }} [how] */
  function placed(app, w, h, how = {}) {
    let { shape, x, y, wide: W, high: H, out, veil } = lay(app, w, h, { ...how, only: how.only ?? POSTERS[app].only });
    const { night, day } = drawn(app, shape), { ink } = POSTERS[app], dark = ink === "mud" ? MUD : ink === "pale" ? BLACK : null;
    const pair = (/** @type {"foot" | "top"} */ end) => {
      const [a, b] = [[day ?? night, dark ?? (ink === "day" ? BLACK : 1)], [night, dark ?? 1]].map((it) => { const [file, ink] = /** @type {[string, number]} */ (it), own = ground(posters.of(file)[end], ink); return hex(ink > 0.5 && DEEPER[app] ? own.map((v) => Math.floor(Math.round(v) * DEEPER[app])) : own); });
      return a === b ? a : `light-dark(${a},${b})`;
    };
    let foot = pair("foot"), sky = pair("top"), sun = "";
    if (app === "any-second-now") {
      // (In a card that lies, the sun in its middle, as large as the card allows.)
      if (w > 1.25 * h) (W = (0.34 * h) / 0.149), (H = (W * 9) / 16), (x = 0.5 * w - 0.72 * W), (y = 0.48 * h - 0.385 * H), (out = 0), (foot = sky = "#08070b");
      const [cx, cy, r] = /** @type {[number, number, number]} */ (SUN[shape]);
      sun = `;--sx:${f4((x + cx * W) / w)};--sy:${f4((y + cy * H) / h)};--sw:${f4((1.42 * r * W) / w)}`;
    }
    // (The Earth to the right of its name: space goes on.)
    if (app === "globe" && shape === "wide") { const [x0, , x1] = /** @type {Box} */ (POSTERS.globe.see.wide); (x = Math.min(Math.max(x, words(app, w, h, how).right + GAP - x0 * W), w - 8 - x1 * W)), (out = 0); }
    if (!how.side && !how.sky && out > CUT * Math.min(w, h)) wrong(`${app}'s picture in a card of ${Math.round(w)} by ${Math.round(h)}: ${Math.round(out)} px of what must be seen (home-rows.mjs, POSTERS) are cut or under its name`);
    const css = `--x:${f4(x / w)};--y:${f4(y / h)};--w:${f4(W / w)};--h:${f4(H / h)};--foot:${foot};--sky:${sky}${y + H < h - 1 ? ";--to:15%" : ""}${y > 1 ? ";--from:12%" : ""}${x > 1 ? ";--start:10%" : ""}${x + W < w - 1 ? `;--end:${app === "calendar" ? 3 : 14}%` : ""}${veil < 1 ? `;--veil:${veil.toFixed(3)}` : ""}${sun}`;
    return { css, shape, part: W, lies: { x: x / w, y: y / h, w: W / w, h: H / h } };
  }
  /** Which of its places the flag stands at, by the cut that stands (flag.js). */
  const flagged = (/** @type {string} */ shape) => `--at-x:var(--${shape}-x);--at-y:var(--${shape}-y);--unit:var(--${shape}-unit)`;

  /** Each app's shape at each width, and how much of the page that picture takes. @type {Record<string, { shape: Shape, part: number }[]>} */
  const stands = Object.fromEntries(APPS.map((app) => [app, []]));
  let css = "";
  for (const at of WIDTHS) {
    const { css: own, large } = sized(at);
    css += `@media${at.media}{${own}`;
    for (const app of APPS) {
      // (Over the whole width its words begin at the page's side.)
      const how = foot(app, ...large[app], at), { css: lies, shape, part } = placed(app, ...large[app], { side: WHOLE.has(app) ? at.side : 0, foot: how });
      stands[app].push({ shape, part: part / at.room });
      css += `.row .${app}{${lies}${how.css}}${app === "trail" ? `.row .trail .flag{${flagged(shape)}}` : ""}`;
    }
    css += "}";
  }
  // Small, two to three at any width: those to go back to (home-begins.js), and the ten.
  const SMALL = /** @type {[number, number, { only: Shape }]} */ ([130, 195, { only: "tall" }]), few = ".row:is(.small-again,.ten)";
  css += `.small-again{--poster:max(112px,min((var(--room) - 40px)/3.3,150px));--shape:2/3}${APPS.map((app) => `${few} .${app}{--veil:1;${placed(app, ...SMALL).css}}`).join("")}${few} .trail .flag{${flagged("tall")}}`;
  const numbers = ten.map((app, i) => {
    if (!NUMBERS[app]) throw new Error(`scripts/home-top.json: ${app} has no place for its number (NUMBERS, scripts/home-rows.mjs)`);
    const { at, sky, ink = ["#ffffff"] } = NUMBERS[app], [w, h, how] = SMALL, { css: lies, lies: place } = placed(app, w, h, { ...how, sky }), { night, day } = drawn(app, "tall"), begins = (/** @type {string} */ file) => hex(posters.of(file).top);
    // (Over it its picture goes on in the very colour it begins with: no words stand there.)
    css += `.row.ten .${app}{${lies};--sky:${day ? `light-dark(${begins(day)},${begins(night)})` : begins(night)};--nx:${at[0]}cqw;--ny:${at[1]}cqh;--nh:${at[2]}cqh}`;
    return posters.numbers(app, i + 1, { place, at, ink });
  });

  /** @param {string} app */
  function card(app) {
    const { views } = POSTERS[app], its = stands[app], shapes = its.map(({ shape }) => shape), count = (/** @type {Shape} */ shape) => shapes.filter((one) => one === shape).length;
    const most = shapes.reduce((a, b) => (count(b) > count(a) ? b : a)), kinds = [...new Set(shapes)].sort((a, b) => Number(a === most) - Number(b === most)), sizes = its.map(({ part }, i) => `${WIDTHS[i].media} ${(part * 100).toFixed(0)}vw`).join(", "), LIGHT = "(prefers-color-scheme:light)";
    // (The commonest shape comes last: its picture for day names no width, and a browser takes the first that fits.)
    const sources = kinds.flatMap((shape) => {
      const { night, day } = drawn(app, shape), its = WIDTHS.filter((_, i) => shapes[i] === shape).map(({ media }) => media), media = its.join(" or "), where = shape === most ? "" : its.length > 1 ? `(${media}) and ` : `${media} and `;
      return [...(day ? [[where + LIGHT, day]] : []), ...(shape === most ? [] : [[media, night]])].map(([media, file]) => `<source media="${media}" srcset="${posters.srcset(file)}" sizes="${sizes}">`);
    }).join("");
    const { night, day } = drawn(app, most), img = `<img loading="lazy" srcset="${posters.srcset(night)}" sizes="${sizes}" alt="" draggable="false">`;
    // (Where it has several, the page only changes the name in these: each is cut as this one, and has the same small copies.)
    for (const name of views ?? []) for (const shape of new Set([...kinds, /** @type {Shape} */ ("tall")])) {
      const [here, there] = [drawn(app, shape), drawn(app, shape, name)].map(({ night }) => posters.of(night));
      if (here.width !== there.width || here.height !== there.height) wrong(`${app}: posters/${name}-${shape} isn't as large as ${view(app)}'s, which it stands in for`);
      posters.srcset(drawn(app, shape, name).night);
    }
    const tiny = [night, day].map((file) => file && posters.of(file).tiny);
    return `${link(app)}${tiny[0] ? `<i class="t" style="--t:url(${tiny[0]})${tiny[1] ? `;--tl:url(${tiny[1]})` : ""}"></i>` : ""}${sources ? `<picture>${sources}${img}</picture>` : img}${over(app)}`
      + `${signed(app, above.includes(app) ? drawnAgain : drawnOnce, `<span class="n" data-line="${app}">${said(app)}</span>${app === "miners" ? `<span class="pins" data-drawn="miners">${pins}</span>` : ""}`)}</a>`;
  }
  /** The link a card is. @param {string} app */
  function link(app) {
    const { ink, views, lies } = POSTERS[app];
    return `<a class="p ${app}${ink ? ` ${ink}` : ""}" href="/${app}/"${lies ? ` data-lies="${app}"` : ""} data-opens="${app}" data-app="${app}"${views ? ` data-view="${view(app)}" data-views="${views.join(" ")}"` : ""}>`;
  }
  /** An app's name, drawn once or once more, and its words under it. (Any second now's stands in its picture.) @param {string} app @param {(svg: string, app: string) => string} way @param {string} [says] @param {string} [rank] */
  function signed(app, way, says = "", rank = "") {
    const { ratio, under } = proportions(title(app)), sun = app === "any-second-now", name = way(sun ? title("any-second-now-card") : title(app).replace("<svg", `<svg style="--r:${ratio.toFixed(3)};--under:${f4(under)}"`), app);
    return `${sun ? name : ""}<h3 class="sr">${rank}${named(app)}</h3><span class="w">${sun ? "" : name}${says}</span>`;
  }
  /** An app's upright picture and its name alone, small. @param {string} app @param {(file: string) => string} address of its picture @param {number} [n] its place among the ten, with that number in the picture */
  function small(app, address, n) {
    const { night, day } = drawn(app, "tall"), img = `<img loading="lazy" src="${address(night)}" alt="" draggable="false">`;
    const rank = n ? `<i class="rank" aria-hidden="true">${numbers[n - 1].map((src) => `<img loading="lazy" src="${src}" alt="" draggable="false">`).join("")}</i>` : "";
    return `<li>${link(app)}${day ? `<picture><source media="(prefers-color-scheme:light)" srcset="${address(day)}">${img}</picture>` : img}${over(app)}${rank}${signed(app, drawnAgain, "", n ? `${n}. ` : "")}</a></li>`;
  }
  /** What stands on an app's picture by its figure, large or small. @param {string} app */
  const over = (app) => (app === "rate" ? board(said(app)) : app === "trail" ? flag : "");
  /** Trail's flag, on the hill of today's price. */
  const flag = `<i class="flag" data-drawn="trail" style="${figures("trail")?.at(-1)}">${FLAG}</i>`;
  /** Rate's flaps at the caption's figure; board.js keeps them at what the caption says. */
  const board = (/** @type {string} */ caption) => { const figure = /<b>(.+?)<\/b>/.exec(caption)?.[1] ?? ""; return `<span class="board" data-n="${figure.length}">${[...figure.slice(-3)].map((d) => `<i style="--d:${d}"></i>`).join("")}</span>`; };
  // "Go back to", which only the visitor's browser can write, is written as the page is read, before that part of it is painted: every app's small card is there, in a template (so nothing of it is asked for before).
  const again = `<div id="again"></div><template id="small">${APPS.map((app) => small(app, posters.small)).join("")}</template><script>${begins}</script>`;
  // (Where they are opened most stands in its name: so it's true on anybody's own server too.)
  const most = `  <section class="row ten" id="ten"><h2>Most opened on bitview.space</h2><ul>${ten.map((app, i) => small(app, posters.light, i + 1)).join("")}</ul></section>`;
  const all = ROWS.map(({ id, name, kind, apps }) => {
    const [first, ...rest] = apps, items = kind === "pairs" ? [[rest[0]], ...Array.from({ length: Math.ceil((rest.length - 1) / 2) }, (_, i) => rest.slice(2 * i + 1, 2 * i + 3))] : (kind === "two" ? rest : apps).map((app) => [app]);
    return `  <section class="row ${kind}" id="${id}"><h2>${name ?? `<span data-line="price">${said("price")}</span>`}</h2>${WHOLE.has(first) ? `<div class="whole">${card(first)}</div>` : ""}<ul>${items.map((its) => `<li>${its.map(card).join("")}</li>`).join("")}</ul></section>`;
  });
  return { css, html: [again, most, ...all].join("\n") };
}
