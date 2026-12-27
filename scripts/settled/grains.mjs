// One hundred dollars from as near as an eye goes: eighty white grains and twenty orange ones, large enough to be counted. Lengths in millimetres.

/** A small, fixed run of chance, so that every part of a picture has the same grains. */
const chance = (s) => () => ((s = (s * 16807) % 2147483647) / 2147483647);

/** n grains lying loose in an ellipse around a spot, in one layer, so that they can be counted. */
const loose = (n, { x, z, rx, rz }, colour, r) => {
  const put = [];
  for (let tries = 0; put.length < n; tries++) {
    const a = r() * 6.2832, d = Math.sqrt(r()) * (1 + tries / 2e5), px = x + Math.cos(a) * d * rx, pz = z + Math.sin(a) * d * rz;
    if (put.some((o) => Math.hypot(o.x - px, o.z - pz) < 1.24)) continue;
    const t = r() * 6.2832, h = 0.36 + r() * 0.13, w = h * (0.85 + r() * 0.35), b = h * (0.85 + r() * 0.35); // a cube of 0.7 to 1, half of it here
    const n0 = [r() < 0.5 ? -1 : 1, 0.5 + r() * 0.9, r() < 0.5 ? -1 : 1], l = Math.hypot(...n0), cut = n0.map((v) => v / l); // the way its broken corner looks
    put.push({ x: px, z: pz, a: w, b, h, c: Math.cos(t), s: Math.sin(t), colour, cut, at: (Math.abs(cut[0]) * w + cut[1] * h + Math.abs(cut[2]) * b) * (0.72 + r() * 0.3) });
  }
  return put;
};

/** @param {any} c @param {number} y0 @param {number} y1 */
export function grains(c, y0, y1) {
  const r = chance(41), G = c.grains;
  const all = [...loose(80, G.back, "salt", r), ...loose(20, G.gone, "orange", r)];
  const lin = (h) => [1, 3, 5].map((i) => (parseInt(h.slice(i, i + 2), 16) / 255) ** 2.2);
  const col = Object.fromEntries(Object.entries(c.colors).map(([k, v]) => [k, lin(v)]));
  const L = c.sun, ll = Math.hypot(...L), sun = L.map((v) => v / ll), { sunC, skyC } = c;
  const lum = sunC.map((s, i) => s * sun[1] + skyC[i]);
  const cp = Math.cos(c.pitch), sp = Math.sin(c.pitch), f = c.h / 2 / Math.tan(c.fov / 2), W = Math.round(c.w * c.dpr), n = c.spp;
  let seed = 987654 + y0 * 7919;
  const rnd = () => { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return (seed >>> 0) / 4294967296; };

  let T = 0, N = [0, 1, 0], A = col.ground, what = 0; // where a ray ended, on what: 0 nothing, 1 ground, 2 grain
  const cast = (ox, oy, oz, dx, dy, dz, max) => {
    T = max; what = 0;
    if (dy < 0) { const t = -oy / dy; if (t < T) { T = t; what = 1; N = [0, 1, 0]; A = col.ground; } }
    // the grains lie under one millimetre: only that slice of the ray can meet one
    let lo = 0, hi = T; if (dy !== 0) { const a = (0 - oy) / dy, b = (1.02 - oy) / dy; lo = Math.max(0, Math.min(a, b)); hi = Math.min(T, Math.max(a, b)); } else if (oy > 1.02) hi = -1;
    if (lo >= hi) return what > 0;
    const ax = ox + dx * lo, az = oz + dz * lo, bx = ox + dx * hi, bz = oz + dz * hi, ux = bx - ax, uz = bz - az, uu = ux * ux + uz * uz || 1e-9;
    for (const g of all) {
      const k = Math.max(0, Math.min(1, ((g.x - ax) * ux + (g.z - az) * uz) / uu)), ex = ax + ux * k - g.x, ez = az + uz * k - g.z;
      if (ex * ex + ez * ez > 0.72) continue;
      const px = (ox - g.x) * g.c + (oz - g.z) * g.s, pz = (oz - g.z) * g.c - (ox - g.x) * g.s, qx = dx * g.c + dz * g.s, qz = dz * g.c - dx * g.s, py = oy - g.h;
      const i1 = (-g.a - px) / qx, i2 = (g.a - px) / qx, j1 = (-g.h - py) / dy, j2 = (g.h - py) / dy, k1 = (-g.b - pz) / qz, k2 = (g.b - pz) / qz;
      let t0 = Math.max(Math.min(i1, i2), Math.min(j1, j2), Math.min(k1, k2)), t1 = Math.min(Math.max(i1, i2), Math.max(j1, j2), Math.max(k1, k2)), broken = false;
      const C = g.cut, qn = qx * C[0] + dy * C[1] + qz * C[2], tc = (g.at - (px * C[0] + py * C[1] + pz * C[2])) / qn; // the broken corner
      if (qn < 0 && tc > t0) { t0 = tc; broken = true; } else if (qn > 0 && tc < t1) t1 = tc;
      if (t0 > t1 || t0 < 1e-3 || t0 >= T) continue;
      T = t0; what = 2; A = col[g.colour];
      // edges a little worn: the normal leans over where two faces meet
      const lx = (px + qx * t0) / g.a, ly = (py + dy * t0) / g.h, lz = (pz + qz * t0) / g.b, w = 9;
      let mx = Math.sign(lx) * Math.abs(lx) ** w, my = Math.sign(ly) * Math.abs(ly) ** w, mz = Math.sign(lz) * Math.abs(lz) ** w;
      if (broken) { mx = C[0] + mx * 0.2; my = C[1] + my * 0.2; mz = C[2] + mz * 0.2; }
      const l = Math.hypot(mx, my, mz);
      N = [(mx * g.c - mz * g.s) / l, my / l, (mz * g.c + mx * g.s) / l];
    }
    return what > 0;
  };

  const out = new Uint8Array(W * (y1 - y0) * 3), focus = G.focus;
  for (let py = y0; py < y1; py++) for (let px = 0; px < W; px++) {
    let R0 = 0, G0 = 0, B0 = 0;
    for (let s = 0; s < n; s++) {
      const jx = (px + (s + rnd()) / n) / c.dpr - c.w * c.cx, jy = c.h * c.cy - (py + rnd()) / c.dpr;
      let dx = jx, dy = jy * cp - f * sp, dz = f * cp + jy * sp; const l = Math.hypot(dx, dy, dz); dx /= l; dy /= l; dz /= l;
      // a lens this near blurs what isn't at the grains' distance
      const an = rnd() * 6.2832, ra = Math.sqrt(rnd()) * G.lens, ox = Math.cos(an) * ra, v = Math.sin(an) * ra, oy = c.eye + v * cp, oz = v * sp, fd = focus / (dz * cp - dy * sp);
      let ex = dx * fd - ox, ey = c.eye + dy * fd - oy, ez = dz * fd - oz; const el = Math.hypot(ex, ey, ez); ex /= el; ey /= el; ez /= el;
      if (!cast(ox, oy, oz, ex, ey, ez, 900)) { R0 += col.ground[0]; G0 += col.ground[1]; B0 += col.ground[2]; continue; }
      const m = what, M = N, C = A, x = ox + ex * T, y = oy + ey * T, z = oz + ez * T, o = 0.02;
      const wide = 0.09, sx = sun[0] + (rnd() - 0.5) * wide, sy = sun[1] + (rnd() - 0.5) * wide, sz = sun[2] + (rnd() - 0.5) * wide, sl = Math.hypot(sx, sy, sz);
      const nl = Math.max(0, M[0] * sun[0] + M[1] * sun[1] + M[2] * sun[2]);
      let lit = 0; if (nl > 0 && !cast(x + M[0] * o, y + M[1] * o, z + M[2] * o, sx / sl, sy / sl, sz / sl, 200)) lit = nl;
      const u = rnd() * 6.2832, w = rnd() * 2 - 1, q = Math.sqrt(1 - w * w);
      let hx = M[0] + q * Math.cos(u), hy = M[1] + w, hz = M[2] + q * Math.sin(u); const hl = Math.hypot(hx, hy, hz) || 1; hx /= hl; hy /= hl; hz /= hl;
      let a = skyC;
      if (cast(x + M[0] * o, y + M[1] * o, z + M[2] * o, hx, hy, hz, 60)) { const b = A, k = what === 2 ? 0.75 : 0.55; a = [0, 1, 2].map((i) => b[i] * (sunC[i] * k + skyC[i] * 0.5)); }
      // salt lets light through: a grain in its own shade still glows, and a face turned to the sun shines
      const through = m === 2 ? 0.12 : 0;
      const rn = ex * M[0] + ey * M[1] + ez * M[2], rx = ex - 2 * rn * M[0], ry = ey - 2 * rn * M[1], rz = ez - 2 * rn * M[2];
      const shine = lit > 0 && m === 2 ? 0.35 * Math.max(0, rx * sun[0] + ry * sun[1] + rz * sun[2]) ** 30 : 0;
      const g = m === 1 ? 1 : c.gain, V = [0, 1, 2].map((i) => Math.min(1.1, (C[i] * (sunC[i] * (lit + through) + a[i]) * g + shine) / (m === 1 ? lum[i] : 1)));
      R0 += V[0]; G0 += V[1]; B0 += V[2];
    }
    const o = ((py - y0) * W + px) * 3, q = (v) => Math.round(255 * Math.min(1, v / n) ** (1 / 2.2));
    out[o] = q(R0); out[o + 1] = q(G0); out[o + 2] = q(B0);
  }
  return { out, orange: 0, salt: 0 };
}
