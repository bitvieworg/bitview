// @ts-check
// The way the line goes on the first screen: down from the top at the right, then lane after lane. A place in the queue is so many vB from the front; `along` turns it into a
// way along the line, in px, and `point` that into a point; `nearest` and `back` go the other way, from a finger to a place.
// In a turn the line keeps its square shoulders, and what lies in it fans out around the inner end of the slit between two lanes.
/** @import { Queue } from "./queue.js" */

/** @param {number} x */
export const clamp = (x, least = 0, most = 1) => Math.min(most, Math.max(least, x));
/** Groups on the first screen. */
const SHOWN = 2.75;
/** Those behind the groups read one by one take so many lanes: that isn't true to size. */
const REST = 7;
/** How round the shoulders of a turn are, as a part of the line's thickness. */
const BEND = 0.4;

/** Every measure that follows from the screen, in px. `unit` grows with it, so that all keeps its proportions; `gap` is between two groups, `hair` beside yours.
 * @param {number} w @param {number} h */
export function measures(w, h) {
  const wide = w > h, unit = wide ? clamp(Math.min(w / 951, h / 518), 0.8, 2) : clamp(Math.min(w / 402, h / 640), 0.8, 1.6);
  const edge = Math.round(16 * unit), top = Math.round((wide ? 214 : 292) * unit), foot = wide ? 0 : Math.round(68 * unit), lane = w - 2 * edge;
  // Three lanes, and the beginning of the next one.
  const slit = Math.round((wide ? 14 : 16) * unit), thick = Math.min(Math.round((h - foot - top - 3.35 * slit) / 3.12), w * 0.3);
  return { w, h, wide, unit, edge, top, foot, lane, thick, slit, left: edge, right: w - edge, scale: (top + 3 * lane) / (SHOWN * 1e6), gap: 8 * unit, hair: 2.5 * unit };
}

/** @typedef {ReturnType<typeof measures>} Measures */

export class Way {
  /** @type {Measures} */ is = measures(0, 0);
  /** px for a vB behind the groups read one by one. */ restScale = 0;
  /** The last lane. */ last = 0;
  /** From one lane to the next. */ pitch = 0;
  /** So far the line goes on above the screen. */ beyond = 0;
  /** @param {Queue} queue */
  constructor(queue) {
    this.queue = queue;
    this.size(this.is);
  }
  /** @param {Measures} all */
  size(all) {
    this.is = all;
    this.pitch = all.thick + all.slit;
    this.beyond = all.edge + all.thick;
    this.measure();
  }
  /** After new numbers. It ends where a lane does; with nobody behind the groups its bare track goes on. */
  measure() {
    const { read, end, rest } = this.queue, { top, lane, scale } = this.is;
    this.restScale = scale;
    if (end > read) {
      const from = this.along(read), to = top + (this.laneAt(from) + REST) * lane;
      this.restScale = Math.min(scale, (to - from) / (end - read));
    }
    this.last = rest ? Math.max(0, this.laneAt(this.along(end) - 1)) : Infinity;
  }

  /** @param {number} place */
  along(place) {
    const { read } = this.queue;
    return Math.min(place, read) * this.is.scale + Math.max(0, place - read) * this.restScale;
  }
  /** @param {number} s */
  back(s) {
    const { read } = this.queue, { scale } = this.is, end = read * scale;
    return Math.max(0, s <= end ? s / scale : read + (s - end) / this.restScale);
  }
  /** Which lane a way along is on; -1 is the way down from the top. @param {number} s */
  laneAt(s) { return Math.floor((s - this.is.top) / this.is.lane); }

  /** A point of the line: so far along, and `aside` px to the right of its middle, as one walks it. @param {number} s @returns {[number, number]} */
  point(s, aside = 0) {
    const { thick, slit, top, lane, left, right } = this.is;
    if (s < top) return [right - thick / 2 - aside, s];
    const i = this.laneAt(s), x = s - top - i * lane;
    if (!i && x < thick) return this.fan(right - thick, top, 1, 2 + (2 * x) / thick, thick / 2 - aside, 0);
    const turn = i && x < thick ? i - 1 : i < this.last && x > lane - thick ? i : -1;
    if (turn >= 0) {
      const east = turn % 2, round = (2 * (turn === i ? x - lane + thick : x + thick)) / thick;
      return this.fan(east ? right - thick : left + thick, top + turn * this.pitch + thick + slit / 2, east ? 1 : -1, round, thick / 2 + (east ? -aside : aside), slit / 2);
    }
    const y = top + i * this.pitch + thick / 2;
    return i % 2 ? [left + x, y + aside] : [right - x, y - aside];
  }
  /** Around the end of a slit at `x`, `y`, `out` px from it on the side `way`, with round shoulders. `q` goes 0 to 4: over the top, down the side, back below.
   * @param {number} x @param {number} y @param {number} way @param {number} q @param {number} out @param {number} slit @returns {[number, number]} */
  fan(x, y, way, q, out, slit) {
    const X = q < 1 ? q : q < 3 ? 1 : 4 - q, Y = q < 1 ? -1 : q < 3 ? q - 2 : 1, a = Math.min(X, Math.abs(Y)), flat = 1 - BEND;
    let k = 1;
    if (a > flat) {
      const n = 1 + a * a, b = flat * (1 + a);
      k = (b + Math.sqrt(b * b - n * (2 * flat * flat - BEND * BEND))) / n;
    }
    return [x + way * X * out * k, y + Y * (out + slit) * k];
  }
  /** The nearest way along to a point of the screen. @param {number} x @param {number} y */
  nearest(x, y) {
    const { thick, slit, top, lane, left, right } = this.is;
    if (y < top) return Math.max(0, y);
    const i = Math.floor((y - top + slit / 2) / this.pitch), across = clamp(x, left, right - 0.01), way = i % 2 ? across - left : right - across;
    const from = top + i * lane, down = y - top - i * this.pitch;
    // In a turn: how far round the fan it is, 0 to 4.
    const round = (/** @type {number} */ out, /** @type {number} */ dy, /** @type {number} */ half) => {
      const over = Math.max(0.01, Math.abs(dy) - half);
      return out > over ? 2 + clamp(dy / (out + half), -1) : dy < 0 ? out / over : 4 - out / over;
    };
    if (!i && way < thick) return top + clamp((round(thick - way, down, 0) - 2) / 2) * thick;
    if (i && way < thick) return from + clamp((round(thick - way, down + slit / 2, slit / 2) - 2) / 2) * thick;
    if (i < this.last && way > lane - thick) return from + lane - thick + clamp(round(way - lane + thick, down - thick - slit / 2, slit / 2) / 2) * thick;
    return from + way;
  }

  /** The way along where yours can stand, `half` as long as it is: whole on a straight, never in a turn. @param {number} s @param {number} half */
  stand(s, half) {
    const { thick, top, lane, gap, hair } = this.is, least = half + thick * 0.75; // the way out stays free
    s = Math.max(least, s);
    const turn = top + Math.round((s - top) / lane) * lane, clear = half + thick + gap;
    if (Math.abs(s - turn) >= clear) return s;
    // Beside a turn a whole square of the line stays, or yours is the corner itself.
    const spots = [turn - clear, turn - half - (turn === top ? hair : 0), turn + half, turn + clear].filter((x) => x >= least);
    return spots.reduce((a, x) => (Math.abs(x - s) < Math.abs(a - s) ? x : a));
  }

  /** A stretch of the line into a path, its two ends rounded. @param {CanvasRenderingContext2D} c @param {number} a @param {number} b @param {number[]} ends */
  trace(c, a, b, ends) {
    const side = this.is.thick / 2, half = Math.min(side, (b - a) / 2), [A, B] = ends.map((round) => Math.min(round, half));
    const line = (/** @type {number} */ s, /** @type {number} */ aside) => c.lineTo(...this.point(s, aside));
    const round = (/** @type {number} */ s, /** @type {number} */ aside, /** @type {number} */ s1, /** @type {number} */ aside1) => c.quadraticCurveTo(...this.point(s, aside), ...this.point(s1, aside1));
    c.moveTo(...this.point(a + A, side));
    for (const s of this.stops(a + A, b - B)) line(s, side);
    if (B) { round(b, side, b, side - B); line(b, B - side); round(b, -side, b - B, -side); } else line(b, -side);
    for (const s of this.stops(a + A, b - B).reverse()) line(s, -side);
    line(a + A, -side);
    if (A) { round(a, -side, a, A - side); line(a, side - A); round(a, side, a + A, side); }
    c.closePath();
  }
  /** The stops from one way along to another: none on a straight, one every few px in a turn, then the end. @param {number} from @param {number} to */
  stops(from, to) {
    const { top, lane, thick } = this.is, stops = [];
    for (let i = Math.max(0, this.laneAt(from)); i <= Math.min(this.last, this.laneAt(to) + 1); i++) {
      const turn = top + i * lane, a = i ? turn - thick : turn, b = turn + thick, n = Math.ceil((b - a) / 3);
      for (let j = 0; j <= n; j++) { const s = a + ((b - a) * j) / n; if (s > from && s < to) stops.push(s); }
    }
    return [...stops, to];
  }
}
