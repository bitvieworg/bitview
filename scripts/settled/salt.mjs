// Draws the salt: every dollar one grain, 1 mm³ with its air, so a trillion is a heap of 1,000 m³.
// bun salt.mjs SHOTS NAME DIR: the picture NAME of the cameras in the file SHOTS (draw.mjs writes it from shots.mjs), into DIR as WebP. PARTS=8 workers.
import { deflateSync } from "node:zlib";
import { grains } from "./grains.mjs";

const TAN = 0.6745; // salt rests at 34 degrees
/** A heap of v cubic metres: its radius and height in metres. @param {number} v */
export const heapOf = (v) => { const r = Math.cbrt((3 * v) / (Math.PI * TAN)); return { r, h: r * TAN }; };

/** The picture's pixels: `top` CSS pixels of bare ground are left off above the furthest heaps, since the words stand there. @param {any} c */
export const size = (c) => ({ w: Math.round(c.w * c.dpr), h: Math.round((c.h - c.top) * c.dpr) });

/** @param {any} c */
export function camera(c) {
  const cp = Math.cos(c.pitch), sp = Math.sin(c.pitch), f = c.h / 2 / Math.tan(c.fov / 2);
  /** world to picture, in CSS pixels */
  const project = (x, y, z) => {
    const dy = y - c.eye, dz = z - (c.ez ?? 0);
    const zc = dz * cp - dy * sp, yc = dy * cp + dz * sp;
    return { x: c.w * c.cx + (x * f) / zc, y: c.h * c.cy - (yc * f) / zc, s: f / zc, zc };
  };
  return { project, f, cp, sp };
}

/** @param {any} c */
export function scene(c) {
  const full = heapOf(1000), { project, f, cp, sp } = camera(c);
  const part = c.total % 1;
  const S = 24.2, R = S * 0.866, x1 = c.x1 ?? c.x0, z1 = c.z1 ?? c.z0; // the field may stand further back than the heap in front
  // the places in view, nearest first; each heap whole inside the picture
  const spots = [];
  for (let j = 1; j < 80; j++) for (let i = -40; i <= 40; i++) {
    const x = x1 + (i + (j & 1) * 0.5) * S, z = z1 + j * R;
    const a = project(x - full.r, 0, z), b = project(x + full.r, 0, z);
    if (a.x < c.edge || b.x > c.w - c.edge || (c.bare && a.x < c.bare.x && a.y > c.bare.y)) continue; // bare: the ground left of it and under it stays empty, for words
    spots.push({ x, z });
  }
  spots.sort((a, b) => a.z - b.z || Math.abs(a.x) - Math.abs(b.x));
  const heaps = [];
  // in front: the trillion being filled, and at its foot the one after it
  const now = { x: c.x0, z: c.z0 }, next = { x: c.x0 + 11.5, z: c.z0 - 7.5 }, rest = spots.slice(0, c.one ? c.place : c.place - 1); // c.one: the heap in front is none of the field's, and holds that much
  // the orange ones stand together around a spot in the field, so that nearness doesn't flatter them; without one, in front
  if (c.isle) rest.sort((a, b) => Math.hypot(a.x - c.isle.x, a.z - c.isle.z) - Math.hypot(b.x - c.isle.x, b.z - c.isle.z));
  const least = c.least, lw = Math.floor(least), lp = least - lw;
  if (c.one) heaps.push({ ...now, v: c.one, cap: 0 });
  else if (c.total >= c.place) { heaps.push({ ...now, v: 1000, cap: 0 }); const p = (c.total - c.place) * 1000; if (p > 0) heaps.push({ ...next, v: p, cap: 0 }); }
  else heaps.push({ ...now, v: part * 1000, cap: 0 });
  rest.forEach((at, k) => heaps.push({ ...at, v: c.one && c.total < c.place && k === rest.length - 1 ? part * 1000 : 1000, cap: k < lw ? 1 : k === lw ? lp : 0, ghost: c.ghost }));
  if (c.only) heaps.splice(0, heaps.length, ...c.only.map((o) => ({ cap: 0, ...o })));
  for (const h of heaps) Object.assign(h, heapOf(h.v), { capY: 0 });
  for (const h of heaps) h.capY = h.cap === 1 ? -1 : h.cap ? h.h * (1 - Math.cbrt(h.cap)) : 1e9;
  if (c.block) { const b = heapOf(c.block.v); heaps.push({ x: c.block.x, z: c.block.z, v: c.block.v, ...b, cap: 0, capY: 1e9 }); }
  return { heaps, project, f, cp, sp };
}

// value noise
const perm = new Uint8Array(512), grad = new Float64Array(256);
{ let s = 7; const r = () => ((s = (s * 16807) % 2147483647) / 2147483647); const p = [...Array(256).keys()]; for (let i = 255; i > 0; i--) { const j = (r() * (i + 1)) | 0; [p[i], p[j]] = [p[j], p[i]]; } for (let i = 0; i < 512; i++) perm[i] = p[i & 255]; for (let i = 0; i < 256; i++) grad[i] = r() * 2 - 1; }
function noise(x, y) {
  const xi = Math.floor(x), yi = Math.floor(y), a = x - xi, b = y - yi;
  const u = a * a * (3 - 2 * a), v = b * b * (3 - 2 * b), X = xi & 255, Y = yi & 255;
  const A = perm[X] + Y, B = perm[X + 1] + Y;
  const p = grad[perm[A & 511]], q = grad[perm[B & 511]], r = grad[perm[(A + 1) & 511]], s = grad[perm[(B + 1) & 511]];
  return p + (q - p) * u + (r - p) * v + (p - q - r + s) * u * v;
}

/** @param {any} c @param {number} y0 @param {number} y1 */
export function render(c, y0, y1) {
  const sc = scene(c), { heaps, f, cp, sp } = sc;
  const CELL = 12, G0 = -700, GN = 128; // which heaps can touch a square of ground
  const cells = Array.from({ length: GN * GN }, () => /** @type {any[]} */ ([]));
  for (const h of heaps) for (let gx = Math.floor((h.x - h.r - 1 - G0) / CELL); gx <= (h.x + h.r + 1 - G0) / CELL; gx++) for (let gz = Math.floor((h.z - h.r - 1) / CELL); gz <= (h.z + h.r + 1) / CELL; gz++) if (gx >= 0 && gx < GN && gz >= 0 && gz < GN) cells[gz * GN + gx].push(h);
  let hit = null; // the heap under the last height asked for
  const height = (x, z, fine) => {
    const gx = ((x - G0) / CELL) | 0, gz = (z / CELL) | 0;
    hit = null;
    if (gx < 0 || gz < 0 || gx >= GN || gz >= GN || z < 0) return 0;
    const list = cells[gz * GN + gx];
    let best = 0;
    for (let i = 0; i < list.length; i++) {
      const h = list[i], dx = x - h.x, dz = z - h.z, d2 = dx * dx + dz * dz, lim = h.r + 0.6;
      if (d2 > lim * lim) continue;
      const t = 0.05 * h.h, soft = Math.sqrt(d2 + t * t * 2);
      const k = Math.min(1, h.h / 5);
      let y = h.h - TAN * soft + t * 0.6;
      const n = noise(x * 0.35 + h.x, z * 0.35 + h.z);
      y += k * 0.34 * n * Math.min(1, Math.sqrt(d2) / (h.r * 0.4)); // slumps
      if (fine > 0) { const u = x * 0.8 + z * 0.6, v = z * 0.8 - x * 0.6; y += (noise(x * 1.3, z * 1.3) * 0.07 + noise(u * 3.1, v * 3.1) * 0.035 + noise(x * 8.3 + v, z * 8.3) * 0.014) * fine * k; }
      if (y > best) { best = y; hit = h; }
    }
    return best;
  };
  // the person, 1.75 m: rounded bars, distance to them
  const P = c.person, cap = (x, y, z, ax, ay, az, bx, by, bz, ra, rb) => {
    const ux = bx - ax, uy = by - ay, uz = bz - az, vx = x - ax, vy = y - ay, vz = z - az;
    const t = Math.max(0, Math.min(1, (vx * ux + vy * uy + vz * uz) / (ux * ux + uy * uy + uz * uz)));
    const wx = vx - ux * t, wy = vy - uy * t, wz = vz - uz * t;
    return Math.sqrt(wx * wx + wy * wy + wz * wz) - (ra + (rb - ra) * t);
  };
  let pm = 0;
  const man = (x, y, z) => {
    x -= P.x; z -= P.z;
    // a coat in one soft shape, its arms part of it; seen from behind, so the head is hair, and under it a neck
    const soft = (a, b, k) => { const h = Math.max(0, k - Math.abs(a - b)) / k; return Math.min(a, b) - h * h * k * 0.25; };
    let d = Math.min(cap(x, y, z, -0.1, 0.05, 0, -0.09, 0.8, 0, 0.07, 0.1), cap(x, y, z, 0.11, 0.05, 0.02, 0.09, 0.8, 0, 0.07, 0.1)), m = 1;
    let e = soft(cap(x, y, z, 0, 0.72, 0, 0, 1.3, 0, 0.215, 0.165), cap(x, y, z, -0.1, 1.36, 0, 0.1, 1.36, 0, 0.1, 0.1), 0.12);
    e = soft(e, Math.min(cap(x, y, z, -0.19, 1.34, 0, -0.27, 0.84, 0.02, 0.075, 0.06), cap(x, y, z, 0.19, 1.34, 0, 0.27, 0.84, 0.02, 0.075, 0.06)), 0.07); if (e < d) { d = e; m = 2; }
    e = cap(x, y, z, 0, 1.42, 0, 0, 1.52, 0, 0.055, 0.055); if (e < d) { d = e; m = 3; }
    e = cap(x, y, z, 0, 1.6, 0, 0, 1.645, 0, 0.1, 0.105); if (e < d) { d = e; m = 4; }
    pm = m; return d;
  };
  const L = c.sun, ll = Math.hypot(...L), lx = L[0] / ll, ly = L[1] / ll, lz = L[2] / ll;
  let hx = 0, hy = 0, hz = 0, hm = 0; // where a ray ended and on what: 0 nothing, 1 ground, 2 heap, 3 person
  const TOP = 8.4, EZ = c.ez ?? 0, FOOT = 1 / (f * c.dpr); // what a pixel covers, a metre away
  const march = (ox, oy, oz, dx, dy, dz, max, fine, person) => {
    let t = 0.02, tm = Infinity;
    if (person && P) { // the person's box first
      const bx = ox - P.x, bz = oz - P.z, a = dx * dx + dz * dz, b = bx * dx + bz * dz, q = b * b - a * (bx * bx + bz * bz - 0.3);
      if (q > 0) { let s = Math.max(0.01, (-b - Math.sqrt(q)) / a); const end = (-b + Math.sqrt(q)) / a; while (s < end) { const d = man(ox + dx * s, oy + dy * s, oz + dz * s); if (d < 0.004) { tm = s; break; } s += d; } }
    }
    if (oy > TOP) { if (dy >= 0) { if (tm < max) { t = tm; hm = 3; hx = ox + dx * t; hy = oy + dy * t; hz = oz + dz * t; return true; } hm = 0; return false; } t = (oy - TOP) / -dy; }
    const slope = 1 / (Math.abs(dy) + 0.86 * Math.hypot(dx, dz));
    for (let i = 0; i < 220; i++) {
      const x = ox + dx * t, y = oy + dy * t, z = oz + dz * t;
      if (t > tm) break;
      if (t > max || (dy > 0 && y > TOP)) { if (tm < Infinity) break; hm = 0; return false; }
      const g = y - height(x, z, fine);
      if (g < FOOT * t + 0.003) { hx = x; hy = y; hz = z; hm = hit ? 2 : 1; return true; }
      t += g * slope;
    }
    if (tm < Infinity) { hx = ox + dx * tm; hy = oy + dy * tm; hz = oz + dz * tm; hm = 3; return true; }
    hm = 0; return false;
  };
  const lin = (h) => [1, 3, 5].map((i) => (parseInt(h.slice(i, i + 2), 16) / 255) ** 2.2);
  const col = Object.fromEntries(Object.entries(c.colors).map(([k, v]) => [k, lin(v)]));
  const sunC = c.sunC, skyC = c.skyC, W = size(c).w, n = c.spp;
  const lum = sunC.map((s, i) => s * ly + skyC[i]); // bare ground's light: it comes out as the page's own ground
  const out = new Uint8Array(W * (y1 - y0) * 3);
  let orange = 0, salt = 0; // how much of the salt one sees is orange
  let seed = 1234567 + y0 * 7919;
  const rnd = () => { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return (seed >>> 0) / 4294967296; };
  const normal = (x, z, e, fine) => { const a = height(x + e, z, fine) - height(x - e, z, fine), b = height(x, z + e, fine) - height(x, z - e, fine), l = Math.hypot(a, b, 2 * e); return [-a / l, (2 * e) / l, -b / l]; };
  const albedo = (h, y) => (h && h.ghost ? (y > h.capY ? col.ghostOrange : col.ghost) : h && y > h.capY ? col.orange : h && h.pale ? col.pale : col.salt);
  for (let py = y0; py < y1; py++) for (let px = 0; px < W; px++) {
    let r = 0, g = 0, b = 0;
    for (let s = 0; s < n; s++) {
      const jx = (px + (s + rnd()) / n) / c.dpr - c.w * c.cx, jy = c.h * c.cy - c.top - (py + rnd()) / c.dpr;
      let dx = jx, dy = jy * cp - f * sp, dz = f * cp + jy * sp; const l = Math.hypot(dx, dy, dz); dx /= l; dy /= l; dz /= l;
      if ((c.eye > TOP && dy > -0.004) || !march(0, c.eye, EZ, dx, dy, dz, 1e5, 1, true)) { r += col.ground[0]; g += col.ground[1]; b += col.ground[2]; continue; }
      const x = hx, y = hy, z = hz, m = hm, on = hit; let N, A, h = null;
      if (m === 3) { const e = 0.006, d = man(x, y, z), k = pm; const a = man(x + e, y, z) - d, bb = man(x, y + e, z) - d, cc = man(x, y, z + e) - d, q = Math.hypot(a, bb, cc) || 1; N = [a / q, bb / q, cc / q]; A = [col.legs, col.coat, col.skin, col.hair][k - 1]; }
      else if (m === 1) { N = [0, 1, 0]; A = col.ground; }
      else { h = on; const foot = Math.hypot(x, y - c.eye, z - EZ) * FOOT; N = normal(x, z, Math.max(0.03, foot), Math.min(1, 0.03 / foot)); A = albedo(h, y); salt++; if (A === col.orange) orange++; const sp2 = 1 + 0.10 * noise(x * 11, z * 11) * Math.min(1, 0.02 / foot); A = [A[0] * sp2, A[1] * sp2, A[2] * sp2]; }
      const wide = c.soft; // the sun's own width softens its shadows
      const sx = lx + (rnd() - 0.5) * wide, sy = ly + (rnd() - 0.5) * wide * 0.5, sz = lz + (rnd() - 0.5) * wide, sl = Math.hypot(sx, sy, sz);
      const nl = Math.max(0, N[0] * lx + N[1] * ly + N[2] * lz), o = 0.03;
      const up = m === 2 ? Math.max(0, height(x, z, 0) - y) + 0.02 : 0;
      let lit = 0; if (nl > 0 && !march(x + N[0] * o, y + N[1] * o + up, z + N[2] * o, sx / sl, sy / sl, sz / sl, 160, 0, true)) lit = nl;
      // one look around: sky, or the light another heap throws back
      const u = rnd() * 6.28318, v = rnd() * 2 - 1, w = Math.sqrt(1 - v * v);
      let ex = N[0] + w * Math.cos(u), ey = N[1] + v, ez = N[2] + w * Math.sin(u); const el = Math.hypot(ex, ey, ez) || 1; ex /= el; ey /= el; ez /= el;
      let a0 = skyC[0], a1 = skyC[1], a2 = skyC[2];
      if (ey < 0.02 || march(x + N[0] * o, y + N[1] * o + up, z + N[2] * o, ex, ey, ez, 90, 0, true)) {
        let B = col.ground, bl = 0.55; if (hm === 2) { const qx = hx, qy = hy, qz = hz; const M = normal(qx, qz, 0.1, 0); height(qx, qz, 0); B = albedo(hit, qy); const ml = Math.max(0, M[0] * lx + M[1] * ly + M[2] * lz); bl = ml > 0 && !march(qx + M[0] * 0.05, qy + M[1] * 0.05, qz + M[2] * 0.05, lx, ly, lz, 60, 0, false) ? ml : 0; } else if (hm === 3) { B = col.coat; bl = 0.3; }
        a0 = B[0] * (sunC[0] * bl + skyC[0] * 0.5); a1 = B[1] * (sunC[1] * bl + skyC[1] * 0.5); a2 = B[2] * (sunC[2] * bl + skyC[2] * 0.5);
      }
      const k = m === 1 ? 1 : c.gain;
      let R0 = (A[0] * (sunC[0] * lit + a0) * k) / (m === 1 ? lum[0] : 1), G0_ = (A[1] * (sunC[1] * lit + a1) * k) / (m === 1 ? lum[1] : 1), B0 = (A[2] * (sunC[2] * lit + a2) * k) / (m === 1 ? lum[2] : 1);
      r += Math.min(1.1, R0); g += Math.min(1.1, G0_); b += Math.min(1.1, B0);
    }
    const o = ((py - y0) * W + px) * 3, q = (v) => Math.round(255 * Math.min(1, v / n) ** (1 / 2.2));
    out[o] = q(r); out[o + 1] = q(g); out[o + 2] = q(b);
  }
  return { out, orange, salt };
}

export function png(w, h, rgb) {
  const raw = Buffer.alloc((w * 3 + 1) * h); for (let y = 0; y < h; y++) Buffer.from(rgb.buffer, rgb.byteOffset + y * w * 3, w * 3).copy(raw, y * (w * 3 + 1) + 1);
  const chunk = (t, d) => { const b = Buffer.concat([Buffer.from(t), d]), o = Buffer.alloc(8 + d.length + 4); o.writeUInt32BE(d.length, 0); b.copy(o, 4); o.writeUInt32BE(Bun.hash.crc32(b), 8 + d.length); return o; };
  const hd = Buffer.alloc(13); hd.writeUInt32BE(w, 0); hd.writeUInt32BE(h, 4); hd[8] = 8; hd[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", hd), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]);
}

if (!Bun.isMainThread) { self.onmessage = (e) => { const { c, a, b } = e.data; const o = (c.grains ? grains : render)(c, a, b); self.postMessage({ a, ...o }); }; }
else if (import.meta.main) {
  const [file, name, dir] = process.argv.slice(2), c = (await Bun.file(file).json())[name], { w: W, h: H } = size(c), since = Date.now();
  const rgb = new Uint8Array(W * H * 3), step = 16; let next = 0, orange = 0, salt = 0;
  await Promise.all(Array.from({ length: +(process.env.PARTS || 8) }, () => new Promise((done) => {
    const w = new Worker(import.meta.url), go = () => { if (next >= H) { w.terminate(); return done(0); } const a = next; next += step; w.postMessage({ c, a, b: Math.min(H, a + step) }); };
    w.onmessage = (e) => { rgb.set(e.data.out, e.data.a * W * 3); orange += e.data.orange; salt += e.data.salt; go(); }; go();
  })));
  const bytes = await new Bun.Image(png(W, H, rgb)).webp({ quality: c.quality }).bytes();
  await Bun.write(`${dir}/${name}.webp`, bytes);
  // (What of the salt one sees is orange, beside what of the whole is: shots.mjs, isle.)
  console.log(name, `${W}x${H}`, `${((Date.now() - since) / 1000).toFixed(0)} s, ${(bytes.length / 1000).toFixed(0)} KB`, c.isle ? `orange ${(100 * orange / salt).toFixed(1)} % of ${(100 * c.least / c.total).toFixed(1)} %` : "");
}
