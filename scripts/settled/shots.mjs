// Each picture's camera and light. What they show, how much of it, comes from the page's own figures (website/settled/words.js).
import { FILLING, FULL, SMALL, T, counted, drawn } from "../../website/settled/words.js";
import { heapOf } from "./salt.mjs";

const B = 1e9;
/** The heaps there are, the one being filled among them. */
const HEAPS = FULL + Number(FILLING);
/** What the first picture shows, and the one that takes its place at the next trillion: full heaps. (The very first has the 180th as full as it is. The small heap beside them is a picture of its own.) */
const NOW = FILLING ? drawn.total / T : FULL, THEN = FULL + 1;
const themes = {
  light: {
    colors: { ground: "#f0c4bd", salt: "#fffdf9", orange: "#ff8410", pale: "#ffd9a8", ghost: "#f7ddd7", ghostOrange: "#f5b48c", coat: "#1d3557", legs: "#14213d", skin: "#8a5a3c", hair: "#2b1810" },
    sun: [-0.85, 0.42, -0.12], sunC: [1.04, 0.97, 0.88], skyC: [0.42, 0.42, 0.49], gain: 1, soft: 0.06,
  },
  dark: {
    colors: { ground: "#3d1a31", salt: "#fffdf9", orange: "#ff8410", pale: "#ffd9a8", ghost: "#7b5a70", ghostOrange: "#a65f3f", coat: "#4f86c9", legs: "#33598c", skin: "#8a5a3c", hair: "#2b1810" },
    sun: [-0.85, 0.42, -0.12], sunC: [1.14, 0.98, 0.9], skyC: [0.2, 0.15, 0.26], gain: 1.05, soft: 0.06,
  },
};
const base = { total: NOW, least: Math.floor(counted.least / T * 10) / 10, // drawn as it is said, to a tenth
  place: HEAPS, quality: 82, top: 0, dpr: 2, spp: 48, edge: 10, cx: 0.5, cy: 0.5 };
// The heap in front stands close, with the person at its foot, dark against the white; the field begins behind it.
// isle: where the orange heaps stand together, placed so that they take up of the salt one sees what they are of the whole, 5.6 % (salt.mjs prints orangeSeen).
// media: when the page takes it, the first that fits (page.mjs); the words stand above the picture, never on it.
export const shapes = {
  low: { front: { up: 0.13, dash: 12 }, media: "(min-aspect-ratio: 6/5) and (max-height: 450px)", w: 472, h: 338, dpr: 3, eye: 20, pitch: 0.2, fov: 0.516, cy: 0.39, x0: -6, z0: 50, x1: 3, z1: 52, isle: { x: 10, z: 196 } }, // beside the words, as high as the screen: the person is on it
  wide: { front: { up: 0.12, dash: 20 }, media: "(min-aspect-ratio: 6/5)", w: 951, h: 519, top: 160, dpr: 3.1, eye: 23.5, pitch: 0.2, fov: 0.6, cy: 0.59, x0: -16, z0: 67, x1: 0, z1: 69, isle: { x: 30, z: 199 } },
  closed: { front: { up: 0.67, dash: 2 }, media: "((max-width: 386px) or ((min-width: 450px) and (max-width: 500px)))", w: 382, h: 312, dpr: 3, eye: 20, pitch: 0.2, fov: 0.4968, cy: 0.396, x0: -3.5, z0: 50, x1: 3, z1: 52, isle: { x: 10, z: 216 } },
  phone: { front: { up: 0.72, dash: 2 }, media: "(max-width: 500px)", w: 402, h: 683, top: 240, dpr: 3, eye: 26.6, pitch: 0.225, fov: 0.8699, cy: 0.569, x0: -3, z0: 50, x1: 6, z1: 48, isle: { x: 20, z: 232 } },
  duo: { front: { up: 0.3, dash: 16 }, media: "all", w: 669, h: 765, top: 315, eye: 26, pitch: 0.185, fov: 0.9129, cy: 0.5735, x0: -8, z0: 51.5, x1: 4, z1: 54, isle: { x: 22, z: 203 } },
};
/** For Home and the share card (posters/settled-NAME), no word drawn in, each with bare ground where its words go: under the tall one, over the card's, left of the top's. */
const posters = {
  tall: { w: 480, h: 720, dpr: 2, eye: 21, pitch: 0.17, fov: 0.9, cy: 0.225, x0: -3, z0: 50, x1: 6, z1: 48, isle: { x: 20, z: 218 } },
  top: { w: 1280, h: 720, dpr: 1.25, eye: 20, pitch: 0.15, fov: 0.64, cx: 0.71, cy: 0.372, x0: 3, z0: 67, x1: 0, z1: 70, bare: { x: 580, y: 246 }, isle: { x: 26, z: 219 } }, // the first screen of Home, its words at the lower left
  wide: { w: 1200, h: 630, dpr: 1.5, eye: 12, pitch: 0.1, fov: 0.6305, cy: 0.682, x0: 3, z0: 50, x1: 0, z1: 62, isle: { x: -24, z: 162 } },
};
const coat = { coat: "#1d3557", legs: "#14213d" }; // dark in both themes: the salt behind is white in both
/** The first screen at a total: the person stands where the heap in front ends, so far to the left that the small heap at its largest hides nobody. */
const first = (theme, { media, ...shape }, total) => {
  const place = Math.floor(total) + Number(FILLING && total === NOW), r = heapOf(total >= place ? 1000 : (total % 1) * 1000).r, dx = 2.6, x = shape.x0 + dx, z = shape.z0 - Math.sqrt(r * r - dx * dx) - 0.4;
  return { ...base, place, spp: 96, ...theme, ...shape, colors: { ...theme.colors, ...coat }, total, person: { x, z } };
};
/** @type {Record<string, any>} */
export const shots = {};
for (const [s, shape] of Object.entries(shapes)) for (const [t, theme] of Object.entries(themes)) {
  // (Light enough for a slow line, dark as light as the other: the grain of the salt hides what that costs.)
  const quality = t === "dark" ? 38 : 62;
  shots[`now-${s}-${t}`] = { ...first(theme, shape, NOW), quality };
  shots[`next-${s}-${t}`] = { ...first(theme, shape, THEN), quality };
}
for (const [t, theme] of Object.entries(themes)) {
  shots[`settled-tall-${t}`] = first(theme, posters.tall, NOW);
  shots[`settled-wide-${t}`] = first(theme, posters.top, NOW);
}
shots["settled-wide"] = first(themes.light, posters.wide, NOW);

const heap = (x, z, v, more) => ({ x, z, v, cap: 0, ...more });
/** The small heap beside the person, alone and on clear ground: the page lays it on each first picture, as wide as its amount makes it there. Seen from as high up as they are on average. */
export const SPOT = [0, 0, 40];
for (const [t, theme] of Object.entries(themes)) shots[`small-${t}`] = { ...base, ...theme, spp: 96, quality: 80, clear: true, w: 118, h: 54, dpr: 3, eye: 21, pitch: Math.atan(21 / 40), fov: 2 * Math.atan(27 / (17.5 * Math.hypot(21, 40))), cx: 0.42, cy: 0.57, only: [heap(0, 40, SMALL / B)] };

// Further down: each picture drawn for a phone, for the open Duo and tablets, and for what is wider than high.
const widths = { wide: { w: 1470, dpr: 2 }, phone: { w: 402, dpr: 3 }, duo: { w: 669, dpr: 2.4 } };
/** A camera so far off that the ground keeps one scale: s pixels a metre, seen from `pitch` above, over the ground's middle at z = 700. */
const far = (s, h, pitch, away = 60000) => ({ h, pitch, eye: away * Math.sin(pitch), ez: 700 - away * Math.cos(pitch), fov: 2 * Math.atan(h / 2 / (s * away)), cy: 0.5 });
/** Rows of all the heaps around a middle: orange ones together inside, the pale ones around them, the one being filled in front. */
const field = (cols, rows, z0, isle, pale) => {
  const all = Array.from({ length: Math.max(HEAPS, cols * rows) }, (_, k) => heap(((k % cols) - (cols - 1) / 2 + (((k / cols) | 0) % 2 ? 0.25 : -0.25)) * 24.2, z0 + ((k / cols) | 0) * 21, 1000)), now = all[(cols / 2) | 0];
  if (FILLING) now.v = (NOW % 1) * 1000;
  const near = all.filter((h) => h !== now).sort((a, b) => Math.hypot(a.x - isle[0], a.z - isle[1]) - Math.hypot(b.x - isle[0], b.z - isle[1]));
  near.slice(0, Math.round(counted.least / T)).forEach((h) => (h.cap = 1));
  near.slice(Math.round(counted.least / T), pale).forEach((h) => (h.pale = true));
  return all;
};
const year = (d) => (Date.parse(d) - Date.UTC(2009, 0, 1)) / 864e5 / 365.25; // since 1 January 2009
export const years = Array.from({ length: 18 }, (_, i) => 2009 + i);
/** The ten orange heaps on their days, in `n` ranks so that none stands on another; down the page, or along it. */
const time = (n, m, gap, down, ranks) => {
  const at = (d, k) => (down ? [ranks + k * gap, 700 + (9.1 - year(d)) * m] : [(year(d) - 9.1) * m + ranks, 700 + ((n - 1) / 2 - k) * gap]);
  // on the way to the first trillion: its first million, billion and hundred billion
  const young = Object.entries({ million: 0.001, billion: 1, hundred: 100 }).map(([k, v]) => [k, heap(...at(counted[k], down ? 0 : 1), v, { cap: 1 })]);
  return { only: [...counted.trillions.map((d, i) => heap(...at(d, i % n), 1000, { cap: 1 })), ...young.map(([, h]) => h)],
    marks: Object.fromEntries([...years.map((y) => [`y${y}`, down ? [0, 0, at(`${y}-07-01`, 0)[1]] : [at(`${y}-07-01`, 0)[0], 0, 640]]), ...young.map(([k, h]) => { const r = heapOf(h.v).r; return [k, down ? [h.x + r, 0, h.z] : [h.x, 0, h.z - r]]; })]) };
};
/** The one heap in front, the person at its foot, and where its name goes. */
const near = (x0, z0, right = false) => { const { r } = heapOf(1000); return { x0, z0, person: { x: x0 + 3.8, z: z0 - Math.sqrt(r * r - 3.8 ** 2) - 0.4 }, marks: { now: right ? [x0 + r, 2, z0] : [x0, 0, z0 - r], field: [0, 8, 480] } }; };
/** The eighty and the twenty, each around its spot, and where their words go. */
const two = (back, gone, left = back[0]) => {
  const at = ([x, z, rx, rz]) => ({ x, z, rx, rz }), under = ([x, z, , rz]) => [x, 0, z - rz - 0.9];
  return { grains: { back: at(back), gone: at(gone), lens: 0.4, focus: 75 }, marks: { back: [left, 0, back[1] - back[3] - 0.9], gone: under(gone) } };
};
const off = { x: 0, z: -50 }; // off: nobody in this picture
/** Each picture further down: what every shape has, then each shape's own camera. */
export const lower = {
  pinch: {
    all: { eye: 66, pitch: 1.05, cy: 0.5, spp: 40, gain: 0.86 },
    phone: { h: 410, fov: 0.325, cy: 0.47, ...two([-1.9, 41.6, 6.8, 5.7], [5, 30.4, 3.2, 2.9], -5.2) },
    duo: { h: 400, fov: 0.272, ...two([-5.8, 38.4, 7.6, 5.6], [8.6, 35, 3.4, 2.8]) },
    wide: { h: 520, fov: 0.24, ...two([-9, 38, 8.6, 5], [11, 35.2, 3.6, 2.6]) },
  },
  between: {
    all: { person: off },
    phone: { ...far(1.44, 460, 0.86, 1400), only: field(10, 18, 700 - 178, [14, 690], counted.most / T) },
    duo: { ...far(2.02, 552, 0.86, 1400), only: field(12, 15, 700 - 147, [20, 690], counted.most / T) },
    wide: { ...far(2.84, 500, 0.8, 1200), only: field(20, 9, 700 - 84, [40, 700], counted.most / T) },
  },
  // a trillion, the measure for every coin there is, and behind it the heaps of the first screen, faint: the same coins, gone round
  once: {
    all: { one: 1000, ghost: true, eye: 24, pitch: 0.2 },
    phone: { h: 450, fov: 0.66, cy: 0.38, ...near(-4, 50), x1: 4, z1: 76, isle: { x: 14, z: 250 } },
    duo: { h: 520, fov: 0.6, cy: 0.38, ...near(-8, 50), x1: 4, z1: 76, isle: { x: 20, z: 220 } },
    wide: { h: 640, fov: 0.532, cy: 0.38, ...near(-18, 56, true), x1: 0, z1: 76, isle: { x: 34, z: 180 } },
  },
  steps: {
    phone: { h: 270, eye: 2.6, pitch: 0.1, fov: 0.67, cy: 0.5, person: { x: -3.2, z: 9.4 }, only: [heap(-2.35, 8.3, 0.001), heap(-0.9, 9.2, 1), heap(9.2, 25, 1000)] },
    duo: { h: 420, eye: 2.6, pitch: 0.1, fov: 0.63, cy: 0.52, person: { x: -3.4, z: 9.4 }, only: [heap(-2.5, 8.3, 0.001), heap(-0.9, 9.2, 1), heap(9.2, 25, 1000)] },
    wide: { h: 420, eye: 5, pitch: 0.1, fov: 0.275, cy: 0.66, person: { x: -14.6, z: 45 }, only: [heap(-17, 44, 0.001), heap(-11.2, 45, 1), heap(6.6, 50, 1000)] },
  },
  years: {
    all: { person: off },
    phone: { ...far(3.1, 516, 0.72), ...time(4, 12.475, 25.5, true, -32.4) },
    duo: { ...far(4.35, 570, 0.72), ...time(5, 9.587, 26, true, -47.5) },
    wide: { ...far(5.5, 470, 0.72), ...time(4, 13.6, 24, false, -1.5) },
  },
  fees: {
    phone: { h: 260, eye: 1.9, pitch: 0.02, fov: 0.56, cy: 0.36, person: { x: 1.9, z: 9.2 }, only: [heap(-1, 9.4, drawn.fees / B), ...field(20, 9, 52, [10, 116], 0)] },
    duo: { h: 380, eye: 1.9, pitch: 0.02, fov: 0.52, cy: 0.36, person: { x: 2.1, z: 9.2 }, only: [heap(-0.9, 9.4, drawn.fees / B), ...field(20, 9, 52, [10, 116], 0)] },
    wide: { h: 480, eye: 1.9, pitch: 0.02, fov: 0.44, cy: 0.36, person: { x: 2.2, z: 9.2 }, only: [heap(-0.8, 9.4, drawn.fees / B), ...field(20, 9, 52, [10, 116], 0)] },
  },
};
/** Under a heap, where its name goes. */
const foot = (h) => [h.x, 0, h.z - heapOf(h.v).r];
for (const by of Object.values(lower.steps)) by.marks = { million: foot(by.only[0]), billion: foot(by.only[1]), trillion: by === lower.steps.wide ? foot(by.only[2]) : [4.4, 0, 14.6] };
for (const by of Object.values(lower.fees)) by.marks = { all: foot(by.only[0]) };
for (const [name, { all, ...by }] of Object.entries(lower)) for (const [s, own] of Object.entries(by)) for (const [t, theme] of Object.entries(themes)) shots[`${name}-${s}-${t}`] = { ...base, ...theme, spp: 32, ...widths[s], ...all, ...own };
