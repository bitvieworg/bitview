// @ts-check
// One year's story: its name at the size the year had when it ended, eaten away from the top as its bitcoin moved on. Over it, the date it fell to half, and a day far out of line with the others.

import { FACE, density } from "./canvas.js";
import { stamp } from "./letters.js";
/** @typedef {import("./data.js").Vintage} Vintage @typedef {import("./data.js").Day} Day */

export const whole = (/** @type {number} */ v) => Math.round(v).toLocaleString("en-US");
export const dollars = (/** @type {number} */ v) => (v ? `$${v < 10 ? v.toFixed(2) : whole(v)}` : "no price");
export const amount = (/** @type {number} */ v) => (v < 1e6 ? whole(v) : `${(v / 1e6).toFixed(1)} million`);
export const date = (/** @type {number} */ ms, /** @type {"long" | "short"} */ month = "long") => new Date(ms).toLocaleDateString("en-GB", { day: "numeric", month, year: "numeric", timeZone: "UTC" });

const PART = 0.02, TIMES = 4, NEAR = 30;
/** The day furthest out of line, if there is one: at least a fiftieth of the year left in it, and four times what went on any of the 30 days before and after. @param {Day[]} days */
function alone(days) {
  const moved = days.map((day, i) => (i ? days[i - 1].left - day.left : 0));
  /** @type {{ day: Day, before: number, moved: number, times: number } | null} */ let best = null;
  for (let i = 1; i < days.length; i++) {
    if (moved[i] < PART * days[0].left) continue;
    const others = [...moved.slice(Math.max(1, i - NEAR), i), ...moved.slice(i + 1, i + 1 + NEAR)], times = moved[i] / Math.max(1, ...others);
    if (others.length >= NEAR && times >= TIMES && times > (best?.times ?? 0)) best = { day: days[i], before: days[i - 1].left, moved: moved[i], times };
  }
  return best;
}

const ROW = 17, AIR = 9, TOP = 2 * ROW + AIR, FOOT = 26, SPLIT = 5; // TOP: room for the words of a date right after the year ended
/** @param {HTMLCanvasElement} canvas @param {Day[]} days */
export const scale = (canvas, days) => {
  const w = canvas.clientWidth, h = canvas.clientHeight - TOP - FOOT, from = days[0].time, to = Math.max(from + 1, days[days.length - 1].time), most = days.reduce((m, d) => Math.max(m, d.left), 0);
  return { w, h, x: (/** @type {number} */ time) => ((time - from) / (to - from)) * w, y: (/** @type {number} */ left) => TOP + h * (1 - left / most), time: (/** @type {number} */ x) => from + (x / w) * (to - from) };
};

/** Words on a stem planted in the curve: a place on the curve, the words' box, and how they stand to the stem.
 * @typedef {{ px: number, py: number, high: number, rows: string[] }} Mark high: the top of the drop it marks, py itself for a mere date
 * @typedef {{ mark: Mark, l: number, r: number, t: number, b: number, side: "left" | "right" | "over" }} Flag */
const BOLD = `700 14px ${FACE}`, PLAIN = `500 14px ${FACE}`, OFF = 8;

/** Finds every mark's words a place over the curve, so that they touch neither the curve, nor each other, nor a stem. The set of places that needs the shortest stems wins. Where there is no room for all, a date goes before a day out of line does.
 * @param {CanvasRenderingContext2D} c @param {Mark[]} marks @param {number} right the picture's right edge @param {(x: number) => number} curve its height at a place @param {number} air between the words of two marks @returns {Flag[]} */
function flags(c, marks, right, curve, air) {
  const long = marks.map(({ rows }) => Math.ceil(rows.reduce((w, row, i) => { c.font = i ? PLAIN : BOLD; return Math.max(w, c.measureText(row).width); }, 0)));
  const crossed = (/** @type {number} */ x, /** @type {number} */ from, /** @type {number} */ to, /** @type {Flag} */ o) => x > o.l - 5 && x < o.r + 5 && from < o.b + 2 && to > o.t - 2;
  let best = { cost: Infinity, set: /** @type {Flag[]} */ ([]) };
  /** @param {number[]} rest @param {Flag[]} set @param {number} cost */
  const next = (rest, set, cost) => {
    if (cost >= best.cost) return;
    if (!rest.length) { best = { cost, set }; return; }
    for (const i of rest) {
      const mark = marks[i], { px, high, rows } = mark, tall = rows.length * ROW, left = rest.filter((k) => k !== i);
      /** The lowest place on each side of its stem; every one is tried, for the lowest alone can take another mark's only place @type {Flag[]} */ const places = [];
      for (const [side, l] of /** @type {const} */ ([["right", px + OFF], ["left", px - OFF - long[i]], ["over", px - long[i] * 0.2], ["over", px - long[i] * 0.5], ["over", px - long[i] * 0.8], ["over", Math.min(px, right - long[i])]])) {
        if (l < 0 || l + long[i] > right + 1) continue;
        for (let b = Math.min(high, curve(l)) - AIR; b >= tall; b -= 3) {
          const flag = { mark, l, r: l + long[i], t: b - tall, b, side }, to = side === "over" ? b : b - tall;
          if (set.some((o) => (flag.l < o.r + 8 && flag.r > o.l - 8 && flag.t < o.b + air && flag.b > o.t - air) || crossed(px, to, high, o) || crossed(o.mark.px, o.side === "over" ? o.b : o.t, o.mark.high, flag))) continue;
          places.push(flag); break;
        }
      }
      for (const place of places.sort((a, b) => b.b - a.b)) next(left, [...set, place], cost + high - place.b);
      if (!places.length) next(left, set, cost + (high < mark.py ? 1e5 : 1e4));
    }
  };
  next(marks.map((_, i) => i), [], 0);
  return best.set;
}

/** The picture without the finger, kept: while one slides only its line moves. @type {{ canvas: HTMLCanvasElement, of: string } | null} */ let still = null;
/** @typedef {{ colour: string, ground: string, ink: string }} Colours */
/** @param {HTMLCanvasElement} on @param {Vintage} year @param {Day[]} days @param {Colours} o @param {number} d */
function picture(on, year, days, { colour, ground, ink }, d) {
  const wide = Math.round(on.clientWidth * d), high = Math.round(on.clientHeight * d), of = [year.year, days.length, wide, high, colour, ground].join();
  if (still?.of === of) return still.canvas;
  const canvas = still?.canvas ?? document.createElement("canvas"), c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), { w, h, x, y } = scale(on, days), last = days.length - 1, base = TOP + h, mixed = (/** @type {number} */ part) => `color-mix(in srgb, ${colour} ${part}%, ${ground})`;
  canvas.width = wide; canvas.height = high; c.scale(d, d);
  // The whole name, faint; then what was left, day by day, in full colour
  const figures = [...String(year.year)], long = (w - SPLIT * (figures.length - 1)) / figures.length, pen = Math.min(h * 0.09, long * 0.09);
  const name = (/** @type {string} */ ink, /** @type {string} */ cut) => figures.forEach((figure, i) => stamp(c, figure, { x: i * (long + SPLIT), y: TOP, w: long, h }, { ink, cut, pen }));
  name(mixed(20), ground);
  // (Level to the right edge: a year's first day is its only one)
  c.save(); c.beginPath(); c.moveTo(0, base); for (const day of days) c.lineTo(x(day.time), y(day.left)); c.lineTo(w, y(days[last].left)); c.lineTo(w, base); c.closePath(); c.clip();
  c.fillStyle = mixed(45); c.fillRect(0, TOP, w, h); name(colour, mixed(45)); c.restore();
  c.font = `500 13px ${FACE}`; c.fillStyle = ink; c.textBaseline = "alphabetic";
  c.textAlign = "left"; c.fillText(date(days[0].time), 0, base + 19); c.textAlign = "right"; c.fillText("Today", w, base + 19);

  const told = (/** @type {Day} */ day) => `${date(day.time, "short")}${day.price ? `, at ${dollars(day.price)}` : ""}`, odd = alone(days);
  /** @type {Mark[]} */ const marks = [], half = days.find((v) => v.left <= days[0].left / 2);
  if (half) marks.push({ px: x(half.time), py: y(half.left), high: y(half.left), rows: ["Half had moved by", told(half)] });
  if (odd) marks.push({ px: x(odd.day.time), py: y(odd.day.left), high: y(odd.before), rows: [`${whole(odd.moved)} moved on in a day`, told(odd.day)] });
  // As far apart as there is room for: two marks close together read as one
  const height = (/** @type {number} */ at) => y(days[Math.max(0, Math.min(last, Math.floor((at / w) * last)))].left);
  let placed = /** @type {Flag[]} */ ([]);
  for (const air of [30, 24, 18, 12, 6]) { const set = flags(c, marks, w, height, air); if (set.length > placed.length) placed = set; if (placed.length === marks.length) break; }
  for (const { mark: { px, py, high, rows }, l, r, t, b, side } of placed) {
    c.strokeStyle = ink; c.lineWidth = 1.5; c.beginPath(); c.moveTo(px, high); c.lineTo(px, side === "over" ? b + 3 : t + 2); c.stroke();
    // A date is a dot, a day out of line the whole of its drop
    c.fillStyle = ground; c.beginPath(); c.roundRect(px - 5.5, high - 5.5, 11, py - high + 11, 5.5); c.fill(); c.fillStyle = ink; c.beginPath(); c.roundRect(px - 4, high - 4, 8, py - high + 8, 4); c.fill();
    c.textAlign = side === "left" ? "right" : "left"; rows.forEach((row, i) => { c.font = i ? PLAIN : BOLD; c.fillText(row, side === "left" ? r : l, t + 13 + i * ROW); });
  }
  still = { canvas, of };
  return canvas;
}

/** @param {HTMLCanvasElement} canvas @param {Vintage} year @param {Day[]} days @param {number} time where the finger is @param {Colours} colours @returns {Day | undefined} the day under the finger */
export function draw(canvas, year, days, time, colours) {
  const c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), d = density(), kept = picture(canvas, year, days, colours, d), last = days.length - 1;
  if (canvas.width !== kept.width || canvas.height !== kept.height) { canvas.width = kept.width; canvas.height = kept.height; }
  c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, canvas.width, canvas.height); c.drawImage(kept, 0, 0); c.scale(d, d);
  if (time < days[0].time || time >= days[last].time) return undefined;
  // The finger's line stands in what was left that day, under every word
  const { h, x, y } = scale(canvas, days), under = days[Math.floor(((time - days[0].time) / (days[last].time - days[0].time)) * last)], px = x(under.time), py = y(under.left);
  c.fillStyle = colours.ink; c.fillRect(px - 1, py, 2, TOP + h - py);
  c.beginPath(); c.arc(Math.max(6, Math.min(canvas.clientWidth - 6, px)), py, 6, 0, 7); c.fill(); // whole at both ends too
  return under;
}
