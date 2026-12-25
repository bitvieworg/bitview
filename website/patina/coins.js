// @ts-check
// The coins: say how old and how large, and one is there. Copper when it has just arrived, brown after a year, green after fifteen; gold is a metal without an age.
// The pictures in coins/ are struck by scripts/patina/strike.py: one relief under one light, in four turns side by side, so that two ages lie on each other exactly and one passes smoothly into the next.

import { clamp } from "./drawing.js";

/** @typedef {number | "gold"} Age days, or gold */

/** The ages there is a picture of. `edge`: the coin seen from the side, its shaded and its lit colour; a tone between them stands in for a picture that hasn't come. */
const STRUCK = [
  { file: "0", days: 3, edge: [[150, 76, 44], [255, 186, 146]] },
  { file: "1", days: 30, edge: [[128, 62, 37], [224, 141, 98]] },
  { file: "2", days: 365, edge: [[74, 47, 34], [160, 112, 84]] },
  { file: "3", days: 1825, edge: [[50, 66, 50], [128, 142, 104]] },
  { file: "4", days: 5475, edge: [[34, 76, 56], [124, 172, 144]] },
];
const GOLD = { file: "gold", days: 0, edge: [[190, 120, 14], [255, 224, 130]] };
/** @typedef {typeof GOLD} Metal */
/** A metal in one tone. @param {number[][]} edge */
const tone = (edge) => `color-mix(in srgb, rgb(${edge[0]}) 60%, rgb(${edge[1]}))`;

/** @type {Map<string, HTMLImageElement>} */ const pictures = new Map();
/** A picture's address: its preload's, where the page has one (the server writes a version into that, and another address would load it a second time). @param {string} file */
const address = (file) => /** @type {HTMLLinkElement | null} */ (document.querySelector(`link[href*="/coins/${file}.webp"]`))?.href ?? import.meta.resolve(`/patina/coins/${file}.webp`);
const load = (/** @type {Metal[]} */ metals) => Promise.all(metals.map(async ({ file }) => {
  const image = new Image();
  image.src = address(file);
  try { await image.decode(), pictures.set(file, image); } catch (error) { console.error(image.src, error); }
}));

/** The metal at an age, or the two it lies between and how far it is from the first to the second: every doubling of its age counts the same. @param {Age} age @returns {[Metal, Metal, number]} */
function metals(age) {
  if (age === "gold") return [GOLD, GOLD, 0];
  const after = STRUCK.findIndex((m) => m.days >= age), b = after < 0 ? STRUCK.length - 1 : after, a = Math.max(0, b - 1);
  return [STRUCK[a], STRUCK[b], a === b ? 0 : clamp(Math.log(age / STRUCK[a].days) / Math.log(STRUCK[b].days / STRUCK[a].days), 0, 1)];
}

/** Two moments to draw again: gold and the coins of this age have come; all have. A picture that never comes leaves its coins plain. @param {number} age */
export function bring(age) {
  const first = [GOLD, ...new Set(metals(age).slice(0, 2))], soon = load(/** @type {Metal[]} */ (first));
  return { soon, all: soon.then(() => load(STRUCK.filter((m) => !first.includes(m)))) };
}

const sheet = (/** @type {number} */ w, /** @type {number} */ h) => {
  const c = Object.assign(document.createElement("canvas"), { width: w, height: h }), g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d"));
  return (g.imageSmoothingQuality = "high"), { c, g };
};
/** @type {Map<string, HTMLCanvasElement>} */ const made = new Map();
/** @param {string} key @param {() => HTMLCanvasElement} make */
const once = (key, make) => { let c = made.get(key); if (!c) made.set(key, (c = make())); return c; };
/** The next power of two: the size a smaller coin is drawn from. */
const above = (/** @type {number} */ px) => 2 ** Math.ceil(Math.log2(Math.max(8, px)));
/** A coin fills this much of its picture across. */
const FULL = 0.94;

/** One turn of one metal, at least `px` across unless its picture is smaller. Halved step by step, a small one stays smooth. @param {Metal} metal @param {number} turn @param {number} px @returns {HTMLCanvasElement} */
function face({ file, edge }, turn, px) {
  const image = pictures.get(file), size = above(px);
  if (!image) return once(`plain ${file}`, () => { const { c, g } = sheet(64, 64); g.fillStyle = tone(edge), g.beginPath(), g.arc(32, 32, 32 * FULL, 0, 7), g.fill(); return c; });
  const whole = image.naturalHeight, t = file === "gold" ? 0 : turn;
  return size * 1.2 > whole
    ? once(`${file} ${t}`, () => { const { c, g } = sheet(whole, whole); g.drawImage(image, -t * whole, 0); return c; })
    : once(`${file} ${t} ${size}`, () => { const { c, g } = sheet(size, size); g.drawImage(face({ file, edge, days: 0 }, t, size * 2), 0, 0, size, size); return c; });
}

/** The shade a coin throws on what it lies on, away from the light. */
const shade = () => once("shade", () => {
  const { c, g } = sheet(128, 128), f = g.createRadialGradient(64, 64, 44, 64, 64, 64);
  f.addColorStop(0, "#000b"), f.addColorStop(0.5, "#0005"), f.addColorStop(1, "#0000"), g.fillStyle = f, g.fillRect(0, 0, 128, 128);
  return c;
});

/** Whether the browser has emptied the coins kept here, as WebKit alone does to every canvas, without a word, when its graphics process ends (a tab that waited on an iPhone). They're cut anew then: draw everything again. */
export function lost() {
  // (Others aren't asked: Mullvad Browser wants the visitor's leave before a canvas is read.)
  if (!("GestureEvent" in window)) return false;
  const gone = !(/** @type {CanvasRenderingContext2D} */ (shade().getContext("2d")).getImageData(64, 64, 1, 1).data[3]);
  if (gone) made.clear();
  return gone;
}

/** Does `lay` once for each metal an age is made of, the second over the first as strong as its part. @param {CanvasRenderingContext2D} g @param {Age} age @param {(metal: Metal) => void} lay */
function mixed(g, age, lay) {
  const [a, b, part] = metals(age), strong = g.globalAlpha;
  if (part < 0.996) lay(a);
  if (part > 0.004) g.globalAlpha = strong * part, lay(b), g.globalAlpha = strong;
}

/** A coin `size` across with its middle at x, y. @param {CanvasRenderingContext2D} g @param {Age} age @param {number} size @param {number} x @param {number} y @param {number} [turn] 0 to 3 @param {number} [lifted] how far it is off the ground, in its own size: its shade widens and moves away */
export function coin(g, age, size, x, y, turn = 0, lifted = 0.012) {
  const px = size / FULL, s = size * (1.1 + lifted);
  if (lifted) g.drawImage(shade(), x - s / 2 + size * lifted, y - s / 2 + size * lifted * 1.7, s, s);
  mixed(g, age, (m) => g.drawImage(face(m, turn, px), x - px / 2, y - px / 2, px, px));
}

/** Coins that touch lie in rows, each half a coin along: how far apart the rows are. */
export const ROW = Math.sqrt(3) / 2;
const turnOf = (/** @type {number} */ i, /** @type {number} */ j) => (((i * 3 + (j & 3) * 5 + (i & 2)) % 4) + 4) % 4;

/** A row of coins on their shades, `px` each, that repeats without a seam. No two neighbours are quite as bright. @param {Metal} metal @param {number} px @param {number} n */
const strip = (metal, px, n) => once(`${pictures.has(metal.file)} ${metal.file} strip ${px}`, () => {
  const { c, g } = sheet(px * n, Math.ceil(px * 1.2)), full = (px * 0.985) / FULL, y = c.height / 2;
  for (let i = -1; i <= n; i++) g.drawImage(shade(), (i + 0.5) * px - px * 0.55, y - px * 0.52, px * 1.1, px * 1.1);
  for (let i = 0; i < n; i++) {
    const x = (i + 0.5) * px;
    g.drawImage(face(metal, turnOf(i, 0), full), x - full / 2, y - full / 2, full, full);
    g.fillStyle = ["#0003", "#0000", "#ffffff14", "#0002", "#ffffff0a", "#0000", "#0001"][(i * 5) % 7], g.beginPath(), g.arc(x, y, px * 0.49, 0, 7), g.fill();
  }
  return c;
});
/** The same row as it looks from far away: each coin one tone, without a sign or a rim. @param {Metal} metal @param {number} px @param {number} n */
const distant = (metal, px, n) => once(`${metal.file} distant ${px}`, () => {
  const { c, g } = sheet(px * n, Math.ceil(px * 1.2));
  g.fillStyle = tone(metal.edge);
  for (let i = 0; i < n; i++) g.beginPath(), g.arc((i + 0.5) * px, c.height / 2, px * 0.492, 0, 7), g.fill();
  return c;
});

// A field of coins that touch, seen from above (far = 1) or leaning back: at its upper edge everything is `far` times as far away as at its lower, so as much smaller, and flatter by as much again.
/** How large things are at a height, against the lower edge. @param {number} y @param {number} far @param {number} height */
export const nearness = (y, far, height) => 1 - (1 - 1 / far) * (1 - y / height);
/** How large the coins of the lower edge are when `n` fill the field: each row at nearness u holds width / (size u) coins and is size u² ROW high. @param {number} n @param {number} far @param {number} width @param {number} height */
export const sizeOf = (n, far, width, height) => Math.sqrt((width * height * far * (far + 1)) / (2 * n * ROW));
/** A row of the field: its number, its height on the canvas, how near it is, how wide its coins are, where its place 0 has its middle, and its first and last place whose middle shows. @typedef {{ j: number, at: number, u: number, s: number, middle: number, first: number, last: number }} Row */
/** The field's rows from the furthest to the nearest; a coin lies exactly at x, y. @param {CanvasRenderingContext2D} g @param {number} size @param {number} x @param {number} y @param {number} far @returns {Row[]} */
function rowsOf(g, size, x, y, far) {
  const { width, height } = g.canvas, /** @type {Row[]} */ rows = [];
  const row = (/** @type {number} */ j, /** @type {number} */ at, u = nearness(at, far, height), s = size * u, middle = x + (j & 1 ? s / 2 : 0)) => ({ j, at, u, s, middle, first: Math.ceil(-middle / s), last: Math.floor((width - middle) / s) });
  if (!(size > 0)) return rows;
  for (let j = 0, at = y, u; (u = nearness(at, far, height)), at > -size * u * u; j--) rows.unshift(row(j, at)), at -= size * u * u * ROW;
  for (let j = 1, at = y; ; j++) { const u = nearness(at, far, height); at += size * u * u * ROW; if (at - size * u * u > height) break; rows.push(row(j, at)); }
  return rows;
}
/** `n` coins of one age beside each other in a row, from place i on. @param {CanvasRenderingContext2D} g @param {Age} age @param {Row} row @param {number} i @param {number} n */
function lay(g, age, { j, at, u, s, middle }, i, n) {
  if (s > 96) {
    g.save(), g.translate(0, at), g.scale(1, u);
    for (let k = i; k < i + n; k++) coin(g, age, s * 0.985, middle + k * s, 0, turnOf(k, j));
    return g.restore();
  }
  // Cut to the height it is drawn at, not the width: a far row, much flatter than wide, is then an even tone and doesn't flicker.
  const px = 2 ** Math.ceil(Math.log2(Math.max(2, s * u * 1.3))), many = px > 16 ? 16 : 64;
  const run = (/** @type {HTMLCanvasElement} */ strip) => {
    const high = (strip.height / px) * s * u;
    // Each row begins somewhere else in the strip, so that no pattern shows.
    for (let k = i; k < i + n; ) { const from = (((k + j * 37) % many) + many) % many, some = Math.min(many - from, i + n - k); g.drawImage(strip, from * px, 0, some * px, strip.height, middle + (k - 0.5) * s, at - high / 2, some * s, high), k += some; }
  };
  // The further, the plainer: a sign too small to be read is only noise.
  const plain = clamp((PLAIN - s * u) / (PLAIN * 0.6), 0, 1);
  mixed(g, age, (m) => {
    if (plain < 1) run(strip(m, px, many));
    if (plain) { const part = g.globalAlpha; g.globalAlpha = part * plain, run(distant(m, px, many)), g.globalAlpha = part; }
  });
}
/** How high, in the screen's dots, a coin must be drawn to show its sign. */
const PLAIN = 20;
/** The whole canvas full of coins of one age, but for the rows that end above `hidden`. @param {CanvasRenderingContext2D} g @param {Age} age @param {number} size @param {number} x @param {number} y @param {number} far @param {number} hidden */
export function field(g, age, size, x, y, far, hidden) { for (const row of rowsOf(g, size, x, y, far)) if (row.at + row.s * row.u > hidden) lay(g, age, row, row.first - 1, row.last - row.first + 3); }

/** The place a coin has left: a round bed pressed into the ground, in shade under its upper edge, its lower edge catching the light. @param {CanvasRenderingContext2D} g @param {number} size @param {number} x @param {number} y @param {boolean} dark the page's ground */
export function hole(g, size, x, y, dark) {
  const r = size / 2, bed = g.createLinearGradient(x - r * 0.7, y - r * 0.7, x + r * 0.7, y + r * 0.7), under = g.createRadialGradient(x + r * 0.13, y + r * 0.17, r * 0.72, x + r * 0.05, y + r * 0.07, r * 1.08), lip = g.createLinearGradient(x - r * 0.6, y - r, x + r * 0.6, y + r);
  bed.addColorStop(0, dark ? "#1b2422" : "#a9b1aa"), bed.addColorStop(1, dark ? "#3d4a46" : "#d3d9d2");
  under.addColorStop(0, "#0000"), under.addColorStop(1, dark ? "#000c" : "#0007");
  lip.addColorStop(0, "#0008"), lip.addColorStop(0.45, "#0000"), lip.addColorStop(0.62, "#fff0"), lip.addColorStop(1, dark ? "#ffffff70" : "#fff");
  g.save(), g.beginPath(), g.arc(x, y, r, 0, 7);
  g.globalCompositeOperation = "destination-out", g.fill(), g.globalCompositeOperation = "source-over";
  g.fillStyle = bed, g.fill(), g.fillStyle = under, g.fill(), g.strokeStyle = lip, g.lineWidth = Math.max(1, size * 0.024), g.clip(), g.stroke(), g.restore();
}

/** `n` coins on each other, seen from a little above: `wide` across, each `thick`, standing on y. @param {CanvasRenderingContext2D} g @param {Age} age @param {number} n @param {number} wide @param {number} thick @param {number} x @param {number} y */
export function stack(g, age, n, wide, thick, x, y) {
  const [a, b, part] = metals(age), colour = (/** @type {number} */ k, /** @type {number} */ light) => `rgb(${a.edge[k].map((v, i) => Math.round((v + (b.edge[k][i] - v) * part) * light))})`;
  const r = wide / 2, flat = r * 0.3, round = g.createLinearGradient(x - r, 0, x + r, 0), top = y - flat - n * thick;
  [[0, 0, 0.62], [0.16, 0, 1.05], [0.3, 1, 1], [0.42, 0, 1.25], [0.75, 0, 0.8], [1, 0, 0.4]].forEach(([at, k, light]) => round.addColorStop(at, colour(k, light)));
  g.drawImage(shade(), x - r * 1.15, y - flat * 2.1, r * 2.6, flat * 2.6);
  for (let i = 0; i < n; i++) {
    // No hand sets them quite straight.
    const cx = x + (i === n - 1 ? 0 : (((i * 37 + n * 11) % 17) / 8 - 1) * thick * 0.26), low = y - flat - i * thick;
    g.fillStyle = round, g.beginPath(), g.ellipse(cx, low, r, flat, 0, 0, Math.PI), g.lineTo(cx - r, low - thick), g.ellipse(cx, low - thick, r, flat, 0, Math.PI, 0, true), g.closePath(), g.fill();
    g.strokeStyle = colour(0, 0.32), g.lineWidth = thick * 0.26, g.beginPath(), g.ellipse(cx, low, r, flat, 0, 0, Math.PI), g.stroke();
  }
  g.save(), g.translate(x, top), g.scale(1, 0.3), coin(g, age, wide, 0, 0, 1, 0), g.restore();
}
