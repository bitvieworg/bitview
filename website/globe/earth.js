// @ts-check
// Where things are on the globe, how it turns, and where pins stand. Points are unit vectors; seen from far away, a turn is
// one 3x3 matrix.
const RAD = Math.PI / 180, TAU = 2 * Math.PI;
/** The turn from one point to the next that spreads any number of them evenly. */
export const GOLDEN = Math.PI * (3 - Math.sqrt(5));

/** @typedef {[number, number, number]} Vector */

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
/** What the globe turns on, tilted like a desk globe's: China and the United States come round at about the same height, in the middle of the screen's. The surface's picture is drawn for it. @type {Axis} */
export const AXIS = (() => {
  const up = unit(8, 75), east = normal(cross([0, 0, 1], up));
  return { up, east, back: cross(up, east) };
})();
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

// ── The pins ──

/** A pin's length and its head's radius, in globe radii. */
export const LONG = 0.1, HEAD = 0.0205;
/**
 * Where a country's bunch has its foot. We look from over the equator, so a pin's head is seen north of its foot: the foot
 * stands as far south of the middle of the country's places as brings the heads over that middle, at every turn, and never
 * more than half way to the southernmost of them.
 * @returns {Vector}
 */
export function footOf(/** @type {Vector[]} */ places) {
  const { up } = AXIS, middle = normal(sum(places)), high = dot(up, middle), low = Math.max(high / (1 + LONG), (high + Math.min(...places.map((v) => dot(up, v)))) / 2);
  const k = Math.sqrt((1 - low * low) / (1 - high * high));
  return /** @type {Vector} */ (middle.map((n, i) => (n - up[i] * high) * k + up[i] * low));
}
