// @ts-check
// The Earth in matter and light, on a plain canvas. Its surface is one picture (earth-first.webp, then earth.webp, the
// same four times as sharp): rows are heights along the axis
// the globe turns on, columns how far round it. Seen from the side that turning is two plain stretches, exact to the pixel:
// every column to where its bearing stands, sin(bearing), then every row to that parallel's width, cos(height). So a frame
// moves a few hundred strips of a picture and computes no pixel. The light doesn't turn: it's drawn once for a size.

import { AXIS, bearing, dot } from "./earth.js";

/** @typedef {{ sea: number[], glint: number[], sunlight: number, gloss: number, night: number[], dusk: number[], dark: number, air: number[], sun: [number, number, number], shadow: string, foot: string }} Look */
const toward = (/** @type {number[]} */ ...v) => /** @type {[number, number, number]} */ (v.map((n) => n / Math.hypot(...v)));
/** Night when the reader's device is dark, day when it's light. The sun is at the upper left, so the foot of the globe, where the labels stand, is in shade. @type {Look} */
const NIGHT = { sea: [15, 62, 80], glint: [200, 230, 226], sunlight: 0.06, gloss: 0.55, night: [3, 7, 12], dusk: [40, 20, 18], dark: 0.95, air: [122, 186, 214], sun: toward(-0.5, 0.62, 0.42), shadow: "#02101a", foot: "#040d14" };
/** @type {Look} */
const DAY = { sea: [44, 136, 150], glint: [244, 255, 250], sunlight: 0.24, gloss: 0.75, night: [8, 46, 62], dusk: [16, 62, 74], dark: 0.9, air: [226, 244, 244], sun: toward(-0.5, 0.62, 0.5), shadow: "#042836", foot: "#0b3c4b" };
const device = matchMedia("(prefers-color-scheme: dark)");
const TAU = 2 * Math.PI, NOON = [255, 248, 226];
/** A side of the small pictures the light is worked out in, then stretched: it has no edges to lose. */
const FINE = 200;
/** How far the air reaches, in radii. */
const AIR = 1.075;
/** How much of its start the Earth's picture has again past its end, as a part of the way round: a strip that crosses the two is then one piece. */
const AGAIN = 1 / 16;
const made = (/** @type {number} */ w, /** @type {number} */ h) => {
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [w, h];
  return { canvas, pen: /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")) };
};
const step = (/** @type {number} */ a, /** @type {number} */ from, /** @type {number} */ to) => {
  const t = Math.min(1, Math.max(0, (a - from) / (to - from)));
  return t * t * (3 - 2 * t);
};

/** Pictures of the light on a ball: `under` is the sea in it, `over` the night and the air, each for the square round the ball, a little past its rim. */
export function lit(/** @type {Look} */ { sea, glint, sunlight, gloss, night, dark, air, dusk, sun: [lx, ly, lz] }) {
  const under = made(FINE, FINE), over = made(FINE, FINE), a = under.pen.createImageData(FINE, FINE), b = over.pen.createImageData(FINE, FINE);
  const half = Math.hypot(lx, ly, lz + 1), [hx, hy, hz] = [lx / half, ly / half, (lz + 1) / half];
  for (let j = 0, k = 0; j < FINE; j++) for (let i = 0; i < FINE; i++, k += 4) {
    let x = ((i + 0.5) / FINE) * 2 - 1, y = 1 - ((j + 0.5) / FINE) * 2;
    const r = Math.hypot(x, y);
    if (r > 1) (x /= r), (y /= r);
    const z = Math.sqrt(Math.max(0, 1 - x * x - y * y)), day = x * lx + y * ly + z * lz, shine = Math.max(0, x * hx + y * hy + z * hz), rim = (1 - z) ** 3;
    const spot = gloss * (0.55 * shine ** 90 + 0.3 * shine ** 14), body = 0.62 + 0.5 * Math.max(0, day);
    for (let c = 0; c < 3; c++) a.data[k + c] = sea[c] * body * (1 - spot) + glint[c] * spot;
    a.data[k + 3] = 255;
    // (Night comes in over a wide dusk; the air shows at the rim where the sun is on it.)
    const warm = step(day, -0.1, 0.25) * 0.55, shade = dark * (1 - step(day, -0.15, 0.55)), haze = Math.min(1, rim * 1.1) * step(day, -0.25, 0.7) * 0.85, noon = sunlight * step(day, 0.5, 1), low = shade + noon * (1 - shade), all = haze + low * (1 - haze);
    for (let c = 0; c < 3; c++) b.data[k + c] = all ? (air[c] * haze + ((night[c] + (dusk[c] - night[c]) * warm) * shade + NOON[c] * noon * (1 - shade)) * (1 - haze)) / all : 0;
    b.data[k + 3] = all * 255;
  }
  under.pen.putImageData(a, 0, 0);
  over.pen.putImageData(b, 0, 0);
  const halo = made(2 * FINE, 2 * FINE), d = halo.pen.createImageData(2 * FINE, 2 * FINE);
  for (let j = 0, k = 0; j < 2 * FINE; j++) for (let i = 0; i < 2 * FINE; i++, k += 4) {
    const x = ((i + 0.5) / FINE - 1) * AIR, y = (1 - (j + 0.5) / FINE) * AIR, r = Math.hypot(x, y), out = Math.max(0, r - 1) / (AIR - 1);
    for (let c = 0; c < 3; c++) d.data[k + c] = air[c];
    d.data[k + 3] = out < 1 ? 255 * (0.5 * (1 - out) ** 9 + 0.22 * (1 - out) ** 2.6) * step((x * lx + y * ly) / r, -0.25, 0.75) : 0;
  }
  halo.pen.putImageData(d, 0, 0);
  return { under: under.canvas, over: over.canvas, halo: halo.canvas };
}

/** The Earth's surface (an image of earth-first.webp, then of earth.webp) and the light on it. */
export class Surface {
  drum = made(1, 1);
  look = NIGHT;
  constructor(/** @type {HTMLImageElement} */ image) {
    this.image = image;
    this.picture = this.unrolled();
    // (A small copy, to ask where land is without reading the large one back.)
    const small = made(512, 163).pen;
    small.drawImage(image, 0, 0, 512, 163);
    this.ground = small.getImageData(0, 0, 512, 163).data;
    this.light = this.relight();
  }
  /** Its picture, with its start again past its end. */
  unrolled() {
    const { image } = this, around = image.naturalWidth, { canvas, pen } = made(around * (1 + AGAIN), image.naturalHeight);
    pen.drawImage(image, 0, 0);
    pen.drawImage(image, around, 0);
    return canvas;
  }
  /** Made again, after the browser has emptied it. */
  restore() {
    [this.picture, this.drum] = [this.unrolled(), made(1, 1)];
    this.relight();
  }
  /** Whether a point of the globe is on land. */
  land(/** @type {import("./earth.js").Vector} */ v) {
    const across = Math.floor((((bearing(AXIS, v) / TAU) % 1) + 1) * 512) % 512, down = Math.min(162, Math.floor(((1 - dot(AXIS.up, v)) / 2) * 163));
    return this.ground[(down * 512 + across) * 4 + 3] > 150;
  }
  /** Lit for the device's setting. @returns {ReturnType<typeof lit>} */
  relight() {
    this.look = device.matches ? NIGHT : DAY;
    return (this.light = lit(this.look));
  }
  /** The night and the air over a globe, darker from `shade` down for what is written there: one picture for as long as its size stands, so a frame has no gradient to fill. */
  footed(/** @type {number} */ shade, /** @type {[x: number, y: number, R: number]} */ [, y, R]) {
    const { canvas, pen } = made(FINE, FINE), row = (/** @type {number} */ px) => ((px - y + R) / (2 * R)) * FINE, dark = pen.createLinearGradient(0, row(shade - 70), 0, row(shade + 30)), { foot } = this.look;
    for (const [at, strong] of /** @type {const} */ ([[0, "00"], [0.5, "80"], [1, "e0"]])) dark.addColorStop(at, foot + strong);
    pen.drawImage(this.light.over, 0, 0);
    pen.fillStyle = dark;
    pen.fillRect(0, 0, FINE, FINE);
    return canvas;
  }
}

/** The Earth, a disc of radius R at x, y of a canvas `height` high, turned so that the bearing `turn` faces the reader. `over`: the light on it, when not the plain one. */
export function drawEarth(/** @type {CanvasRenderingContext2D} */ context, /** @type {Surface} */ surface, /** @type {number} */ turn, /** @type {[x: number, y: number, R: number]} */ [x, y, R], /** @type {number} */ height, over = surface.light.over) {
  const { light } = surface, side = 2 * R, inside = new Path2D();
  inside.arc(x, y, R, 0, TAU);
  const lay = (/** @type {HTMLCanvasElement} */ picture) => {
    context.save();
    context.clip(inside);
    context.drawImage(picture, x - R, y - R, side, side);
    context.restore();
  };
  context.drawImage(light.halo, x - R * AIR, y - R * AIR, side * AIR, side * AIR);
  lay(light.under);
  // (Never inside the round clip: its rows end at the rim by themselves, and an iPhone paid more for the clip on each of a thousand than for all the rest, 12-23.)
  drawLand(context, surface, turn, [x, y, R], height);
  lay(over);
}

/** The land on it, turned. */
function drawLand(/** @type {CanvasRenderingContext2D} */ context, /** @type {Surface} */ surface, /** @type {number} */ turn, /** @type {[x: number, y: number, R: number]} */ [x, y, R], /** @type {number} */ height) {
  const { picture } = surface, density = context.getTransform().a, r = Math.round(R * density), side = 2 * r, left = Math.round(x * density) - r, top = Math.round(y * density) - r, tall = Math.min(side, Math.ceil(height * density) - top);
  if (surface.drum.canvas.width !== side || surface.drum.canvas.height !== tall) surface.drum = made(side, tall);
  const { canvas: drum, pen } = surface.drum, { height: high } = picture, around = picture.width / (1 + AGAIN);
  // The columns: the half in front, unrolled, in strips a degree and a half wide.
  pen.clearRect(0, 0, side, tall);
  // (Near the rim the picture is squeezed: read from its smaller copies, or mountains sparkle there.)
  pen.imageSmoothingQuality = "medium";
  const STRIPS = 120, from = (/** @type {number} */ i) => Math.round(r - r * Math.cos((i / STRIPS) * Math.PI));
  for (let i = 0; i < STRIPS; i++) {
    const a = from(i), b = from(i + 1);
    if (a === b) continue;
    const u = Math.asin(a / r - 1), v = Math.asin(b / r - 1), start = ((((turn + u) / TAU) % 1) + 1) % 1 * around, wide = ((v - u) / TAU) * around;
    pen.drawImage(picture, start, 0, wide, (high * tall) / side, a, 0, b - a, tall);
  }
  // The rows, two at a time where neighbours are almost as wide.
  context.setTransform(1, 0, 0, 1, 0, 0);
  for (let row = 0, rows = 1; row < tall; row += rows) {
    const s = 1 - (row + 0.5) / r;
    rows = Math.abs(s) > 0.72 ? 1 : 2;
    // (As wide as the ball where the row is nearest the rim, and half a pixel less: none stands out past it.)
    const off = Math.max(Math.abs(row - r), Math.abs(row + rows - r)), half = Math.sqrt(Math.max(0, (r - 0.5) ** 2 - off * off));
    if (half) context.drawImage(drum, 0, row, side, rows, left + r - half, top + row, 2 * half, rows);
  }
  context.setTransform(density, 0, 0, density, 0, 0);
}

// ── The pins ──

/** @typedef {{ up: number, foot: [number, number], head: [number, number], z: number, stands: number, lacquer?: Lacquer }} Pin  up: how far it has risen, 0 to 1; stands: how much of its length shows, less near the rim */
/** Lacquers, each: where the light falls, its own colour, its shade, and the far side. */
export const LACQUER = { orange: ["#ffd9a0", "#ff9420", "#d9560a", "#7a2602"], blue: ["#cdeeff", "#3aa5dd", "#0f6da8", "#06304f"], green: ["#e4f7c4", "#7fbf3f", "#3f8420", "#173c0c"], stone: ["#f1f3ee", "#a9b3ae", "#74807b", "#39423f"] };
/** @typedef {string[]} Lacquer */
const beads = /** @type {Map<string, HTMLCanvasElement>} */ (new Map());
/** Everything stamped is drawn again: the browser may have emptied it (WebKit, when its graphics process ends). */
const forget = () => beads.clear();
/** One canvas that is always full, as large as those the browser keeps where it keeps the pictures. */
const { pen: full } = made(160, 160), fill = () => full.fillRect(0, 0, 160, 160);
fill();
/** Whether the browser has emptied every canvas since this was last asked: WebKit does, without a word, when its graphics process ends (a tab that waited on an iPhone). */
export function lost() {
  const gone = !full.getImageData(80, 80, 1, 1).data[3];
  if (gone) fill(), forget();
  return gone;
}
/** A pin's head, a ball of lacquer in the same light, drawn once per size and stamped from then on. */
function bead(/** @type {number} */ r, /** @type {number} */ density, /** @type {Lacquer} */ lacquer) {
  const key = `${r} ${density} ${lacquer[1]}`;
  let canvas = beads.get(key);
  if (canvas) return canvas;
  const middle = Math.ceil(r * density) + 1, q = r * density, { canvas: drawn, pen } = made(middle * 2, middle * 2), ball = pen.createRadialGradient(middle - q * 0.36, middle - q * 0.4, q * 0.05, middle - q * 0.1, middle - q * 0.12, q * 1.2);
  for (const [at, colour] of /** @type {[number, string][]} */ ([0, 0.34, 0.74, 1].map((at, i) => [at, lacquer[i]]))) ball.addColorStop(at, colour);
  pen.beginPath();
  pen.arc(middle, middle, q, 0, TAU);
  pen.fillStyle = ball;
  pen.fill();
  const spark = pen.createRadialGradient(middle - q * 0.38, middle - q * 0.42, 0, middle - q * 0.38, middle - q * 0.42, q * 0.34);
  spark.addColorStop(0, "#fffdf4");
  spark.addColorStop(0.35, "#fff6dcc0");
  spark.addColorStop(1, "#fff0c800");
  pen.fillStyle = spark;
  pen.fill();
  beads.set(key, drawn);
  return drawn;
}
/** The shade under each bunch of pins, on the ground down to the right of its foot. */
export function drawShade(/** @type {CanvasRenderingContext2D} */ context, /** @type {(Pin & { name: string })[]} */ pins, /** @type {number} */ r) {
  for (const [{ foot: [x, y], stands }, n] of new Map(pins.map((pin) => [pin.name, /** @type {const} */ ([pin, pins.filter(({ name }) => name === pin.name).length])])).values()) {
    const wide = r * (3 + 1.7 * Math.sqrt(n)) * stands, dark = context.createRadialGradient(0, 0, 0, 0, 0, wide);
    if (!wide) continue;
    dark.addColorStop(0, "#1c130c90");
    dark.addColorStop(0.6, "#1c130c48");
    dark.addColorStop(1, "#1c130c00");
    context.save();
    context.translate(x + wide * 0.35, y + wide * 0.2);
    context.scale(1, 0.72);
    context.fillStyle = dark;
    context.fillRect(-wide, -wide, 2 * wide, 2 * wide);
    context.restore();
  }
}
/** A country's outline on the globe, where it faces the reader: at the very rim it would be a stroke along it. */
export function drawOutline(/** @type {CanvasRenderingContext2D} */ context, /** @type {[x: number, y: number, z: number][]} */ round, /** @type {string} */ ink, /** @type {string} */ halo) {
  const EDGE = 0.06, line = new Path2D();
  round.forEach(([x, y, z], i) => z > EDGE && (i && round[i - 1][2] > EDGE ? line.lineTo(x, y) : line.moveTo(x, y)));
  context.lineJoin = "round";
  for (const [wide, colour] of /** @type {const} */ ([[3.4, halo], [1.3, ink]])) {
    context.lineWidth = wide;
    context.strokeStyle = colour;
    context.stroke(line);
  }
}
/** A stem's width, in heads' radii. */
const STEM = 0.55;
/** Pins, in the order given, each in its own lacquer or all in one. */
export function drawPins(/** @type {CanvasRenderingContext2D} */ context, /** @type {Pin[]} */ pins, /** @type {number} */ r, /** @type {string} */ stem, lacquer = LACQUER.orange) {
  const stems = new Path2D();
  for (const { foot, head } of pins) {
    stems.moveTo(...foot);
    stems.lineTo(...head);
  }
  context.lineCap = "round";
  context.lineWidth = Math.max(0.6, r * STEM);
  context.strokeStyle = stem;
  context.stroke(stems);
  const density = context.getTransform().a;
  for (const { up, head: [x, y], lacquer: own = lacquer } of pins) {
    const stamp = bead(r, density, own), k = (stamp.width / density / 2) * Math.min(1, up * 2);
    context.drawImage(stamp, x - k, y - k, k * 2, k * 2);
  }
}
/** One ball of lacquer. (Drawn once a half pixel of size, and stretched to the size between.) */
export function drawBead(/** @type {CanvasRenderingContext2D} */ context, /** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ r, lacquer = LACQUER.orange) {
  const stamp = bead(Math.max(1, Math.round(r * 2) / 2), context.getTransform().a, lacquer), half = (r * stamp.width) / (stamp.width - 2);
  context.drawImage(stamp, x - half, y - half, half * 2, half * 2);
}
// ── The last screen’s stem ──

/** @typedef {{ x: number, y: number, r: number, lacquer?: Lacquer }} Bead */
/** @typedef {{ foot: [number, number], tip: number, strong: number, beads: Bead[] }} Stem  tip: how high up the canvas it ends */
/** Stems, each with its beads on it, the lowest first; and at its foot a soft dark where it goes into the ground. */
export function drawStems(/** @type {CanvasRenderingContext2D} */ context, /** @type {Stem[]} */ stems, /** @type {string} */ ink, /** @type {string} */ dark) {
  for (const { foot: [x, y], tip, strong, beads } of stems) {
    const wide = Math.max(5, beads[0].r), ground = context.createRadialGradient(0, 0, 0, 0, 0, wide);
    ground.addColorStop(0, dark);
    ground.addColorStop(1, "#0000");
    context.save();
    context.globalAlpha = strong;
    context.translate(x, y);
    context.scale(1, 0.42);
    context.fillStyle = ground;
    context.fillRect(-wide, -wide, wide * 2, wide * 2);
    context.restore();
    context.save();
    context.globalAlpha = strong;
    Object.assign(context, { lineCap: "round", lineWidth: 2.4, strokeStyle: ink });
    context.beginPath();
    context.moveTo(x, y);
    context.lineTo(x, tip);
    context.stroke();
    context.restore();
    for (const { x, y, r, lacquer } of beads) drawBead(context, x, y, r, lacquer);
  }
}
