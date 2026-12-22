// @ts-check
// The first chart's lower half: the line laid flat and the price's gap to it, the days as far as today in ink, each time
// they came named with its length; and the day read, its gap drawn from the line to the price.
import { Custom } from "../modules/bitview-charts/custom.js";
import { FROM, WHOLE, dateOf } from "./study.js";
import { SIZE } from "./parts.js";

/** @typedef {(name: string) => string} Tone the page's `--name`, as its scheme resolves it */
/** @typedef {{ last: number, ratio: Float64Array, under: boolean, far: (d: number) => boolean, spells: import("./spells.js").Spell[], within: ReturnType<typeof extremes> }} Gap the last day, the price over the line each day, whether today is under it, the days as far from it as today, their times, and a run of days' lowest and highest */

/** Each power-of-two run of days' lowest and highest, so a frame costs its columns of pixels, not its days. */
export function extremes(/** @type {Float64Array} */ v) {
  const lows = [v], highs = [v];
  for (let k = 1; 1 << k <= v.length; k++) {
    const half = 1 << (k - 1), a = lows[k - 1], b = highs[k - 1], l = new Float64Array(v.length - (1 << k) + 1), h = new Float64Array(l.length);
    for (let i = 0; i < l.length; i++) (l[i] = Math.min(a[i], a[i + half])), (h[i] = Math.max(b[i], b[i + half]));
    lows.push(l), highs.push(h);
  }
  return (/** @type {number} */ a, /** @type {number} */ b) => { const k = 31 - Math.clz32(b - a + 1), c = b - (1 << k) + 1; return [Math.min(lows[k][a], lows[k][c]), Math.max(highs[k][a], highs[k][c])]; };
}

/** The gap's shape, drawn in the colours `tone` gives: made once a line. @param {Gap} gap */
export function gapView({ last, ratio, under, far, within }) {
  const today = ratio[last], sums = new Float64Array(ratio.length + 1);
  for (let d = FROM; d <= last; d++) sums[d + 1] = sums[d] + Math.log(ratio[d]);
  return (/** @type {Tone} */ tone) => new Custom({
    // (Half and twice the line always in reach, so 0% and a level either side are read on every view.)
    extent: (a, b, _positive, out) => {
      const [lo, hi] = within(Math.max(FROM, Math.ceil(a)), Math.min(last, Math.max(FROM, Math.floor(b))));
      (out[0] = Math.min(out[0], 0.5, lo)), (out[1] = Math.max(out[1], 2, hi));
    },
    draw(g, { time, scale, x0, x1 }) {
      const base = scale.y(1), level = scale.y(today), start = Math.max(x0, time.x(FROM)), end = Math.min(x1, time.x(last));
      if (start >= end) return;
      // (Zoomed out, a column of pixels is its days' average, a calm shape; or its furthest day where one is as far as
      // today, so no such day is lost.)
      const shape = new Path2D(), dark = new Path2D(), a = Math.max(FROM, Math.floor(time.index(x0)) - 1), b = Math.min(last, Math.ceil(time.index(x1)) + 1), wide = Math.max(1, time.spacing);
      const put = (/** @type {number} */ x, /** @type {number} */ v, /** @type {boolean} */ solid) => { const y = scale.y(v); shape.lineTo(x, y); if (solid) dark.rect(x - wide / 2, Math.min(level, y), wide + 0.3, Math.abs(y - level)); };
      let at = time.x(a);
      shape.moveTo(at, base);
      if (time.spacing >= 1) for (let d = a; d <= b; d++) put((at = time.x(d)), ratio[d], far(d));
      else for (let p = Math.round(at), to = Math.round(time.x(b)); p <= to; p++) {
        const d0 = Math.max(a, Math.ceil(time.index(p - 0.5))), d1 = Math.min(b, Math.ceil(time.index(p + 0.5)) - 1);
        if (d0 > d1) continue;
        const most = within(d0, d1)[under ? 0 : 1], solid = under ? most <= today : most >= today;
        put((at = p), solid ? most : Math.exp((sums[d1 + 1] - sums[d0]) / (d1 - d0 + 1)), solid);
      }
      shape.lineTo(at, base), shape.closePath();
      (g.fillStyle = tone("gap")), g.fill(shape), (g.fillStyle = tone("ink")), g.fill(dark);
      (g.strokeStyle = tone("line")), (g.lineWidth = 2), g.beginPath(), g.moveTo(start, base), g.lineTo(end, base), g.stroke();
      (g.strokeStyle = tone("ink")), (g.lineWidth = 1), g.setLineDash([2, 4]), (g.lineDashOffset = start - time.x(FROM)), g.beginPath(), g.moveTo(start, level), g.lineTo(end, level), g.stroke();
    },
  });
}

/** The room between a time's words and the days beside them, in pixels. */
const AIR = 8;
const years = (/** @type {number} */ a, /** @type {number} */ b) => { const [y, z] = [a, b].map((d) => dateOf(d).getUTCFullYear()); return y === z ? String(y) : `${y}–${String(z).slice(2)}`; };
/**
 * Over the shape: the day read (`day`) and the times before this one, each past the furthest of its own days and of those
 * its words cross, the words whole and `inset` in from the chart's left edge.
 * @param {Gap} gap @param {Tone} tone @param {() => number} day @param {() => number} inset
 */
export const gapNames = ({ last, ratio, under, spells, within }, tone, day, inset) => new Custom({
  draw(g, { time, scale }) {
    const at = Math.round(time.x(day()));
    if (at >= 0 && at <= time.width) (g.strokeStyle = tone("ink")), (g.lineWidth = 3), g.beginPath(), g.moveTo(at, scale.y(1)), g.lineTo(at, scale.y(ratio[day()])), g.stroke();
    const taken = /** @type {[number, number][]} */ ([]);
    (g.textAlign = "center"), (g.textBaseline = "alphabetic");
    for (const s of spells.slice(0, -1).sort((a, b) => b.days - a.days)) {
      const l = time.x(s.a), r = time.x(s.b);
      if (r < 0 || l > time.width) continue;
      const head = years(s.a, s.b), when = `${WHOLE.format(s.days)} ${s.days > 1 ? "days" : "day"} this ${under ? "low" : "high"}`;
      g.font = FONT;
      const half = g.measureText(when).width / 2, x = Math.min(Math.max((Math.max(l, 0) + Math.min(r, time.width)) / 2, half + inset()), time.x(last) - 9 - half);
      // (Words that would touch a longer time's, or stand over its days, wait for a closer look.)
      const crowded = taken.some(([from, to]) => x - half < to && x + half > from);
      taken.push([l, r]);
      if (crowded) continue;
      taken.push([x - half, x + half]);
      const a = Math.floor(time.index(Math.max(0, Math.min(l, x - half - AIR)))), b = Math.ceil(time.index(Math.min(time.width, Math.max(r, x + half + AIR))));
      const y = scale.y(within(Math.max(FROM, a), Math.min(last, b))[under ? 0 : 1]) + (under ? SIZE + 6 : -SIZE - 12);
      for (const [text, font, colour, dy] of /** @type {[string, string, string, number][]} */ ([[head, BOLD, "ink", 0], [when, FONT, "text", SIZE + 4]])) (g.font = font), (g.fillStyle = tone(colour)), g.fillText(text, x, y + dy);
    }
  },
}, { over: true });
export const FONT = `500 ${SIZE}px Inter, -apple-system, system-ui, sans-serif`, BOLD = FONT.replace("500", "650");
