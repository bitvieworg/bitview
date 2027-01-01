// @ts-check
// Home's rows as home.mjs writes them into index.html: which apps stand in which row, how large, and, at each width of the page, where every app's picture lies in its card, so that all that
// must be seen of it stands clear of the name. The look is assets/home/home.css's; the sentences are lines.js's; what a picture measures is home-pictures.mjs's.
import { FLAG } from "../website/assets/home/flag.js";

/** @typedef {[left: number, top: number, right: number, bottom: number]} Box parts of a picture's width and height */
/** @typedef {"tall" | "square" | "broad" | "wide"} Shape */
/** @typedef {{ came: string, made: string, see: Partial<Record<Shape, Box>>, ink?: "day" | "pale" | "mud", views?: string[], only?: Shape, room?: string[], lies?: boolean, news?: { see?: Partial<Record<Shape, Box>>, least?: number, over?: "name" | "figure" | "words" | "nothing" } }} Poster
 * `came`: when its page first came, under whatever name or address (its first commit, to the minute, UTC): the ten that came last stand in "New on Bitview" by it. A new look changes nothing here, and home.mjs holds it against the history.
 * `made`: where its picture comes from: `page`, its page's own look, or else why it was made apart, in a short sentence. home.mjs fails on an app without it, but can't see that a page has changed since: only a picture its page's own code draws (scripts/pictures/) follows it.
 * `see`: what must be seen of its picture (of Soon's all of its sun: `shines`), for each shape it is drawn in (`posters/NAME-SHAPE.webp`, or `-dark` and `-light` of it; a drawing is an `.svg`). `ink`, the words on it: white, but `day` black by day,
 * `pale` always black, `mud` Bottoms' own. `views`: it has a picture for each of several answers (page.js's `called`), the first until one is known.
 * `only`: the one shape its card takes. `room`: its line has no figure on the first days of a year, and the card is laid out for this one, as the live one comes by itself. `lies`: the page behind it begins with this very picture, and home.css says where it lies there (`.NAME-lies`).
 * `news`: for its lying card in "New on Bitview". `see`: what must be seen there, where that is another picture (the wide one of the big place). `least`: how much of the card's width the picture must cover at least, where it stands on one colour, which goes on.
 * `over`: the highest of its words that the picture stands over, where the nearest fit isn't the best: `name` (and so all of them), `figure`, `words` under that, or `nothing`: it stands beside them all, down to the card's foot, and they keep to HALF. */

const REMAKE = "to be remade from its page";
/** The scenes with a sentence of their own were chosen on 27 December 2026, and stay. @type {Record<string, Poster>} */
export const POSTERS = {
  growth: { came: "2026-12-01T17:44Z", made: "a ball bouncing up a staircase, for lows that keep rising", see: { tall: [0.02, 0.07, 0.96, 0.79], broad: [0.17, 0.08, 0.9, 0.74] } },
  midlines: { came: "2026-11-29T20:03Z", made: "a car's lights weaving along a night road, for a price that strays to either side of a middle line", see: { tall: [0.2, 0.07, 0.6, 0.63] } },
  never: { came: "2026-11-28T23:04Z", made: "a sphere over the water, for a price above a line it never closed below", see: { tall: [0.16, 0.07, 0.84, 0.6] }, views: ["never", "sunk"] },
  bottoms: { came: "2026-11-27T01:07Z", made: "plumb bobs hung just over the ground, for price lines that came close to a crash's low", see: { tall: [0.26, 0.22, 0.8, 0.65] }, ink: "mud" },
  pendulum: { came: "2026-10-29T10:41Z", made: "a ball on a cord drawing in sand, for a mood that swings between fear and hope", see: { tall: [0.08, 0, 0.9, 0.63], broad: [0.21, 0, 0.82, 0.76] }, ink: "pale" },
  bedrock: { came: "2026-10-02T19:42Z", made: "page", see: { tall: [0.02, 0.14, 0.82, 0.45] } },
  explorer: { came: "2026-11-04T20:41Z", made: REMAKE, see: { tall: [0.15, 0.2, 0.7, 0.52] } },
  // (Its stones, the orange one among them, down to the fine gravel: the open water over them may go. Not its wide one in its own row: that is 126 KB.)
  tide: { came: "2026-12-25T20:57Z", made: "page", see: { tall: [0.28, 0.33, 0.65, 0.6] }, ink: "day", news: { see: { wide: [0.1, 0.24, 0.85, 0.56] } } },
  size: { came: "2026-12-24T10:10Z", made: REMAKE, see: { tall: [0.03, 0, 0.95, 0.71], square: [0.28, 0, 0.71, 0.5] }, ink: "day" },
  rate: { came: "2026-12-01T20:37Z", made: REMAKE, see: { tall: [0.037, 0.055, 0.962, 0.457] } },
  stack: { came: "2026-10-23T16:11Z", made: "a stack of pancakes, for savings that pile up week by week", see: { tall: [0.03, 0.13, 0.97, 0.68], square: [0.19, 0.04, 0.81, 0.6], broad: [0.44, 0.19, 0.93, 0.82] } },
  oracle: { came: "2026-10-24T20:21Z", made: REMAKE, see: { tall: [0.13, 0.06, 0.88, 0.71], square: [0.25, 0.04, 0.74, 0.66] } },
  miners: { came: "2026-11-10T13:34Z", made: "a harbor of containers, for the blocks found, the next one still on the crane", see: { tall: [0, 0.02, 0.95, 0.7], broad: [0.06, 0.03, 0.83, 0.57] } },
  soon: { came: "2026-12-24T14:22Z", made: "page", see: {}, ink: "day", lies: true, news: { over: "nothing" } },
  globe: { came: "2026-10-02T19:42Z", made: "page", see: { tall: [0.15, 0, 0.95, 0.7], wide: [0.24, 0.02, 0.92, 0.86] }, views: ["globe-china", "globe-america", "globe"] },
  satoshi: { came: "2026-12-24T15:36Z", made: "page", see: { tall: [0.22, 0.07, 0.75, 0.54], wide: [0.56, 0.05, 0.84, 0.7] }, ink: "day" },
  settled: { came: "2026-12-27T13:24Z", made: "page", see: { tall: [0.09, 0.07, 0.975, 0.565] }, ink: "day", news: { see: { wide: [0.51, 0.17, 0.87, 0.69] } } },
  hourglass: { came: "2026-12-24T10:50Z", made: "page", see: { tall: [0.326, 0.065, 0.674, 0.651] }, ink: "day", lies: true, news: { see: { wide: [0.57, 0.14, 0.75, 0.87] }, over: "figure" } },
  calendar: { came: "2026-09-25T07:36Z", made: REMAKE, see: { tall: [0.05, 0.02, 0.95, 0.735], wide: [0.49, 0.04, 0.965, 0.92] } },
  oops: { came: "2026-12-24T17:51Z", made: "page", see: { tall: [0.15, 0, 0.97, 0.59] }, ink: "day", news: { see: { wide: [0.42, 0, 0.89, 0.83] }, least: 0.7 } },
  lost: { came: "2026-12-25T16:59Z", made: "page", see: { tall: [0.06, 0.06, 0.94, 0.64] }, ink: "day", news: { see: { wide: [0.45, 0.2, 0.8, 0.76] } } },
  // (The field runs the whole width; over it the picture is black.)
  patina: { came: "2026-12-25T14:29Z", made: "page", see: { tall: [0.3, 0.1, 0.7, 0.7], wide: [0, 0.2, 1, 0.8] }, ink: "day", news: { see: { wide: [0.5, 0.42, 0.87, 0.76] }, over: "name" } },
  exposed: { came: "2026-12-05T00:25Z", made: "an iceberg, its part above the water for the bitcoin that could be stolen", see: { tall: [0.12, 0.12, 0.9, 0.775], square: [0.27, 0.118, 0.75, 0.708], broad: [0.53, 0.26, 0.87, 0.88] } },
  trail: { came: "2026-09-24T08:47Z", made: REMAKE, see: { tall: [0.02, 0.02, 0.98, 0.76], broad: [0.14, 0.04, 0.9, 0.76] } },
  distribution: { came: "2026-12-25T18:40Z", made: "by day its page's; by night to be remade from it", see: { tall: [0.05, 0.07, 1, 0.66], square: [0.05, 0.05, 1, 0.56], broad: [0.05, 0.07, 1, 0.6] }, ink: "day", news: { see: { tall: [0.03, 0.07, 0.55, 0.645] }, least: 0.4, over: "nothing" } },
  "gain-loss": { came: "2026-12-24T18:11Z", made: "a hill and a pit on the Moon, for what the coins moved in a day had gained and lost", see: { tall: [0.22, 0.01, 0.98, 0.72], broad: [0.29, 0.09, 0.83, 0.63] }, views: ["loss", "loss-far", "even", "gain", "gain-far"], news: { see: { broad: [0.45, 0.37, 0.84, 0.64] } } },
  // (The tray that fills its card best.)
  vintages: { room: ["0.1"], came: "2026-12-23T19:45Z", made: "page", see: { tall: [0.02, 0.05, 0.98, 0.7], square: [0.1, 0.07, 0.91, 0.76] }, ink: "day", only: "square" },
  studio: { came: "2026-10-02T19:42Z", made: "a mixing desk, for putting any two numbers together on one chart", see: { tall: [0, 0, 1, 0.5], broad: [0.02, 0.2, 1, 0.66] } },
  catalog: { came: "2026-09-24T08:47Z", made: REMAKE, see: { tall: [0.02, 0, 1, 0.68], broad: [0.44, 0.07, 0.98, 0.51] }, ink: "pale" },
  blog: { came: "2026-12-12T18:05Z", made: "a row of pencils of unlike heights, for a number as it was from day to day", see: { tall: [0.03, 0.1, 0.97, 0.57], broad: [0.51, 0.07, 0.975, 0.71] }, ink: "pale" },
};
/** Soon's sun in its pictures, which the page's own code draws there (scripts/pictures/): its middle, in parts of the picture's width and height, how far its light reaches, in parts of the width, and how much of that its disc takes. The minutes stand in the disc.
 * (On its page the disc takes .36, and more where larger letters need the room, as they do here.) @type {Record<"tall" | "wide", [x: number, y: number, radius: number, disc: number]>} */
export const SUN = { tall: [0.5, 0.385, 0.53, 0.46], wide: [0.715, 0.47, 0.2775, 0.46] };

/** The same for CSS, as Trail's flag has it (flag.js): `unit`, of which .685 is as wide as all of the sun. */
export const SUNS = Object.entries(SUN).map(([shape, [x, y, r]]) => `--${shape}-x:${x};--${shape}-y:${y};--${shape}-unit:${((2 * r) / 0.685).toFixed(4)}`).join(";");
/** How large the disc must be for "min since the last block" in letters of 12 points (its radius, px); in a smaller one it says "8 min". */
const WORDY = 41;
/** Its rays, as many as there are minutes, and those in its disc (home.css, page.js). */
export const MINUTES = `<i class="rays" style="${SUNS}"></i><p class="disc" data-drawn="soon" style="--part: ${SUN.tall[3]}; ${SUNS}"></p>`;

/** Where a number stands in its app's tall picture, should it be among the ten (home-top.json), in hundredths of the card: from the left, from the top, and how high; `sky`: how much of its own the picture gets over it, in points of a card 195 high; `least`: how much of the card's width the picture must cover at least, where it needn't cover it all: it stands at the card's right then, about as far in as a name does, and its ground goes on round it. `ink`: by night, and by day,
 * where white can't be read. What is in front of it there is cut from it (home-pictures.mjs). @type {Record<string, { at: [left: number, top: number, high: number], sky: number, least?: number, ink?: string[] }>} */
const NUMBERS = {
  studio: { at: [8, 5, 43], sky: 42 },
  exposed: { at: [5, 5, 41], sky: 36 },
  bedrock: { at: [7, 5, 44], sky: 30 },
  trail: { at: [47, 6, 46], sky: 0, ink: ["#ffffff", "#0c4a4e"] },
  pendulum: { at: [7, 6, 44], sky: 22, ink: ["#171310"] },
  bottoms: { at: [7, 5, 44], sky: 0 },
  explorer: { at: [8, 5, 37], sky: 94 },
  growth: { at: [6, 5, 43], sky: 10 },
  catalog: { at: [7, 5, 40], sky: 57, least: 0.6, ink: ["#171310"] },
  oracle: { at: [6, 4.5, 40], sky: 60 },
  miners: { at: [6, 5, 35], sky: 44 },
};

/** @typedef {"tall" | "small" | "two" | "large" | "pairs" | "wide"} Kind `two` and `pairs`: the first app over the page's whole width, the others under it, in `pairs` the next one large, then two by two */
/** The rows, top to bottom. `name` left out: lines.js says it, with a figure (`price`). @type {{ id: string, name?: string, kind: Kind, apps: string[] }[]} */
export const ROWS = [
  { id: "mining", name: "Who makes new bitcoin, and when", kind: "two", apps: ["miners", "soon", "globe"] },
  { id: "value", kind: "tall", apps: ["growth", "midlines", "never", "bottoms", "pendulum", "bedrock"] },
  { id: "data", name: "Dig into the data", kind: "wide", apps: ["studio", "catalog", "blog"] },
  { id: "answers", name: "Quick answers", kind: "small", apps: ["explorer", "tide", "size", "rate", "stack", "oracle"] },
  { id: "coins", name: "Who holds, who spends", kind: "pairs", apps: ["gain-loss", "lost", "exposed", "patina", "distribution", "trail"] },
  { id: "history", name: "Since 2009", kind: "large", apps: ["settled", "satoshi", "hourglass", "calendar", "oops", "vintages"] },
];
/** Those over the page's whole width. */
const WHOLE = new Set(ROWS.filter(({ kind }) => kind === "two" || kind === "pairs").map(({ apps }) => apps[0]));
export const APPS = ROWS.flatMap(({ apps }) => apps);
/** "New on Bitview": the ten that came last, newest first. (One without its day is home.mjs's to name.) */
export const LATEST = APPS.toSorted((a, b) => (POSTERS[b].came ?? "").localeCompare(POSTERS[a].came ?? "")).slice(0, 10);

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
const COLUMN = { globe: 0.31, soon: 0.42 };
/** In "New on Bitview" a figure's part of its card's width, and that of words beside a picture that stands to its foot. */
const FIG = 0.13, HALF = 0.58;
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
  /** How large a card is in a row of one kind: as many as fill the room to its other side, or some more, the last cut by the screen's edge. @param {"tall" | "small" | "two" | "large" | "wide"} kind */
  const cards = (kind) => { const [across, high] = at[kind], full = Number.isInteger(across), gaps = Math.ceil(across) - 1, w = (room - (full ? side : 0) - gaps * gap) / across; return { across, high, full, gaps, size: /** @type {[number, number]} */ ([w, w * high]) }; };
  for (const { kind, apps: [...apps] } of ROWS) {
    if (WHOLE.has(apps[0])) large[/** @type {string} */ (apps.shift())] = [page, page * at.whole];
    if (kind === "pairs") {
      const [first, rest, high] = at.pairs, wide = at === WIDTHS.at(-1), inner = room - (wide ? side : 0), w = inner * first, sw = inner * rest, sh = (w * high - gap) / 2, whole = wide ? "(100vw - var(--left) - var(--right))" : "var(--room)";
      css += `.pairs{--hi:${high};--poster:calc(${whole}*${first});--stack:calc(${whole}*${rest})}.pairs li:first-child{--shape:1/${high}}.pairs li:not(:first-child){--shape:${sw.toFixed(1)}/${sh.toFixed(1)}}`;
      for (const app of apps) large[app] = app === apps[0] ? [w, w * high] : [sw, sh];
      continue;
    }
    const { across, high, full, gaps, size } = cards(kind);
    css += `.${kind}{--poster:calc((${full ? "100vw - var(--left) - var(--right)" : "var(--room)"} - ${gaps}*var(--gutter))/${across});--shape:1/${high}}`;
    for (const app of apps) large[app] = size;
  }
  css += `.whole .p{--shape:1/${at.whole}}`;
  return { css, large, fresh: cards("wide").size };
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
 * @param {(app: string) => string} of.written what the page is written with of that (`today` in lines.js)
 * @param {(app: string) => string} of.view its picture's name with those
 * @param {(app: string) => any[] | null} of.figures
 * @param {(app: string) => string} of.title its name as a drawing
 * @param {import("./home-pictures.mjs").Posters} of.posters
 * @param {(text: string, strong: boolean) => number} of.wide how wide a text stands at 1 px
 * @param {(what: string) => void} of.wrong
 */
export function rows({ ten, above, begins, pins, named, said, written, view, figures, title, posters, wide, wrong }) {
  /** An app's picture in a shape, by night and by day, one where it has one for both. (Space is black by day too: Globe's for the day ends in white.) */
  const drawn = (/** @type {string} */ app, /** @type {string} */ shape, name = view(app)) => {
    const file = (/** @type {string} */ look) => posters.file(`${name}-${shape}${look}`);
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
  /** How wide a figure stands at 1 px: its unit is set at .46 of it. */
  const across = (/** @type {string} */ figure) => figure.split(/(<small>.*?<\/small>)/).reduce((sum, part) => sum + wide(part.replace(/<.*?>/g, ""), true) * (part.startsWith("<small>") ? 0.46 : 1), 0) * 1.04;
  /** @typedef {{ name: number, near: number, high: number, right: number, beside?: Record<string, [left: number, foot: number]>, css: string }} Foot `beside`: where the picture may stand right of its words, by the highest it then stands over (`over` in POSTERS), from which side and down to where; else right of them all */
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
      em = across(figure);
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
  /** How a card of "New on Bitview" speaks: its name, under it its figure, as large in all ten, and under that what it is. Its picture stands over all of them, or right of the name and over the figure, or right of both and over the words, or, where it is set so (`over`), right of all.
   * @param {string} app @param {number} w @param {number} h @returns {Foot} */
  function fresh(app, w, h) {
    const edge = clamp(14, 0.06 * w, 20), under = clamp(12, 0.055 * w, 24), { over } = POSTERS[app].news ?? {}, half = over === "nothing", room = (half ? HALF * w : w - edge) - edge, { ratio } = proportions(title(app)), [, figure = "", rest] = /** @type {RegExpExecArray} */ (/^(?:<b>(.*?)<\/b>)? ?(.*)$/.exec(said(app)));
    const name = Math.min(0.13 * h, (0.6 * (w - 2 * edge)) / ratio), fig = FIG * w, size = clamp(13, 0.048 * w, 17), words = lines(rest, size, room) * size * 1.25, high = (figure ? fig * 1.02 + 2 : 0) + words, long = across(figure) * fig;
    if (long > room) wrong(`${app}'s figure (${figure}) is wider than its card in "New on Bitview" (home-rows.mjs, FIG)`);
    const share = (/** @type {number} */ v) => `${((v / w) * 100).toFixed(3)}cqw`, right = edge + ratio * name;
    return { name, near: clamp(8, 0.054 * w, 16), high, right: 0, beside: { figure: [right, h - under - high], words: [Math.max(right, edge + long), h - under - words], ...(half && { nothing: [HALF * w - 2 * GAP, h] }) }, css: `;--name-high:${share(name)};--fig:${share(fig)};--size:clamp(13px,4.8cqw,17px)${half ? `;--column:${(HALF * 100).toFixed(0)}cqw` : ""}` };
  }
  /** The name's right edge and how high the words stand, as home.css sets them; without a foot, its name alone. @param {string} app @param {number} w @param {number} h @param {{ side?: number, foot?: Foot }} [how] */
  function words(app, w, h, { side = 0, foot } = {}) {
    const edge = clamp(14, 0.06 * w, 20), left = side || edge, under = clamp(12, 0.055 * w, 24), { ratio, under: hangs } = proportions(title(app));
    if (!foot) { const name = Math.min(w - left - edge, ratio * 0.15 * h, ratio * 110); return { right: left + name, high: name / ratio + under }; }
    const name = ratio * foot.name;
    return { right: Math.max(left + name, foot.right), high: foot.name - hangs * name + foot.near + foot.high + under };
  }
  /**
   * Which of an app's pictures, how large and where, in a card of w by h: all that must be seen stands clear of the name, over it or to its right, never cut at a side, as large as that allows, and of two that do it alike the
   * lighter file; the picture covers the whole width or, where `news` or its number has a `least`, at least that part of it. Under the picture, and over it (`sky`: that much at least, px), its ground goes on in its own colour.
   * @param {string} app @param {number} w @param {number} h @param {{ side?: number, foot?: Foot, only?: Shape, sky?: number, least?: number }} how
   */
  function lay(app, w, h, { side, foot, only, sky = 0, least: covers }) {
    const news = foot?.beside && POSTERS[app].news, loose = news ? news.least : covers;
    let best = { cost: Infinity, shape: /** @type {Shape} */ ("tall"), x: 0, y: 0, wide: 0, high: 0, out: 0, veil: 1 };
    const { right, high } = words(app, w, h, { side, foot });
    for (const [key, [x0, y0, x1, y1]] of Object.entries(news?.see ?? POSTERS[app].see)) {
      const shape = /** @type {Shape} */ (key), file = drawn(app, shape).night;
      if (only ? shape !== only : posters.of(file).small) continue; // (one that is there small alone is for "Go back to")
      const { width: W, height: H, bytes } = posters.of(file);
      for (const [over, [fx, fy]] of Object.entries({ name: [0, h - high - GAP], ...Object.fromEntries(Object.entries(foot?.beside ?? { nothing: [right, h - 8] }).map(([over, [x, y]]) => [over, [x + GAP, y]])) })) {
        if (over !== (news?.over ?? over)) continue;
        if (w - fx < 0.3 * w) continue;
        const air = 0.035 * w, left = fx + (x0 > 0 || fx ? air : 0), end = w - (x1 < 1 ? air : 0), top = sky || (y0 > 0 ? air : 0);
        // (Calendar's wide sheet keeps a rim at its right.)
        const fits = Math.min((end - left) / ((x1 - x0) * W), (fy - top) / ((y1 - y0) * H)), least = (w / W) * (loose ?? 1), s = Math.max(least, Math.min(fits, foot?.beside && fx ? fits : Math.max(least, (h - sky) / H)));
        const middle = (left + end) / 2 - ((x0 + x1) / 2) * W * s, x = W * s < w || loose ? middle : clamp(w - W * s - (app === "calendar" && shape === "wide" ? air : 0), middle, 0);
        let y = Math.min((top + fy) / 2 - ((y0 + y1) / 2) * H * s, top - y0 * H * s + 0.5 * Math.max(0, fy - top - (y1 - y0) * H * s));
        y = Math.max(clamp(Math.min(top - y0 * H * s, sky), y, sky), Math.min(h - H * s, fy - y1 * H * s, sky));
        const out = Math.max(0, left - (x + x0 * W * s)) + Math.max(0, x + x1 * W * s - end) + Math.max(0, top - (y + y0 * H * s)) * 0.5 + Math.max(0, y + y1 * H * s - fy);
        const empty = Math.max(0, h - high - (y + H * s)) + Math.max(0, h - (y + H * s)) * 0.15;
        const cost = (8 * Math.max(0, out - 1)) / Math.min(w, h) + bytes / 3e5 + (1 - Math.min(1, s / fits)) + (2 * empty) / h - (0.25 * (x1 - x0) * (y1 - y0) * W * H * s * s) / (w * h);
        if (cost < best.cost) best = { cost, shape, x, y, wide: W * s, high: H * s, out, veil: fx ? (fx + 2 * GAP) / w : 1 };
      }
    }
    if (best.cost === Infinity) throw new Error(`${app} has no picture for a card of ${Math.round(w)} by ${Math.round(h)} (home-rows.mjs, POSTERS)`);
    return best;
  }
  /** Where Soon's picture lies in a card of w by h: its sun as large as leaves its disc over the name, its rays out to the card's sides (a narrow card cuts the tips of those at 15 and 45 minutes), or, in a card that lies, at the right of it. (Its ground is one colour and goes on around it: no edge to hide.) @param {number} w @param {number} h @param {{ side?: number, foot?: Foot }} how */
  function shines(w, h, how) {
    const [cx, cy, reach, disc] = SUN.tall, TIP = 0.91, lying = w > 1.25 * h, { right, high } = words("soon", w, h, how); // (TIP: where the rays end in its light, sun.js)
    const r = !lying ? Math.min(0.62 * w, (h - high - 4 + (how.foot?.near ?? 0)) / (TIP + disc)) : how.foot?.beside ? 0.4 * h : Math.min(0.61 * h, (w - right - 2 * GAP) / (2 * TIP)), wide = r / reach;
    return { shape: /** @type {Shape} */ ("tall"), x: (lying ? w - TIP * r - GAP : w / 2) - cx * wide, y: TIP * r + 4 - cy * 1.5 * wide, wide, high: 1.5 * wide, out: 0, veil: !lying ? 1 : how.foot?.beside ? HALF : COLUMN.soon + 0.04 };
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
  /** Where a card's picture lies, as CSS (home.css takes it from there), which shape it is and how wide (px). @param {string} app @param {number} w @param {number} h @param {{ side?: number, foot?: Foot, only?: Shape, sky?: number, least?: number }} [how] */
  function placed(app, w, h, how = {}) {
    let { shape, x, y, wide: W, high: H, out, veil } = app === "soon" ? shines(w, h, how) : lay(app, w, h, { ...how, only: how.only ?? POSTERS[app].only });
    if (how.least) x = 0.94 * w - W;
    const { night, day } = drawn(app, shape), { ink } = POSTERS[app], dark = ink === "mud" ? MUD : ink === "pale" ? BLACK : null;
    const pair = (/** @type {"foot" | "top"} */ end) => {
      const [a, b] = [[day ?? night, dark ?? (ink === "day" ? BLACK : 1)], [night, dark ?? 1]].map((it) => { const [file, ink] = /** @type {[string, number]} */ (it), own = ground(posters.of(file)[end], ink); return hex(ink > 0.5 && DEEPER[app] ? own.map((v) => Math.floor(Math.round(v) * DEEPER[app])) : own); });
      return a === b ? a : `light-dark(${a},${b})`;
    };
    // (What stands loose on one colour goes on in that: at its top Oops?'s paper is white.)
    const foot = pair("foot"), sky = how.foot?.beside && POSTERS[app].news?.least ? foot : pair("top");
    // (The Earth to the right of its name: space goes on.)
    if (app === "globe" && shape === "wide") { const [x0, , x1] = /** @type {Box} */ (POSTERS.globe.see.wide); (x = Math.min(Math.max(x, words(app, w, h, how).right + GAP - x0 * W), w - 8 - x1 * W)), (out = 0); }
    if (!how.side && !how.sky && out > CUT * Math.min(w, h)) wrong(`${app}'s picture in a card of ${Math.round(w)} by ${Math.round(h)}: ${Math.round(out)} px of what must be seen (home-rows.mjs, POSTERS${how.foot?.beside ? `: \`news\`, its card in "New on Bitview"` : ""}) are cut or under its name`);
    const fades = app === "soon" ? "" : `${y + H < h - 1 ? ";--to:15%" : ""}${y > 1 ? `;--from:${how.least ? 2.5 : 12}%` : ""}${x > 1 ? `;--start:${how.least ? 2.5 : 10}%` : ""}${x + W < w - 1 ? `;--end:${how.least || app === "calendar" ? 3 : 14}%` : ""}`;
    const css = `--x:${f4(x / w)};--y:${f4(y / h)};--w:${f4(W / w)};--h:${f4(H / h)};--foot:${foot};--sky:${sky}${fades}${veil < 1 ? `;--veil:${veil.toFixed(3)}` : ""}${app === "soon" && W * SUN.tall[2] * SUN.tall[3] < WORDY ? ";--brief:none" : ""}`;
    return { css, shape, part: W, lies: { x: x / w, y: y / h, w: W / w, h: H / h } };
  }
  /** Which of its places the flag stands at, by the cut that stands (flag.js). */
  const flagged = (/** @type {string} */ shape) => `--at-x:var(--${shape}-x);--at-y:var(--${shape}-y);--unit:var(--${shape}-unit)`;

  /** Each app's shape at each width, and how much of the page that picture takes. @type {Record<string, { shape: Shape, part: number }[]>} */
  const stands = Object.fromEntries(APPS.map((app) => [app, []]));
  /** The same of those in "New on Bitview". @type {typeof stands} */
  const news = Object.fromEntries(LATEST.map((app) => [app, []]));
  // (What its card in its own row sets and this one needn't.)
  let css = "#new .p{--to:0%;--from:0%;--start:0%;--end:0%;--veil:1;--column:100cqw;--as:block}";
  for (const at of WIDTHS) {
    const { css: own, large, fresh: lying } = sized(at);
    css += `@media${at.media}{${own}`;
    for (const app of APPS) {
      // (Over the whole width its words begin at the page's side.)
      const how = foot(app, ...large[app], at), { css: lies, shape, part } = placed(app, ...large[app], { side: WHOLE.has(app) ? at.side : 0, foot: how });
      stands[app].push({ shape, part: part / at.room });
      css += `.row .${app}{${lies}${how.css}}${app === "trail" ? `.row .trail .flag{${flagged(shape)}}` : ""}`;
    }
    for (const app of LATEST) {
      const how = fresh(app, ...lying), { css: lies, shape, part } = placed(app, ...lying, { foot: how });
      news[app].push({ shape, part: part / at.room });
      css += `#new .${app}{${lies}${how.css}}`;
    }
    css += "}";
  }
  // Small, two to three at any width: those to go back to (home-begins.js), and the ten.
  const SMALL = /** @type {[number, number, { only: Shape }]} */ ([130, 195, { only: "tall" }]), few = ".row:is(.small-again,.ten)";
  css += `.small-again{--poster:max(112px,min((var(--room) - 40px)/3.3,150px));--shape:2/3}${APPS.map((app) => `${few} .${app}{--veil:1;${placed(app, ...SMALL).css}}`).join("")}${few} .trail .flag,.p :is(.rays,.disc){${flagged("tall")}}`;
  const numbers = ten.map((app, i) => {
    if (!NUMBERS[app]) throw new Error(`scripts/home-top.json: ${app} has no place for its number (NUMBERS, scripts/home-rows.mjs)`);
    const { at, sky, least, ink = ["#ffffff"] } = NUMBERS[app], [w, h, how] = SMALL, { css: lies, lies: place } = placed(app, w, h, { ...how, sky, least }), { night, day } = drawn(app, "tall"), begins = (/** @type {string} */ file) => hex(posters.of(file).top);
    // (Over it its picture goes on in the very colour it begins with: no words stand there.)
    css += `.row.ten .${app}{${lies};--sky:${day ? `light-dark(${begins(day)},${begins(night)})` : begins(night)}${least ? ";background:linear-gradient(var(--sky) 40%,var(--foot) 85%)" : ""};--nx:${at[0]}cqw;--ny:${at[1]}cqh;--nh:${at[2]}cqh}`;
    return posters.numbers(app, i + 1, { place, at, ink });
  });

  /** @param {string} app @param {typeof stands} [where] */
  function card(app, where = stands) {
    const { views } = POSTERS[app], its = where[app], shapes = its.map(({ shape }) => shape), count = (/** @type {Shape} */ shape) => shapes.filter((one) => one === shape).length;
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
    return `${link(app)}${tiny[0] ? `<i class="t" style="--t:url(${tiny[0]})${day ? `;--tl:${tiny[1] ? `url(${tiny[1]})` : "none"}` : ""}"></i>` : ""}${sources ? `<picture>${sources}${img}</picture>` : img}${over(app)}`
      + `${signed(app, where === news || above.includes(app) ? drawnAgain : drawnOnce, `<span class="n" data-line="${app}">${written(app)}</span>${app === "miners" ? `<span class="pins" data-drawn="miners">${pins}</span>` : ""}`)}</a>`;
  }
  /** The link a card is. @param {string} app */
  function link(app) {
    const { ink, views, lies } = POSTERS[app];
    return `<a class="p ${app}${ink ? ` ${ink}` : ""}" href="/${app}/"${lies ? ` data-lies="${app}"` : ""} data-opens="${app}" data-app="${app}"${views ? ` data-view="${view(app)}" data-views="${views.join(" ")}"` : ""}>`;
  }
  /** An app's name, drawn once or once more, and its words under it. @param {string} app @param {(svg: string, app: string) => string} way @param {string} [says] @param {string} [rank] */
  function signed(app, way, says = "", rank = "") {
    const { ratio, under } = proportions(title(app)), name = way(title(app).replace("<svg", `<svg style="--r:${ratio.toFixed(3)};--under:${f4(under)}"`), app);
    return `<h3 class="sr">${rank}${named(app)}</h3><span class="w">${name}${says}</span>`;
  }
  /** An app's upright picture and its name alone, small. @param {string} app @param {(file: string) => string} address of its picture @param {number} [n] its place among the ten, with that number in the picture */
  function small(app, address, n) {
    const { night, day } = drawn(app, "tall"), img = `<img loading="lazy" src="${address(night)}" alt="" draggable="false">`;
    const rank = n ? `<i class="rank" aria-hidden="true">${numbers[n - 1].map((src) => `<img loading="lazy" src="${src}" alt="" draggable="false">`).join("")}</i>` : "";
    return `<li>${link(app)}${day ? `<picture><source media="(prefers-color-scheme:light)" srcset="${address(day)}">${img}</picture>` : img}${over(app)}${rank}${signed(app, drawnAgain, "", n ? `${n}. ` : "")}</a></li>`;
  }
  /** What stands on an app's picture by its figure, large or small. @param {string} app */
  const over = (app) => (app === "rate" ? board(said(app)) : app === "trail" ? flag : app === "soon" ? MINUTES : "");
  /** Trail's flag, on the hill of today's price. */
  const flag = `<i class="flag" data-drawn="trail" style="${figures("trail")?.at(-1)}">${FLAG}</i>`;
  /** Rate's flaps at the caption's figure; board.js keeps them at what the caption says. */
  const board = (/** @type {string} */ caption) => { const figure = /<b>(.+?)<\/b>/.exec(caption)?.[1] ?? ""; return `<span class="board" data-n="${figure.length}">${[...figure.slice(-3)].map((d) => `<i style="--d:${d}"></i>`).join("")}</span>`; };
  // "Go back to", which only the visitor's browser can write, is written as the page is read, before that part of it is painted: every app's small card is there, in a template (so nothing of it is asked for before).
  const again = `<div id="again"></div><template id="small">${APPS.map((app) => small(app, posters.small)).join("")}</template><script>${begins}</script>`;
  // (Where they are opened most stands in its name: so it's true on anybody's own server too.)
  const most = `  <section class="row ten" id="ten"><h2>Most opened</h2><ul>${ten.map((app, i) => small(app, posters.light, i + 1)).join("")}</ul></section>`;
  const newest = `  <section class="row wide" id="new"><h2>New on Bitview</h2><ul>${LATEST.map((app) => `<li>${card(app, news)}</li>`).join("")}</ul></section>`;
  const all = ROWS.map(({ id, name, kind, apps }) => {
    const [first, ...rest] = apps, items = kind === "pairs" ? [[rest[0]], ...Array.from({ length: Math.ceil((rest.length - 1) / 2) }, (_, i) => rest.slice(2 * i + 1, 2 * i + 3))] : (kind === "two" ? rest : apps).map((app) => [app]);
    return `  <section class="row ${kind}" id="${id}"><h2>${name ?? `<span data-line="price">${said("price")}</span>`}</h2>${WHOLE.has(first) ? `<div class="whole">${card(first)}</div>` : ""}<ul>${items.map((its) => `<li>${its.map((app) => card(app)).join("")}</li>`).join("")}</ul></section>`;
  });
  return { css, html: [again, most, newest, ...all].join("\n") };
}
