/**
 * Packs the stones from the water inland in the server's order, each into the lowest of some free places. A worker, so that the page doesn't wait for it.
 * In: { turn, W, LEFT, RIGHT, unit, grit, start, bands: [{ ids, values, words, high, isles, told }] }, all that is written lying between `LEFT` and `RIGHT`, `words` and `high` being the room of what's written in the sand before a band, `isles` those payments that lie on bare sand of their own, `w` by `h` with their words beside them: at the left on a narrow screen, else where the beach goes least far down; `told` those that get their amount, and half its width, for which they lie far enough in.
 * Out: a message a band, { turn, k, X, Y, R, top, base, foot, under }: where it begins and ends, where the words before it stand, and how far down it goes where words after it would.
 */
import { radius, reach, rnd } from "./ground.js";
onmessage = ({ data }) => {
  const { turn, W, LEFT, RIGHT, unit, grit, start, bands } = data, C = 2 * grit, cols = Math.ceil(W / C) + 1, foot = new Float64Array(cols).fill(start); let /** @type {{c0: number, from: Float64Array, to: number[], left: number} | null} */ hole = null; // the bare ground a large stone leaves above its shoulders
  /** A stone's own ground is taken. @param {Float64Array} foot @param {number} c0 the first column @param {number} x @param {number} y @param {number} r */
  const sink = (foot, c0, x, y, r) => { const m = Math.round(x / C), span = Math.ceil(r / C); for (let c = Math.max(c0, m - span), e = Math.min(c0 + foot.length - 1, m + span); c <= e; c++) { const d = c * C - x, q = Math.max(r * r - d * d, c == m ? r * r / 2 : 0); if (q > 0) foot[c - c0] = Math.max(foot[c - c0], y + Math.sqrt(q) * .94); } };
  /** A small stone doesn't stand on another: it rolls to where it lies lower. Else they stand one above the other, like beads. @param {number} x @param {number} r @param {(x: number) => number} low */
  const roll = (x, r, low) => { for (let n = 0, y = low(x); n < 400; n++) { const a = low(x - r * .7), b = low(x + r * .7); if (Math.min(a, b) >= y) break; x += a < b ? -r * .7 : r * .7; y = Math.min(a, b); } return x; };
  bands.forEach((/** @type {{ids: Int32Array, values: Float64Array, words: number, high: number, isles: { i: number, r: number, w: number, h: number }[], told: Map<number, number>}} */ { ids, values, words, high, isles, told }, /** @type {number} */ k) => {
    hole = null; const n = ids.length, X = new Float32Array(n), Y = new Float32Array(n), R = new Float32Array(n), mean = foot.reduce((a, b) => a + b, 0) / cols;
    // the words lie whole on bare sand, between what lies above them and the crest below
    const from = foot.slice(0, Math.ceil(words / C)).reduce((a, b) => Math.max(a, b), 0) + 11 * unit, crest = Math.min(...Array.from({ length: Math.ceil(words / 10) }, (_, x) => reach(x * 10, k, unit))), top = k ? Math.max(mean + 32 + 12 * unit, from + high + 9 - crest) : start && start + 6;
    for (let c = 0; c < cols; c++) foot[c] = Math.max(foot[c], top + (k ? reach(c * C, k, unit) : reach(c * C, 0, unit) * .6 + rnd(c) * 4 * unit)); // (no straight row along the water)
    for (let j = 0; j < n; j++) {
      const isle = isles.find(({ i }) => i == ids[j]);
      if (isle) {
        const { w, h, r } = isle, at = /** @param {number} x */ x => [Math.max(0, Math.floor((x - 6) / C)), Math.min(cols - 1, Math.ceil((x + w + 10) / C))], deep = /** @param {number} x */ x => { const [a, z] = at(x); return Math.max(...foot.slice(a, z + 1)); };
        const x = W > 700 ? Array.from({ length: 12 }, (_, t) => LEFT + rnd(ids[j] * 32 + t) * (RIGHT - LEFT - w)).reduce((a, b) => deep(b) < deep(a) ? b : a) : LEFT, [c0, c1] = at(x), high = deep(x) + 10 * unit, low = Array.from(foot, (_, c) => reach(c * C, k + 1, unit)), least = Math.min(...low.slice(c0, c1 + 1)), side = 150 * unit / C; R[j] = r; X[j] = x + r; Y[j] = high + h / 2; hole = null;
        for (let c = 0; c < cols; c++) { const t = Math.max(0, 1 - Math.max(c0 - c, c - c1, 0) / side); foot[c] += Math.max(0, high + h + 8 * unit + low[c] - least - foot[c]) * t * t * (3 - 2 * t); } continue; // (the bare sand runs out to both sides, as water leaves it)
      }
      const i = ids[j], r = R[j] = radius(values[j], grit), span = Math.ceil(r / C), tries = r > 9 * unit ? 26 : 8, half = told.get(i), [first, last] = half ? [LEFT + half, RIGHT - half] : [r * .8, W - r * .8]; let best = Infinity, bx = 0, by = 0, in_ = false;
      if (hole && r < 4 * grit) { // small ones fill it first
        const { c0, from, to } = hole, room = /** @param {number} x */ x => { const m = Math.round(x / C); let y = 0, z = Infinity; for (let c = m - span; c <= m + span; c++) { const d = c * C - x, q = c == m ? r * r : r * r - d * d; if (q > 0) { const s = Math.sqrt(q); y = Math.max(y, (from[c - c0] ?? Infinity) + s); z = Math.min(z, (to[c - c0] ?? 0) - s); } } return y <= z && x > r * .8 && x < W - r * .8 ? y : Infinity; };
        for (let t = 0; t < 5 && !in_; t++) { const x = roll((c0 - .5 + rnd(i * 32 + t + 9) * to.length) * C, r, room), y = room(x); if (y < Infinity) { in_ = true; X[j] = x; Y[j] = y; hole.left = 80; sink(from, c0, x, y, r); } }
        if (!in_ && !(hole.left -= 5)) hole = null;
      }
      if (in_) continue;
      const rest = /** @param {number} x */ x => {
        const m = Math.round(x / C); let y = 0; for (let c = Math.max(0, m - span), e = Math.min(cols - 1, m + span); c <= e; c++) { const d = c * C - x, q = Math.max(r * r - d * d, c == m ? r * r / 2 : 0); if (q > 0) y = Math.max(y, foot[c] + Math.sqrt(q)); }
        return r < 4 * grit ? Math.max(y, Math.min(foot[Math.max(0, m - 3)], foot[Math.min(cols - 1, m + 3)]) - 2 * r) : y; // (small ones don't fill a narrow gap one by one)
      }, low = /** @param {number} x */ x => x > first && x < last ? rest(x) - reach(x, k + 1, unit) : Infinity;
      for (let t = 0; t < tries; t++) { const x = r * .8 + rnd(i * 32 + t + 1) * (W - r * 1.6), y = low(x); if (y < best) { best = y; bx = x; } }
      if (r < 4 * grit) bx = roll(bx, r, low); by = rest(bx);
      X[j] = bx; Y[j] = by;
      if (r > 14 * grit) { const c0 = Math.max(0, Math.ceil((bx - r) / C)), c1 = Math.min(cols - 1, Math.floor((bx + r) / C)); hole = { c0, from: foot.slice(c0, c1 + 1), to: Array.from({ length: c1 - c0 + 1 }, (_, c) => by - Math.sqrt(Math.max(0, r * r - ((c + c0) * C - bx) ** 2))), left: 80 }; }
      sink(foot, 0, bx, by, r);
    }
    postMessage({ turn, k, X, Y, R, top, base: foot.reduce((a, b) => a + b, 0) / cols, foot: from, under: foot.slice(0, Math.ceil((LEFT + 330) / C)).reduce((a, b) => Math.max(a, b), 0) }, { transfer: [X.buffer, Y.buffer, R.buffer] });
  });
};
