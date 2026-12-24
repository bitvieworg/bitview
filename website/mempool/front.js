// @ts-check
// The first screen's line, drawn on a canvas that scrolls with the page: each group a stretch of it, you a piece of your own. It draws only while something on it moves.
import { DAY, INK, NIGHT, groupColour, inkOn } from "./colours.js";
import { drawable, figure } from "./figures.js";
import { Way, clamp } from "./way.js";
/** @import { RGB } from "./colours.js" @import { Measures } from "./way.js" @import { Queue } from "./queue.js" */

/** @typedef {[number, number]} Stretch from and to, along the line */
/** `at`: where it's drawn, in vB, on its way to `to`. `grow`: 0 to 1, as it comes in. `time`: said on it only when it isn't its group's. `mid`: its middle, along the line.
 * @typedef {{ at: number, to: number, grow: number, price: string, time: string, mid?: number }} Yours */
/** The other offer, where it stands: a price to press, and its time when that isn't its group's. `mid`: its middle along the line, once it's drawn. @typedef {{ to: number, price: string, time: string, mid?: number }} Other */
/** `moment`: seconds into a block's run, 0 when there is none. `goes`: yours goes with it. `held`: under a finger. `dt`: seconds since the last frame. `still`: nothing glides.
 * @typedef {{ moment: number, goes: boolean, held: boolean, dt: number, still: boolean, dark: boolean }} Now */

const FONT = '"Helvetica Neue", Helvetica, Arial, sans-serif';
/** A block's run, in seconds: the front leaves, the turns pass it on, the end arrives last. */
const RUN = { front: 0.3, leave: 0.8, lag: 0.08, pass: 0.5, move: 1 };
/** When the run is over and the new line stands. */
export const STANDS = RUN.front + RUN.lag + RUN.pass + RUN.move;

/** Slow off the mark, then quick, then a long settling. @param {number} x */
const ease = (x) => { const p = clamp(x), q = (1 - p) ** 3; return (p * p) / (p * p + q); };
/** @param {RGB} a @param {RGB} b @param {number} t */
const mix = (a, b, t) => /** @type {RGB} */ (a.map((v, i) => Math.round(v + (b[i] - v) * t)));
/** @param {RGB} colour */
const css = (colour) => `rgb(${colour})`;

/** What is left of some stretches beside one that is taken. @param {Stretch[]} parts @param {Stretch | null} taken @returns {Stretch[]} */
const without = (parts, taken) => (taken ? parts.flatMap(([a, b]) => /** @type {Stretch[]} */ (a < taken[1] && b > taken[0] ? [[a, taken[0]], [taken[1], b]] : [[a, b]])) : parts);

export class Front extends Way {
  /** @type {Yours | null} */ you = null;
  /** @type {Other | null} */ other = null;
  /** The middle of yours along the line, for the finger. */ spot = 0;
  /** Where each group's edge was before the last look, and how far it has slid from there, 0 to 1. @type {number[] | null} */ from = null;
  slid = 1; sharp = 1;
  /** What each group's edge keeps clear of a turn by. @type {{ by: number, to: number }[]} */ nudges = [];
  /** Whether something on the line still moves. */ moves = false;

  /** @param {HTMLCanvasElement} canvas @param {Queue} queue @param {(k: number) => string} time what a group says of its time */
  constructor(canvas, queue, time) {
    super(queue);
    this.canvas = canvas;
    this.pen = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
    this.time = time;
  }
  /** @param {Measures} all */
  fit(all) {
    this.size(all);
    this.sharp = Math.min(3, devicePixelRatio);
    this.canvas.width = Math.round(all.w * this.sharp);
    this.canvas.height = Math.round(all.h * this.sharp);
  }
  /** After new numbers. @param {boolean} ran a block has just taken the first group */
  look(ran) {
    this.slid = this.from ? 0 : 1;
    this.from = this.queue.starts.map((_, k) => this.queue.edge(k));
    if (this.you && ran) this.you.at = Math.max(0, this.you.at - this.queue.old.gone);
    this.measure();
  }
  /** Yours: where it stands and what it says; null takes it away. @param {Omit<Yours, "at" | "mid"> | null} yours */
  put(yours) { this.you = yours && { ...yours, at: this.you?.at ?? yours.to, mid: this.you?.mid }; }

  /** A colour never changes right at a turn: a square of it at least, so the line stays one. `s` is where the edge of group `k` would be. @param {number} k @param {number} s @param {Now} now */
  nudge(k, s, { moment, dt, still }) {
    const { top, lane, thick, gap } = this.is, nudge = (this.nudges[k] ??= { by: 0, to: 0 }), clear = thick + gap / 2;
    const turn = top + Math.round((s - top) / lane) * lane, off = s - turn;
    nudge.to = k && !moment && Math.abs(off) < clear ? (off < 0 ? -clear : clear) - off : 0;
    if (still || Math.abs(nudge.to - nudge.by) < 0.4) nudge.by = nudge.to;
    else { nudge.by += (nudge.to - nudge.by) * (1 - Math.exp(-dt * 9)); this.moves = true; }
  }

  /** @param {Now} now @returns {boolean} whether something still moves */
  draw(now) {
    const { moment, dt, still, dark } = now, { queue, beyond, pen: c } = this, { starts, first, rest } = queue, { w, h, top, scale, gap } = this.is, look = dark ? NIGHT : DAY;
    this.moves = false;
    if (this.slid < 1) { this.slid = still ? 1 : Math.min(1, this.slid + dt / 0.7); this.moves = this.slid < 1; }
    const groups = starts.length - 1, whole = first * scale, seen = top + (Math.floor((h - top) / this.pitch) + 1) * this.is.lane, slide = (1 - this.slid) ** 3;
    // A block's run: the first group leaves, those behind it take its place.
    const jump = ease((moment - 0.05) / 0.01);
    const left = (/** @type {number} */ s) => (still ? jump : ease((moment - (RUN.front * s) / (whole || 1)) / RUN.leave)) * (whole + beyond);
    const passed = (/** @type {number} */ s) => (still ? jump : ease((moment - RUN.front - RUN.lag - RUN.pass * clamp((s - whole) / (h * 3))) / RUN.move));
    const at = (/** @type {number} */ s, /** @type {boolean} */ leaves) => (!moment ? s : leaves ? s - left(s) : s - whole * passed(s));
    c.setTransform(this.sharp, 0, 0, this.sharp, 0, 0);
    c.clearRect(0, 0, w, h);

    const you = this.you?.grow ? this.stretchOfYours(this.you, now, left, at) : null;
    if (you) this.spot = (you[0] + you[1]) / 2;
    /** Where the line has something on it. @type {Stretch[]} */ const covered = [];
    const round = Math.min(this.is.thick * 0.16, 14);
    const fill = (/** @type {number} */ a, /** @type {number} */ b, /** @type {number[]} */ ends, /** @type {string} */ colour) => { c.beginPath(); this.trace(c, a, b, ends); c.fillStyle = colour; c.fill(); };
    /** One colour's stretch, or what is left of it beside yours. */
    const stretch = (/** @type {number} */ a, /** @type {number} */ b, /** @type {string} */ colour) => {
      const put = (/** @type {number} */ a, /** @type {number} */ b, /** @type {number[]} */ ends) => {
        if (b - a < 0.8) return;
        covered.push([a, b]);
        if (b > -beyond && a < seen) fill(Math.max(a, -beyond), Math.min(b, seen), ends, colour);
      };
      if (!you || a >= you[1] || b <= you[0]) return put(a, b, [round, round]);
      const before = you[0] - this.is.hair, after = you[1] + this.is.hair, least = Math.max(0.8, this.is.thick * 0.35), beside = Math.min(round, 3);
      if (before - a > least) put(a, before, [round, beside]);
      if (b - after > least) put(after, b, [beside, round]);
    };

    /** @type {{ k: number, a: number, b: number, colour: RGB }[]} */ const drawn = [];
    // (Each edge as it slides from where it was; the last group's end follows the queue's.)
    const edges = starts.map((v, k) => this.along(v) + (k < groups ? ((this.from?.[k] ?? v) - v) * scale * slide : 0));
    for (let k = 0; k < groups; k++) this.nudge(k, edges[k], now);
    for (let k = 0; k < groups; k++) {
      const s = edges[k], end = edges[k + 1], nudge = this.nudges[k].by, nudgeEnd = k + 1 === groups || (moment && !k) ? 0 : this.nudges[k + 1].by;
      // The front has no beginning: the line goes out of the screen there.
      const a = k ? at(s, false) + nudge - (moment && k === 1 ? beyond * passed(s) : 0) : (moment ? at(s, true) : 0) - beyond, b = at(end, !k) + nudgeEnd;
      if (starts[k + 1] <= starts[k] || (!moment && a > seen)) { if (b > a) covered.push([a, b]); continue; }
      const own = groupColour(look, k), colour = moment && k ? mix(own, groupColour(look, k - 1), passed(s)) : own;
      stretch(a + gap / 2, b - gap / 2, css(colour));
      drawn.push({ k, a, b, colour });
    }
    if (you) { fill(...you, [3, 3], look.you); covered.push(you); }

    // Where nobody stands the bare track shows.
    const track = (/** @type {number} */ a, /** @type {number} */ b) => { if (b - a > gap * 2.5) fill(a + gap / 2, b - gap / 2, [round, round], look.track); };
    let bare = -beyond;
    for (const [a, b] of covered.sort((a, b) => a[0] - b[0])) {
      if (a > bare) track(bare, Math.min(a, seen));
      bare = Math.max(bare, b);
    }
    if (!rest) track(bare, seen);

    c.textBaseline = "middle";
    const other = this.other && !moment ? this.markOther(this.other, drawn, you, seen, dark) : null;
    this.writeTimes(drawn, [you, other], moment);
    if (!moment && drawn[0]?.k === 0) this.wayOut(drawn[0].b, drawn[0].colour, dark);
    if (you && this.you) this.writeYours(you, this.you);
    return this.moves;
  }

  /** Yours takes its room out of the line. @param {Yours} you @param {Now} now @param {(s: number) => number} left @param {(s: number, leaves: boolean) => number} at @returns {Stretch} */
  stretchOfYours(you, { moment, goes, held, dt, still }, left, at) {
    const { thick, wide, scale, lane } = this.is, half = (thick * (wide ? 1.9 : 1.55) * (0.6 + 0.4 * you.grow)) / 2;
    if (held || still || Math.abs(you.to - you.at) * scale < 0.4) you.at = you.to;
    else if (!moment) { you.at += (you.to - you.at) * (1 - Math.exp(-dt * 4.2)); this.moves = true; }
    const s = this.along(you.at);
    if (moment) you.mid = goes ? this.stand(s, half) - left(s) : Math.max(half + 4, at(Math.max(this.queue.first * scale, s), false));
    else {
      const to = held ? Math.max(half + 4, s) : this.stand(s, half), off = to - (you.mid ?? to);
      if (still || held || Math.abs(off) < 0.4 || Math.abs(off) > lane) you.mid = to;
      else { you.mid = to - off * Math.exp(-dt * 9); this.moves = true; }
    }
    return [you.mid - half, you.mid + half];
  }

  /** The other offer's mark: its price in a hole in the line, as near its place as it lies whole in its own group, beside yours. Where it finds no room there is none.
   * @param {Other} other @param {{ k: number, a: number, b: number }[]} drawn @param {Stretch | null} you @param {number} seen @param {boolean} dark @returns {Stretch | null} the room it takes */
  markOther(other, drawn, you, seen, dark) {
    const { pen: c } = this, { thick, unit, top, lane, gap } = this.is, line = Math.min(thick * 0.5, 34 * unit), tall = line * 0.46, plain = tall * 1.35, small = other.time ? line * 0.42 : 0, high = line + small;
    this.font(small);
    const under = small && c.measureText(other.time).width;
    this.font(plain);
    const own = drawable(other.price) ? figure(other.price) : null, wide = Math.max(under, own ? (own.wide * tall) / own.high : c.measureText(other.price).width) + line * 0.8;
    const half = (/** @type {number} */ s) => (s < top ? high : wide) / 2, place = this.along(other.to), group = drawn.find(({ a, b }) => place >= a && place <= b);
    // On a straight, or in the middle of a corner; the way out stays free.
    const turn = top + Math.max(0, Math.round((place - top) / lane)) * lane, before = turn === top ? 0 : thick;
    const straight = (/** @type {number} */ s) => s + half(s) <= turn - before || s - half(s) >= turn + thick, corners = wide > thick * 0.85 ? [] : [turn + thick / 2, ...(before ? [turn - thick / 2] : [])];
    const parts = group ? without([[Math.max(group.a, thick * 0.56), Math.min(group.b, seen)]], you) : [];
    const spots = parts.flatMap(([a, b]) => {
      const fits = (/** @type {number} */ s) => s - half(s) - gap >= a - 0.01 && s + half(s) + gap <= b + 0.01;
      const down = high / 2, across = wide / 2, ends = [a + down + gap, a + across + gap, b - down - gap, b - across - gap, turn - before - down, turn - before - across, turn + thick + across];
      return [...[place, ...ends].filter(straight), ...corners].filter(fits);
    });
    other.mid = spots.length ? spots.reduce((a, s) => (Math.abs(s - place) < Math.abs(a - place) ? s : a)) : undefined;
    if (other.mid === undefined) return null;
    const [x, y] = this.point(other.mid), room = half(other.mid) + gap;
    c.beginPath();
    c.roundRect(x - wide / 2, y - high / 2, wide, high, line / 2);
    c.globalCompositeOperation = "destination-out";
    c.fill();
    c.globalCompositeOperation = "source-over";
    this.writePrice(other.price, x, y - small * 0.55, tall, plain, dark ? "#ffffff" : INK);
    if (small) { this.font(small); c.fillText(other.time, x, y + line * 0.36); }
    return [other.mid - room, other.mid + room];
  }
  /** A price round a middle, in our own figures if they have all its signs. @param {string} price @param {number} x @param {number} y @param {number} tall @param {number} size of plain letters @param {string} colour @param {number} [most] how wide it may be */
  writePrice(price, x, y, tall, size, colour, most = Infinity) {
    const { pen: c } = this;
    c.fillStyle = c.strokeStyle = colour;
    c.textAlign = "center";
    if (!drawable(price)) { this.font(Math.round(size)); c.fillText(price, x, y); return; }
    const { d, wide, high, thick: line } = figure(price), k = Math.min(tall / high, most / wide);
    c.save();
    c.translate(x - (wide * k) / 2, y - (high * k) / 2);
    c.scale(k, k);
    c.lineWidth = line;
    c.lineCap = "square";
    c.stroke(new Path2D(d));
    c.restore();
  }

  /** Each group's time: level, on a straight run, or not at all; once for groups that say the same. @param {{ k: number, a: number, b: number, colour: RGB }[]} drawn @param {(Stretch | null)[]} taken @param {number} moment */
  writeTimes(drawn, taken, moment) {
    const { pen: c } = this;
    let said = "";
    c.textAlign = "left";
    for (const { k, a, b, colour } of drawn) {
      if (moment && k && a < this.is.top) continue; // what comes to the front gets its new time there
      const text = this.time(k), parts = taken.reduce(without, /** @type {Stretch[]} */ ([[a, b]]));
      const seat = text !== said && this.seat(parts, text);
      if (!seat) continue;
      said = text;
      c.fillStyle = inkOn(colour);
      this.font(seat.size);
      seat.lines.forEach((line, i) => {
        const x = seat.centred ? seat.x - c.measureText(line).width / 2 : seat.x;
        c.fillText(line, x, seat.y + (i - (seat.lines.length - 1) / 2) * seat.size * 1.08 + seat.size * 0.05);
      });
    }
  }
  /** @param {number} size */
  font(size) { this.pen.letterSpacing = "-0.02em"; this.pen.font = `700 ${size}px ${FONT}`; }
  /** The first straight run with room for the words. @param {Stretch[]} parts @param {string} text */
  seat(parts, text) {
    const { pen: c } = this, { thick, unit, top, lane, left, right } = this.is, size = Math.round(Math.min(thick * 0.4, 30 * unit)), pad = thick * 0.3;
    this.font(size);
    const wide = c.measureText(text).width;
    // (All its words, wherever they have room; only then the first alone, or somewhat smaller.)
    for (const short of [false, true]) for (const [a, b] of parts) {
      if (a < top) {
        // Down from the top: one word under the other, a number with what it counts. At the front they stand below the arrow, or only the first where yours leaves little room.
        const words = text.includes("\n") ? text.split("\n") : text.split(/(?<!\d) /), y = Math.max(a, 0) + pad + (a < 0 ? thick * 0.42 : 0), room = Math.min(b, top + thick * 0.4) - y;
        const lines = short && a < 0 ? words.slice(0, 1) : words, fit = Math.min(1, (thick * 0.8) / Math.max(...lines.map((line) => c.measureText(line).width)), (room - thick * 0.12) / (lines.length * size * 1.08)), tall = lines.length * size * fit * 1.08;
        if (size * fit > 13 && room > tall) return { x: right - thick / 2, y: y + tall / 2, lines, centred: true, size: size * fit };
      }
      const first = Math.max(0, this.laneAt(a));
      for (let i = first; i < first + 3; i++) {
        const begins = top + i * lane, from = Math.max(a, begins), to = Math.min(b, begins + lane);
        const fit = Math.min(1, (to - from - 1.6 * pad) / wide);
        if (fit < (short ? 0.7 : 1)) continue;
        return { x: i % 2 ? left + from - begins + pad : right - (from - begins) - pad - wide * fit, y: top + thick / 2 + i * this.pitch, lines: [text], centred: false, size: size * fit };
      }
    }
    return null;
  }

  /** The way out, at the top of whatever is first: an arrow drawn as the figures are, one line with square ends. @param {number} end where the first stretch ends @param {RGB} colour @param {boolean} dark */
  wayOut(end, colour, dark) {
    const { pen: c } = this, { thick, right } = this.is, inside = end > thick * 0.6;
    const x = right - thick / 2, y = thick * 0.14 + (inside ? 0 : Math.max(0, end)), tall = thick * 0.42, wide = tall * 0.2;
    c.strokeStyle = inside ? inkOn(colour) : dark ? "#ffffff" : INK;
    c.lineWidth = wide;
    c.lineCap = "butt";
    c.lineJoin = "miter";
    c.beginPath();
    c.moveTo(x, y + tall);
    c.lineTo(x, y + wide);
    c.moveTo(x - tall * 0.42, y + tall * 0.5);
    c.lineTo(x, y + tall * 0.08 + wide / 2);
    c.lineTo(x + tall * 0.42, y + tall * 0.5);
    c.stroke();
  }
  /** What yours says, never in a turn: its price, and under it its time when that isn't its group's. @param {Stretch} stretch @param {Yours} you */
  writeYours([a, b], { price, time }) {
    const { pen: c } = this, { thick, unit, top } = this.is, down = b <= top + 1, across = down ? thick : b - a;
    if (!down && this.laneAt(a + 0.5) !== this.laneAt(b - 0.5)) return;
    const [x, middle] = this.point((a + b) / 2), size = time ? Math.round(Math.min(thick * 0.24, 20 * unit)) : 0, y = middle - size * 0.6;
    this.writePrice(price, x, y, thick * (time ? 0.4 : 0.46), Math.min(thick * 0.4, 30 * unit), INK, across * 0.72);
    if (time) { this.font(size); c.fillText(time, x, middle + thick * 0.28); }
  }
}
