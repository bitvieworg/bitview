// What the two drawings of salt share, heaps (salt.mjs) and grains (grains.mjs): the light, the chance, and a picture's way from a ray to its pixels.

/**
 * The rows y0 to y1 of a picture, spp rays a pixel.
 * @param {any} c the camera and its light
 * @param {number} y0 @param {number} y1
 * @param {(light: { col: Record<string, number[]>, sun: number[], lum: number[], rnd: () => number, sum: Float64Array }) => (dx: number, dy: number, dz: number) => void} make
 *   gives what adds to `sum` the light a ray sees, by the way it looks; to its fourth place how much of the ray ends on salt, where the picture is to lie on other ground (c.clear)
 */
export function expose(c, y0, y1, make) {
  const lin = (/** @type {string} */ h) => [1, 3, 5].map((i) => (parseInt(h.slice(i, i + 2), 16) / 255) ** 2.2), col = Object.fromEntries(Object.entries(c.colors).map(([k, v]) => [k, lin(v)]));
  const l = Math.hypot(...c.sun), sun = c.sun.map((/** @type {number} */ v) => v / l), lum = c.sunC.map((/** @type {number} */ s, /** @type {number} */ i) => s * sun[1] + c.skyC[i]); // bare ground's light: it comes out as the page's own ground
  let seed = 1234567 + y0 * 7919;
  const rnd = () => { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return (seed >>> 0) / 4294967296; };
  const sum = new Float64Array(4), ray = make({ col, sun, lum, rnd, sum });
  const cp = Math.cos(c.pitch), sp = Math.sin(c.pitch), f = c.h / 2 / Math.tan(c.fov / 2), W = Math.round(c.w * c.dpr), n = c.spp, parts = c.clear ? 4 : 3;
  const out = new Uint8Array(W * (y1 - y0) * parts), seen = (/** @type {number} */ v) => Math.min(1, v) ** (1 / 2.2);
  for (let py = y0; py < y1; py++) for (let px = 0; px < W; px++) {
    sum.fill(0);
    for (let s = 0; s < n; s++) {
      const jx = (px + (s + rnd()) / n) / c.dpr - c.w * c.cx, jy = c.h * c.cy - c.top - (py + rnd()) / c.dpr;
      const dy = jy * cp - f * sp, dz = f * cp + jy * sp, d = Math.hypot(jx, dy, dz);
      ray(jx / d, dy / d, dz / d);
    }
    const o = ((py - y0) * W + px) * parts;
    if (!c.clear) { for (let i = 0; i < 3; i++) out[o + i] = Math.round(255 * seen(sum[i] / n)); continue; }
    // As clear as it can be and still look the same on its ground: all of the salt, and of the shade what the ground lacks there.
    const over = [0, 1, 2].map((i) => [seen(sum[i] / n), seen(col.ground[i])]), a = Math.min(1, Math.max(sum[3] / n, ...over.map(([v, g]) => 1 - v / g))), whole = Math.round(255 * a) / 255;
    if (whole < 0.012) continue; // (chance, on bare ground)
    over.forEach(([v, g], i) => (out[o + i] = Math.round(255 * Math.max(0, Math.min(1, (v - g * (1 - whole)) / whole)))));
    out[o + 3] = Math.round(255 * whole);
  }
  return out;
}
