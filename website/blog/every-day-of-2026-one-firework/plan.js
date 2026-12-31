// @ts-check
// The year 2026 as fireworks: who bursts when, where, how far. One spark is 1,000 bitcoin sent that day, counted exactly. A shell's shape is its weekday, its color the month; where it bursts is made up. As a month goes on, more and more of its shells already have the next one's color (`next`). Film, blog page and sound all read this.

export const SPARK = 1000, WIDE = 1080, HIGH = 1440, WATER = 1130;
/** Shapes, by the day of the week, from Thursday, as 1 January 2026 was one: how the air holds the sparks, seconds alive, seconds of trail. @type {[string, number, number, number][]} */
export const SHAPES = [["chrysanthemum", 2.6, 1.4, .55], ["crossette", 2.7, 1.35, .30], ["crackle", 2.7, 1.5, .34], ["willow", 2.1, 2.0, 1.0], ["peony", 3.0, 1.15, .20], ["ring", 3.0, 1.15, .24], ["palm", 2.2, 1.35, .7]];
/** @typedef {{ t: number, x: number, y: number, n: number, shape: number, k: number, life: number, trail: number, reach: number, rise: number, seed: number, day: number, month: number, next: boolean }} Shell */

/** Numbers that look like chance and are the same each time. @param {number} seed */
export const dice = (seed) => () => { seed = seed + 0x6d2b79f5 | 0; let x = Math.imul(seed ^ seed >>> 15, 1 | seed); x = x + Math.imul(x ^ x >>> 7, 61 | x) ^ x; return ((x ^ x >>> 14) >>> 0) / 4294967296; };
/** Stretches of the year, each with one great burst on its biggest day: to the end of February, of May, of July, of September. (December has the biggest of all.) */ const STRETCHES = [[8, 59], [59, 151], [151, 212], [212, 273]];
const between = (/** @type {number} */ x, /** @type {number} */ a, /** @type {number} */ b) => Math.max(0, Math.min(1, (x - a) / (b - a)));

/** @param {number[]} sent bitcoin sent on each day of the year, from 1 January */
export function plan(sent) {
  const count = sent.map((v) => Math.round(v / SPARK)), last = count.length - 1, biggest = count.indexOf(Math.max(...count)),  roll = dice(2026), /** @type {Shell[]} */ shells = [], /** @type {number[]} */ at = [];
  const middle = [...count].sort((a, b) => a - b)[count.length >> 1], week = count.map((_, i) => { const w = count.slice(Math.max(0, i - 3), i + 4); return w.reduce((a, b) => a + b) / w.length / middle; });
  // When: full weeks run close together, thin ones slow down; a big day holds the night for a moment; so does the biggest of each stretch of the year, alone in the middle, half a second of quiet before it; before the biggest it is dark for a second; December ends in a volley, and its last day bursts alone.
  const tops = STRETCHES.map(([a, b]) => count.indexOf(Math.max(...count.slice(a, b)), a));
  let t = .5;
  for (let i = 0; i <= last; i++) {
    at.push(t); const n = count[i];
    if (i === biggest - 1) t += 2.05; else if (i === biggest) t += 2.9; else if (i === last - 1) t += 1.25; else if (i > last - 9) t += .058;
    else t += .043 + .018 * between(week[i], 1.12, .72) ** 1.5 + .42 * (1 - between(i, 0, 8)) ** 1.5 + .34 * between(n, 1400, 2000) + (i > biggest && i < biggest + 3 ? .22 : 0) + (tops.includes(i + 1) ? .5 : tops.includes(i) ? .55 : 0);
  }
  // Where: clear of the last ones; what is far off is small and low over the water, what is near is wide and high.
  /** @type {[number, number][]} */ const before = [];
  const place = (/** @type {number} */ reach) => { let best = /** @type {[number, number]} */ ([540, 500]), most = -1; for (let k = 0; k < 5; k++) { const m = Math.min(reach * .62, 240), x = m + roll() * (WIDE - 2 * m), low = WATER - 80 - reach, high = Math.min(low, 50 + reach * .75), y = high + (low - high) * roll() ** (reach > 190 ? 1.8 : reach > 120 ? 1.1 : .55), far = Math.min(1e9, ...before.map(([a, b], j) => Math.hypot(a - x, b - y) * (1 + .12 * (before.length - 1 - j)))); if (far > most) { most = far; best = [x, y]; } } before.push(best); if (before.length > 9) before.shift(); return best; };
  const shell = (/** @type {number} */ day, /** @type {number} */ late, /** @type {number} */ n, /** @type {number} */ reach, /** @type {number} */ long, /** @type {number} */ rise, /** @type {[number, number]} */ [x, y]) => { const date = new Date(Date.UTC(2026, 0, 1 + day)), month = date.getUTCMonth(), next = day !== 0 && day !== last && day !== biggest && !tops.includes(day) && dice(day + 5)() < .12 + .5 * date.getUTCDate() / 31, shape = day % 7, [, k, life, trail] = SHAPES[shape]; shells.push({ day, month, next, t: at[day] + late, x, y, n, shape, k, life: life * long, trail: trail * Math.min(1, .45 + reach / 400), reach, rise, seed: shells.length + 1 }); };
  let open = -9; // (when the last near one opened: two at once would be a soup)
  count.forEach((n, i) => {
    if (i === 0) shell(i, 0, n, 500, 1.25, 1.0, [540, 520]);
    else if (tops.includes(i)) shell(i, 0, n, 440, 1.3, .7, [540, 500]);
    else if (i === last) shell(i, 0, n, 430, 1.6, .85, [540, 400]);
    else if (i === biggest) { // it climbs from the water to the top, left and right by turns, each higher and wider than the one before, and the last and widest over all of them
      let left = n; for (const [share, late, x, y, reach, long] of [[.07, 0, 330, 985, 210, 1.05], [.09, .17, 815, 850, 270, 1.15], [.12, .33, 205, 690, 330, 1.25], [.16, .49, 860, 500, 390, 1.35], [1, .70, 500, 430, 730, 1.75]]) { const m = share === 1 ? left : Math.round(share * n); left -= m; shell(i, late, m, reach, long, late ? 0 : 1.0, [x, y]); }
    } else {
      const parts = n < 1300 ? 1 : n < 1700 ? 2 : 3; let left = n; for (let j = 0; j < parts; j++) { const m = j === parts - 1 ? left : Math.round(n * (parts === 2 ? .58 : .42)); left -= m; const soon = i < biggest && i > biggest - 9, near = at[i] - open > .42 && !soon ? 2.05 * roll() ** 1.5 : .62 * roll(); if (near > .7) open = at[i]; const reach = 138 * (m / 814) ** .85 * (i < 8 ? 1.7 * (.88 + .24 * roll()) : n > 1450 ? (i > biggest ? 1.75 : 1.35) * (.88 + .24 * roll()) : .60 + near); shell(i, j * .13, m, reach, i < 8 || n > 1450 ? 1 : (.52 + .0016 * reach) * (soon ? .72 : 1), // (dark before the biggest)
        reach > 175 ? .55 + .2 * roll() : 0, place(reach)); }
    }
  });
  const closed = sent.slice(0, -1).sort((a, b) => a - b); // (the last day may still be running)
  return { shells, at, count, biggest, tops, times: Math.round(sent[biggest] / closed[closed.length >> 1]), over: at[last] + 1.9, end: at[last] + 6.6 };
}
