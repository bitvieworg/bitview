// @ts-check
// The glass: one profile turned round its axis, mirrored at the neck. Lengths are in bulb radii, y from the neck up.
// The sand's walls, the glass's faces and its shadow all read the same table of distances.

/** Half the glass, and its widest: what the hand and the camera need to know. */
export const HALF = 2.2, WIDE = 1.08, INNER_HALF = 2.09, NECK = 0.15;

/** @typedef {[number, number]} Point radius, height */
/** @param {Point} a @param {Point} b @param {Point} c @param {Point} d @param {number} n @returns {Point[]} */
const curve = (a, b, c, d, n = 220) => Array.from({ length: n + 1 }, (_, i) => {
  const t = i / n, s = 1 - t, w = [s * s * s, 3 * s * s * t, 3 * s * t * t, t * t * t];
  return [w[0] * a[0] + w[1] * b[0] + w[2] * c[0] + w[3] * d[0], w[0] * a[1] + w[1] * b[1] + w[2] * c[1] + w[3] * d[1]];
});
// (Its floor is wide and close to the ground: over a thick round one the sand seemed to float.)
const inner = [...curve([NECK, 0], [NECK, 0.3], [1, 0.68], [1, 1.2]), ...curve([1, 1.2], [1, 1.75], [0.99, INNER_HALF], [0.8, INNER_HALF]).slice(1), /** @type {Point} */ ([0, INNER_HALF])];
// (Thin at the neck: thick glass is a lens, and showed the little sand above as much more than its 4%.)
const outer = [...curve([0.2, 0], [0.2, 0.29], [WIDE, 0.63], [WIDE, 1.2]), ...curve([WIDE, 1.2], [WIDE, 1.8], [1.02, HALF], [0.74, HALF]).slice(1), /** @type {Point} */ ([0, HALF])];

/** How far a point is from a profile, negative inside. @param {Point[]} line @param {number} r @param {number} y */
function distance(line, r, y) {
  let best = Infinity, wall = 0;
  for (let i = 1; i < line.length; i++) {
    const [ar, ay] = line[i - 1], [br, by] = line[i], dr = br - ar, dy = by - ay;
    const t = Math.min(1, Math.max(0, ((r - ar) * dr + (y - ay) * dy) / (dr * dr + dy * dy)));
    best = Math.min(best, (ar + t * dr - r) ** 2 + (ay + t * dy - y) ** 2);
    if (y >= ay && y < by) wall = ar + (dr * (y - ay)) / dy;
  }
  return r < wall ? -Math.sqrt(best) : Math.sqrt(best);
}

/** The table: columns are radii 0 to SPAN_R, rows heights 0 to SPAN_Y; two numbers each, inside wall and outside. */
export const TABLE = { w: 96, h: 192, r: 1.3, y: 2.6 };
export function table() {
  const { w, h, r, y } = TABLE, out = new Float32Array(w * h * 2);
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
    const at = [((i + 0.5) / w) * r, ((j + 0.5) / h) * y];
    out[(j * w + i) * 2] = distance(inner, at[0], at[1]);
    out[(j * w + i) * 2 + 1] = distance(outer, at[0], at[1]);
  }
  return out;
}

/** Reads the table as the chip does, between its points. @param {Float32Array} t @param {number} r @param {number} y @param {0 | 1} which */
export function read(t, r, y, which) {
  const { w, h } = TABLE, x = Math.min(w - 1.001, Math.max(0, (r / TABLE.r) * w - 0.5)), v = Math.min(h - 1.001, Math.max(0, (Math.abs(y) / TABLE.y) * h - 0.5));
  const i = x | 0, j = v | 0, fx = x - i, fy = v - j, at = (/** @type {number} */ a, /** @type {number} */ b) => t[(b * w + a) * 2 + which];
  return (at(i, j) * (1 - fx) + at(i + 1, j) * fx) * (1 - fy) + (at(i, j + 1) * (1 - fx) + at(i + 1, j + 1) * fx) * fy;
}

/** The same, on the chip: `walls` is the table, `linear` a sampler. x is the inside wall, y the outside. */
export const WGSL = /* wgsl */ `
fn walls_at(p: vec3f) -> vec2f {
  return textureSampleLevel(walls, linear, vec2f(length(p.xz) / ${TABLE.r}, abs(p.y) / ${TABLE.y}), 0.).xy;
}
fn wall_normal(p: vec3f, which: vec2f) -> vec3f {
  let r = max(length(p.xz), 1e-4); let y = abs(p.y); let e = 0.022;
  let s = vec2f(1. / ${TABLE.r}, 1. / ${TABLE.y});
  let dr = dot(textureSampleLevel(walls, linear, vec2f(r + e, y) * s, 0.).xy - textureSampleLevel(walls, linear, vec2f(abs(r - e), y) * s, 0.).xy, which);
  let dy = dot(textureSampleLevel(walls, linear, vec2f(r, y + e) * s, 0.).xy - textureSampleLevel(walls, linear, vec2f(r, abs(y - e)) * s, 0.).xy, which);
  return normalize(vec3f(dr * p.x / r, dy * select(-1., 1., p.y > 0.), dr * p.z / r) + vec3f(0., 1e-6, 0.));
}`;
