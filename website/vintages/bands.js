// @ts-check
// All bitcoin over time: one band for each year it last moved, the oldest at the bottom. Each carries its year's name, in the poster's letters.

import { at } from "./data.js";
/** @typedef {import("./data.js").Vintage} Vintage @typedef {import("./poster.js").Box} Box */

const STEP = 3, LONG = 3.7; // how finely a name is laid along its band, and how long it is to its height

/** The bands in a box, from the clock's FIRST to NOW. @param {Vintage[]} years @param {number} first @param {number} now @param {Box} box */
export function flow(years, first, now, { x: left, y: top, w, h }) {
  const last = years[0].supply.length - 1, base = top + h, most = Math.max(...years[0].supply.map((_, k) => years.reduce((s, y) => s + y.supply[k], 0)));
  const x = (/** @type {number} */ t) => left + ((t - first) / (now - first)) * w, t = (/** @type {number} */ px) => first + ((px - left) / w) * (now - first);
  /** under[i][k]: all bitcoin of the years before i, at the end of month k @type {number[][]} */
  const under = [years[0].supply.map(() => 0)];
  for (const y of years) under.push(under[under.length - 1].map((v, k) => v + y.supply[k]));
  const edge = (/** @type {number} */ i, /** @type {number} */ when) => base - (at(under[i], when, now) / most) * h;

  /** @param {number} i @param {number} from */
  function band(i, from) {
    const p = new Path2D(), times = [from]; for (let k = Math.floor(from) + 1; k < Math.min(now, last + 1); k++) times.push(k);
    times.push(now);
    times.forEach((when, k) => (k ? p.lineTo(x(when), edge(i + 1, when)) : p.moveTo(x(when), edge(i + 1, when))));
    times.reverse().forEach((when) => p.lineTo(x(when), edge(i, when))); p.closePath();
    return p;
  }

  /** A line's point nearest to P, looked for from step K on and a year ahead. @param {number[][]} line @param {number[]} p @param {number} k */
  function nearest(line, [px, py], k) {
    let best = { far: Infinity, at: line[k], k };
    for (let i = k; i < Math.min(line.length - 1, k + 14); i++) {
      const [ax, ay] = line[i], dx = line[i + 1][0] - ax, dy = line[i + 1][1] - ay, f = Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy || 1))), at = [ax + dx * f, ay + dy * f], far = Math.hypot(px - at[0], py - at[1]);
      if (far < best.far) best = { far, at, k: i };
    }
    return best;
  }

  /** The way a year's name takes: it begins where its band is first whole, right under the hill, and runs down the middle of it. @param {Vintage} y @param {number} i */
  function middle(y, i) {
    // The band's two sides, each from the hill down: from its own year's beginning, and from the next year's, or today
    const side = (/** @type {number} */ i, /** @type {number} */ from) => { const line = [[x(from), edge(years.length, from)]]; for (let k = Math.floor(from) + 1; k <= last; k++) line.push([x(k), edge(i, k)]); line.push([x(now), edge(i, now)]); return line; };
    const one = side(i, y.begins), two = [...side(i + 1, y.ends), [x(now), base]], over = nearest(two, one[0], 0), [p, q] = over.at.join() === two[0].join() ? [nearest(one, two[0], 0).at, two[0]] : [one[0], over.at];
    let mid = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2], l = { at: p, k: 0, far: 0 }, r = { at: q, k: 0, far: 0 }, high = Infinity;
    /** @type {number[][]} the middle every STEP, and which way across is there */ const way = [];
    while (way.length < 3 || (way.length * STEP < high * LONG && way.length < 200)) {
      l = nearest(one, mid, l.k); r = nearest(two, mid, r.k);
      const dx = r.at[0] - l.at[0], dy = r.at[1] - l.at[1], wide = Math.hypot(dx, dy) || 1, [ax, ay] = [dx / wide, dy / wide], off = (r.far - l.far) / 2;
      mid = [mid[0] + ax * off, mid[1] + ay * off]; high = Math.min(high, l.far + r.far); way.push([...mid, ax, ay]);
      mid = [mid[0] - ay * STEP, mid[1] + ax * STEP];
    }
    // In its mean over a few steps: a month's kink would show in the letters
    return { high, way: way.map((_, k) => { const near = way.slice(Math.max(0, k - 4), k + 5); return [0, 1, 2, 3].map((j) => near.reduce((sum, v) => sum + v[j], 0) / near.length); }) };
  }
  const ways = years.map(middle), usual = ways.map((v) => v.high).sort((a, b) => a - b)[ways.length >> 1];

  /** Its letters are as high as the band is wide there, up to what most bands have: none is much smaller than the next. @param {number} i */
  function name(i) {
    const { way } = ways[i], high = Math.min(ways[i].high, usual);
    const air = Math.min(3, high * 0.12), tall = high - 2 * air, long = Math.min((way.length - 1) * STEP - air, tall * LONG);
    /** @type {(u: number, v: number) => number[]} */ const place = (u, v) => {
      const s = (air + long * u) / STEP, k = Math.max(0, Math.min(way.length - 2, Math.floor(s))), // (a cut runs past its letter, on a wide screen past the way's start too: it goes on straight)
        [px, py, ax, ay] = way[k].map((from, j) => from + (way[k + 1][j] - from) * (s - k)), up = (0.5 - v) * tall;
      return [px + ax * up, py + ay * up];
    };
    return { place, pen: Math.max(0.8, high * 0.07), seen: Math.max(0, Math.min(1, (tall - 5) / 3)) }; // (a year just begun has no room yet: its name comes as its band widens)
  }

  const bands = years.map((y, i) => ({ solid: band(i, y.begins), ...name(i) }));

  /** The year whose band is at a point. @param {number} px @param {number} py */
  const hit = (px, py) => { const when = t(px); return years.findIndex((_, i) => py <= edge(i, when) && py > edge(i + 1, when)); };
  return { x, t, edge, bands, hit };
}
