// @ts-check
// The Earth drawn flat on a canvas: land, and pins standing in it. Points are unit vectors; an orthographic view of them
// is one 3x3 matrix, so a frame is a few thousand multiplications and three fills.
const RAD = Math.PI / 180, TAU = 2 * Math.PI, GOLDEN = Math.PI * (3 - Math.sqrt(5));

/** @typedef {[number, number, number]} Vector */
/** @typedef {Record<"ink" | "sea" | "land" | "lit" | "line" | "chalk" | "stem" | "lying" | "pin" | "edge", string>} Inks */

/** @returns {Vector} */
export const unit = (/** @type {number} */ lon, /** @type {number} */ lat) => [Math.cos(lat * RAD) * Math.cos(lon * RAD), Math.cos(lat * RAD) * Math.sin(lon * RAD), Math.sin(lat * RAD)];
export const dot = (/** @type {Vector} */ a, /** @type {Vector} */ b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
/** @returns {Vector} */
const cross = (/** @type {Vector} */ a, /** @type {Vector} */ b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** @returns {Vector} */
export const normal = (/** @type {Vector} */ [x, y, z]) => {
  const length = Math.hypot(x, y, z) || 1;
  return [x / length, y / length, z / length];
};
/** @returns {Vector} */
export const sum = (/** @type {Vector[]} */ all) => all.reduce(([x, y, z], v) => [x + v[0], y + v[1], z + v[2]], [0, 0, 0]);

// ── How it turns ──

/** @typedef {{ up: Vector, east: Vector, back: Vector }} Axis */
/**
 * What the globe turns on, like one on a desk. Two places far apart set it, so both come round at the same height and a
 * finger moved sideways goes from one to the other; without two such places it is the poles.
 * @returns {Axis}
 */
export function axis(/** @type {Vector} */ a = [0, 0, 1], /** @type {Vector} */ b = a) {
  const [from, to] = [normal(a), normal(b)], up = dot(from, to) < 0 ? normal(sum([from, to])) : /** @type {Vector} */ ([0, 0, 1]), east = normal(cross([1e-6, 0, 1], up));
  return { up, east, back: cross(up, east) };
}
/** How far round the axis a point is: turned by this, the globe has it in front. */
export const bearing = (/** @type {Axis} */ { east, back }, /** @type {Vector} */ v) => Math.atan2(dot(v, back), dot(v, east));
/** The view at a turn: the directions right, up and toward the reader. @returns {[Vector, Vector, Vector]} */
export function view(/** @type {Axis} */ { up, east, back }, /** @type {number} */ turn) {
  const c = Math.cos(turn), s = Math.sin(turn);
  return [
    [back[0] * c - east[0] * s, back[1] * c - east[1] * s, back[2] * c - east[2] * s],
    up,
    [east[0] * c + back[0] * s, east[1] * c + back[1] * s, east[2] * c + back[2] * s],
  ];
}
/** @returns {Vector} */
export const seen = (/** @type {Vector[]} */ [right, up, toward], /** @type {Vector} */ v) => [dot(right, v), dot(up, v), dot(toward, v)];

// ── The land ──

/**
 * Land and borders out of a world-atlas file, each as a flat run of x, y, z; a ring of land carries its country's name.
 * @param {any} topology
 */
export function land({ transform: { scale, translate }, arcs: packed, objects }) {
  /** @type {[number, number][][]} */
  const arcs = packed.map((/** @type {number[][]} */ arc) => {
    let x = 0, y = 0;
    return arc.map(([dx, dy]) => [(x += dx) * scale[0] + translate[0], (y += dy) * scale[1] + translate[1]]);
  });
  const flat = (/** @type {[number, number][]} */ points) => new Float32Array(points.flatMap(([lon, lat]) => unit(lon, lat)));
  /** @type {{ name: string, points: Float32Array }[]} */
  const rings = objects.countries.geometries.flatMap((/** @type {any} */ { type, arcs: shape, properties: { name } }) =>
    (type === "Polygon" ? shape : shape.flat()).map((/** @type {number[]} */ ring) => ({ name, points: flat(ring.flatMap((i) => (i < 0 ? arcs[~i].toReversed() : arcs[i]))) })));
  // (The map's own cut, along 180° and across the south pole, is no border.)
  const cut = (/** @type {[number, number]} */ [lon, lat]) => Math.abs(lon) > 179.9 || lat < -89.9;
  const borders = arcs.flatMap((arc) => {
    const runs = [[arc[0]]];
    for (let i = 1; i < arc.length; i++) cut(arc[i]) && cut(arc[i - 1]) ? runs.push([arc[i]]) : /** @type {[number, number][]} */ (runs.at(-1)).push(arc[i]);
    return runs.filter((run) => run.length > 1).map(flat);
  });
  return { rings, borders };
}
/** @typedef {ReturnType<typeof land>} World */

/** Sea, land and borders, a disc of radius R at x, y; the countries named in `lit` stand out from the rest. */
export function drawWorld(/** @type {CanvasRenderingContext2D} */ context, /** @type {World} */ { rings, borders }, /** @type {Vector[]} */ [right, up, toward], /** @type {[x: number, y: number, R: number]} */ [x, y, R], /** @type {Inks} */ inks, /** @type {string[]} */ lit) {
  context.beginPath();
  context.arc(x, y, R, 0, TAU);
  context.fillStyle = inks.sea;
  context.fill();
  const plain = new Path2D(), bright = new Path2D();
  for (const { name, points } of rings) {
    let inSight = false;
    for (let i = 0; i < points.length && !inSight; i += 3) inSight = toward[0] * points[i] + toward[1] * points[i + 1] + toward[2] * points[i + 2] > 0;
    if (!inSight) continue;
    const path = lit.some((country) => name.startsWith(country)) ? bright : plain;
    for (let i = 0; i < points.length; i += 3) {
      const a = points[i], b = points[i + 1], c = points[i + 2];
      let px = right[0] * a + right[1] * b + right[2] * c, py = up[0] * a + up[1] * b + up[2] * c;
      // What is round the back is held at the rim.
      if (toward[0] * a + toward[1] * b + toward[2] * c <= 0) {
        const length = Math.hypot(px, py) || 1;
        px /= length;
        py /= length;
      }
      path[i ? "lineTo" : "moveTo"](x + px * R, y - py * R);
    }
    path.closePath();
  }
  context.fillStyle = inks.land;
  context.fill(plain);
  context.fillStyle = inks.lit;
  context.fill(bright);
  context.beginPath();
  for (const points of borders) {
    let on = false;
    for (let i = 0; i < points.length; i += 3) {
      const a = points[i], b = points[i + 1], c = points[i + 2];
      if (toward[0] * a + toward[1] * b + toward[2] * c <= 0) {
        on = false;
        continue;
      }
      context[on ? "lineTo" : "moveTo"](x + (right[0] * a + right[1] * b + right[2] * c) * R, y - (up[0] * a + up[1] * b + up[2] * c) * R);
      on = true;
    }
  }
  context.strokeStyle = inks.line;
  context.lineWidth = Math.max(0.5, R / 420);
  context.stroke();
}

// ── The pins ──

/** Degrees between pins, then a pin's length and its head's radius, in globe radii. */
export const GAP = 1.15, LONG = 0.1, HEAD = 0.0086;

/** Sites spread evenly over the whole globe, GAP apart, so any two clusters hold their pins equally close and none overlaps. */
const SITES = /* @__PURE__ */ (() => {
  const count = Math.round((2 * TAU) / (GAP * RAD) ** 2);
  return Array.from({ length: count }, (_, i) => {
    const z = 1 - (2 * i + 1) / count, r = Math.sqrt(1 - z * z);
    return /** @type {Vector} */ ([r * Math.cos(i * GOLDEN), r * Math.sin(i * GOLDEN), z]);
  });
})();
/** Each asked point gets the nearest site still free, the clusters growing side by side. @returns {Vector[]} in the order asked */
export function settle(/** @type {{ key: string, at: Vector }[]} */ asked) {
  /** @type {Map<string, { queue: number[], next: number, asked: number }>} */
  const near = new Map(), taken = new Set(), settled = /** @type {Vector[]} */ ([]);
  const turns = asked.map(({ key, at }, i) => {
    const place = near.get(key) ?? { next: 0, asked: 0, queue: SITES.map((site, j) => ({ j, close: dot(site, at) })).filter(({ close }) => close > 0.5).sort((a, b) => b.close - a.close).map(({ j }) => j) };
    near.set(key, place);
    return { i, place, turn: place.asked++ };
  });
  for (const { i, place } of turns.sort((a, b) => a.turn - b.turn || a.i - b.i)) {
    while (taken.has(place.queue[place.next])) place.next++;
    const site = place.queue[place.next++];
    taken.add(site);
    settled[i] = SITES[site];
  }
  return settled;
}

/** @typedef {{ i: number, foot: [number, number], head: [number, number], z: number }} Pin  i: which it is; z: how far toward the reader */
const bead = { key: "", canvas: /** @type {HTMLCanvasElement | undefined} */ (undefined) };
/** A pin's head, drawn once per size and colour and stamped from then on. */
function beadOf(/** @type {number} */ r, /** @type {number} */ density, /** @type {Inks} */ { pin, edge }) {
  const key = [r, density, pin, edge].join();
  if (bead.canvas && key === bead.key) return bead.canvas;
  const canvas = document.createElement("canvas"), middle = Math.ceil(r * density) + 1, rim = Math.max(0.4, r * 0.2) * density, context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  canvas.width = canvas.height = middle * 2;
  context.beginPath();
  context.arc(middle, middle, r * density - rim / 2, 0, TAU);
  context.fillStyle = pin;
  context.fill();
  context.lineWidth = rim;
  context.strokeStyle = edge;
  context.stroke();
  Object.assign(bead, { key, canvas });
  return canvas;
}
/** Pins, in the order given. A stem is dark over the page and pale over the globe (`disc`: its x, y and radius). */
export function drawPins(/** @type {CanvasRenderingContext2D} */ context, /** @type {Pin[]} */ pins, /** @type {number} */ r, /** @type {Inks} */ inks, /** @type {[number, number, number] | undefined} */ disc = undefined) {
  const stems = new Path2D();
  for (const { foot, head } of pins) {
    stems.moveTo(...foot);
    stems.lineTo(...head);
  }
  context.lineCap = "round";
  context.lineWidth = Math.max(0.75, r * 0.36);
  context.strokeStyle = inks.lying;
  context.stroke(stems);
  if (disc) {
    context.save();
    context.beginPath();
    context.arc(...disc, 0, TAU);
    context.clip();
    context.strokeStyle = inks.stem;
    context.stroke(stems);
    context.restore();
  }
  const density = context.getTransform().a, stamp = beadOf(r, density, inks), half = stamp.width / density / 2;
  for (const { head: [x, y] } of pins) context.drawImage(stamp, x - half, y - half, half * 2, half * 2);
}
/** The pin being read: its head larger, ringed. */
export function drawMarked(/** @type {CanvasRenderingContext2D} */ context, /** @type {Pin} */ { head: [x, y] }, /** @type {number} */ r, /** @type {Inks} */ inks) {
  context.beginPath();
  context.arc(x, y, Math.max(7, r * 1.7), 0, TAU);
  context.fillStyle = inks.pin;
  context.fill();
  context.lineWidth = Math.max(2, r * 0.5);
  context.strokeStyle = inks.chalk;
  context.stroke();
}
