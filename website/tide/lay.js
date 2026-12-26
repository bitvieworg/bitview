/**
 * Packs the stones from the water inland in the server's order, each into the lowest of some free places. A worker, so that the page doesn't wait for it.
 * In: { turn, W, LEFT, RIGHT, unit, grit, own, most, start, from, floor, at, wide, after, you, bands: [{ ids, sizes, words, high, isles }] }, all that is written lying between `LEFT` and `RIGHT`, `words` and `high` being the room of what's written in the sand before a band, `isles` those payments that lie on bare sand of their own, `w` by `h` with their words beside them: at the left on a narrow screen, else where the beach goes least far down. `from`: the first of them; those before it lie already, down to `floor`. `grit`: how large the stones are, and `own` those of the next wave. `at`: where the words after that stand whatever it takes, 0 for wherever it ends, `wide` how far to the right they reach: its stones are then as large as lets it end above them, `most` at most, and `own` is a first guess. `after`: how far the words reach that follow the last. `you`: whose turn in the next wave is yours (`j`), and the ground your stone and its words take around `x`, which no large stone gets: `r`, and `w` by `h` from `far` below.
 * Out: a message a band, { turn, k, grit, X, Y, R, top, base, foot, under, floor }: where it begins and ends, where the words before it stand, how far down it goes where words after it would, and everywhere.
 */
import { GROUND, radius, reach, rnd } from "./ground.js";
/** Shingle lies in drifts, here close together and there with wet sand between: so much more ground a small stone takes at a place, in `unit`s. @param {number} x @param {number} y */
const drift = (x, y) => 1 + .48 * Math.max(0, Math.sin(x / 47 + y / 90 + 1) * Math.sin(y / 31 - x / 140) + .15);
onmessage = ({ data }) => {
  const { turn, W, LEFT, RIGHT, unit, own, most, start, from: above, floor, at, wide, after, you, bands } = data; let { grit } = data, /** the ground is known by columns so wide, a third of the smallest stones: with wider ones equal stones lie in rows, like knitting */ C = grit, cols = Math.ceil(W / C) + 1, foot = floor ?? new Float64Array(cols).fill(start), /** @type {{c0: number, from: Float64Array, to: number[], left: number} | null} */ hole = null; // the bare ground a large stone leaves above its shoulders
  /** How far down it goes above words so wide. @param {number} wide */ const deepest = wide => foot.slice(0, Math.ceil(wide / C)).reduce((a, b) => Math.max(a, b), 0);
  /** A stone's own ground is taken. @param {Float64Array} foot @param {number} c0 the first column @param {number} x @param {number} y @param {number} r */
  const sink = (foot, c0, x, y, r) => { const m = Math.round(x / C), span = Math.ceil(r / C); for (let c = Math.max(c0, m - span), e = Math.min(c0 + foot.length - 1, m + span); c <= e; c++) { const d = c * C - x, q = Math.max(r * r - d * d, c == m ? r * r / 2 : 0); if (q > 0) foot[c - c0] = Math.max(foot[c - c0], y + Math.sqrt(q) * .94); } };
  /** A small stone doesn't stand on another: it rolls to where it lies lower. Else they stand one above the other, like beads. @param {number} x @param {number} r @param {(x: number) => number} low */
  const roll = (x, r, low) => { for (let n = 0, y = low(x); n < 400; n++) { const a = low(x - r * .7), b = low(x + r * .7); if (Math.min(a, b) >= y) break; x += a < b ? -r * .7 : r * .7; y = Math.min(a, b); } return x; };
  /** From here on the stones are so large, and the ground is known as finely as they need. @param {number} g */
  const size = g => { const was = foot, c = C; grit = C = g; cols = Math.ceil(W / C) + 1; foot = Float64Array.from({ length: cols }, (_, n) => was[Math.min(was.length - 1, Math.round(n * C / c))]); };
  let yours = 0, /** how far down each one's turn is, by the ground of those before it @type {Float64Array} */ turnsAt; // yours: how far down you will stand, put right as the stones are laid
  /** Would it lie under you or your words? @param {number} x @param {number} y @param {number} r */ const under = (x, y, r) => Math.hypot(x - you.x, y - yours) < r + you.r || Math.hypot(Math.max(0, Math.abs(x - you.x) - you.w / 2), Math.max(0, Math.abs(y - yours - you.far - you.h / 2) - you.h / 2 - 12)) < r;
  /** The order they are laid in: a large one so much before its turn that its middle lies there, and none so late that it lies on the sand after the wave, as the sea would have rolled the small ones around it. @param {Float64Array} sizes */
  const turns = (sizes, y0 = 0) => {
    const down = sizes.map(v => radius(v, grit) ** 2 * GROUND / W); let depth = 0; turnsAt = down.map(d => depth += d); yours = y0 + Math.min(turnsAt[you?.j ?? 0], depth - 30 * unit);
    return Array.from(turnsAt.keys()).map(j => [Math.min(turnsAt[j] - radius(sizes[j], grit), depth - 2.4 * radius(sizes[j], grit)), j]).sort((a, b) => a[0] - b[0]).map(([, j]) => j);
  };
  /** @param {{ids: Int32Array, sizes: Float64Array, words: number, high: number, isles: { i: number, r: number, w: number, h: number }[]}} band @param {number} k */
  const pack = ({ ids, sizes, words, high, isles }, k) => {
    hole = null; const mine = !k && you, n = ids.length, X = new Float32Array(n), Y = new Float32Array(n), R = new Float32Array(n), mean = foot.reduce((a, b) => a + b, 0) / cols;
    // the words lie whole on bare sand, between what lies above them and the crest below
    const from = k == 1 && at || deepest(words) + 11 * unit, crest = Math.min(...Array.from({ length: Math.ceil(words / 10) }, (_, x) => reach(x * 10, k, unit))), top = k ? Math.max(mean + 32 + 12 * unit, from + high + 9 - crest) : start && start + 6;
    for (let c = 0; c < cols; c++) foot[c] = Math.max(foot[c], top + (k ? reach(c * C, k, unit) : reach(c * C, 0, unit) * .6 + rnd(c) * 4 * unit)); // (no straight row along the water)
    const line = turns(sizes, start); for (let t = 0; t < line.length; t++) {
      const j = line[t]; if (mine && t % 50 == 0 && j < you.j) yours = turnsAt[you.j] + foot.reduce((a, b) => a + b, 0) / cols - turnsAt[j];
      const isle = isles.find(({ i }) => i == ids[j]);
      if (isle) {
        const { w, h, r } = isle, at = /** @param {number} x */ x => [Math.max(0, Math.floor((x - 6) / C)), Math.min(cols - 1, Math.ceil((x + w + 10) / C))], deep = /** @param {number} x */ x => { const [a, z] = at(x); return Math.max(...foot.slice(a, z + 1)); };
        const x = W > 700 ? Array.from({ length: 12 }, (_, t) => LEFT + rnd(ids[j] * 32 + t) * (RIGHT - LEFT - w)).reduce((a, b) => deep(b) < deep(a) ? b : a) : LEFT, [c0, c1] = at(x), high = deep(x) + 10 * unit, low = Array.from(foot, (_, c) => reach(c * C, k + 1, unit)), least = Math.min(...low.slice(c0, c1 + 1)), side = 150 * unit / C; R[j] = r; X[j] = x + r; Y[j] = high + h / 2; hole = null;
        for (let c = 0; c < cols; c++) { const t = Math.max(0, 1 - Math.max(c0 - c, c - c1, 0) / side); foot[c] += Math.max(0, high + h + 8 * unit + low[c] - least - foot[c]) * t * t * (3 - 2 * t); } continue; // (the bare sand runs out to both sides, as water leaves it)
      }
      const i = ids[j], own = R[j] = radius(sizes[j], grit), /** (the small ones lie closer or farther apart by chance, as thousands may be of one size) */ r = own < 4 * grit ? own * (.85 + .3 * rnd(i * 32 + 7)) : own, span = Math.ceil(r / C), tries = r > 6 * unit ? 26 : 8, kept = mine && r > 6 * unit, first = r > 9 * unit ? Math.min(r + 3, W / 2) : r * .8, last = W - first; let best = Infinity, bx = 0, by = 0, in_ = false;
      if (hole && r < 4 * grit) { // small ones fill it first
        const { c0, from, to } = hole, room = /** @param {number} x */ x => { const m = Math.round(x / C); let y = 0, z = Infinity; for (let c = m - span; c <= m + span; c++) { const d = c * C - x, q = c == m ? r * r : r * r - d * d; if (q > 0) { const s = Math.sqrt(q); y = Math.max(y, (from[c - c0] ?? Infinity) + s); z = Math.min(z, (to[c - c0] ?? 0) - s); } } return y <= z && x > r * .8 && x < W - r * .8 ? y : Infinity; };
        for (let t = 0; t < 5 && !in_; t++) { const x = roll((c0 - .5 + rnd(i * 32 + t + 9) * to.length) * C, r, room), y = room(x); if (y < Infinity) { in_ = true; X[j] = x; Y[j] = y; hole.left = 80; sink(from, c0, x, y, r); } }
        if (!in_ && !(hole.left -= 5)) hole = null;
      }
      if (in_) continue;
      const rest = /** @param {number} x */ x => {
        const m = Math.round(x / C); let y = 0; for (let c = Math.max(0, m - span), e = Math.min(cols - 1, m + span); c <= e; c++) { const d = c * C - x, q = Math.max(r * r - d * d, c == m ? r * r / 2 : 0); if (q > 0) y = Math.max(y, foot[c] + Math.sqrt(q)); }
        return r < 4 * grit ? Math.max(y, Math.min(foot[Math.max(0, m - 6)], foot[Math.min(cols - 1, m + 6)]) - 2 * r) : y; // (small ones don't fill a narrow gap one by one)
      }, low = /** @param {number} x */ x => x >= first && x <= last ? rest(x) - reach(x, k + 1, unit) : Infinity;
      let level = Infinity; for (let t = 0; t < tries; t++) { const x = first + rnd(i * 32 + t + 1) * (last - first), y = low(x); level = Math.min(level, y); if (y < best && !(kept && under(x, rest(x), r))) { best = y; bx = x; } }
      if (kept && best > level + r) { if (t + 60 < line.length && t < 2 * n) { line.splice(t + 60, 0, j); continue; } if (best == Infinity) bx = first + rnd(i * 32 + 1) * (last - first); } // (it waits until the others have filled the ground under you and your words, and lies below them)
      if (r < 4 * grit) bx = roll(bx, r, low); by = rest(bx);
      X[j] = bx; Y[j] = by;
      if (r > 14 * grit) { const c0 = Math.max(0, Math.ceil((bx - r) / C)), c1 = Math.min(cols - 1, Math.floor((bx + r) / C)); hole = { c0, from: foot.slice(c0, c1 + 1), to: Array.from({ length: c1 - c0 + 1 }, (_, c) => by - Math.sqrt(Math.max(0, r * r - ((c + c0) * C - bx) ** 2))), left: 80 }; }
      sink(foot, 0, bx, by, own < 4 * grit ? r * drift(bx / unit, by / unit) : r);
    }
    return { X, Y, R, top, foot: from };
  };
  bands.forEach((/** @type {Parameters<typeof pack>[0]} */ band, /** @type {number} */ nth) => {
    const k = above + nth; let it, g = grit;
    if (k) it = pack(band, k);
    else for (let n = 1, next = own; ; n++) {
      g = next; foot.fill(start); size(g); it = pack(band, 0); const fits = at ? (at - 11 * unit - start) / (deepest(wide) - start) : 1; if (fits >= 1 && (!at || g == most || fits < 1.03 || n > 3)) break;
      next = Math.min(most, g * Math.sqrt(fits) * (n > 2 ? .97 : .995)); // (its height goes by the square of their size, but for chance)
    }
    if (!k) size(data.grit);
    postMessage({ turn, k, grit: g, ...it, base: foot.reduce((a, b) => a + b, 0) / cols, under: deepest(after), floor: foot.slice() }, { transfer: [it.X.buffer, it.Y.buffer, it.R.buffer] });
  });
};
