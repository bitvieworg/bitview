// @ts-check
// What 2009 still tells: whose it likely is, and the week that moved more of it than many years before.
// The year's colour is what's still there. What moved is in ink, in both pictures: pale for all the years, full for the week.

import { dated, monthDay } from "/modules/bitview-charts/dates.js";
import { FACE, clean, part, put as box, write } from "./canvas.js";
import { clock, time } from "./data.js";
import { finger } from "./finger.js";
import { amount, whole } from "./story.js";
/** @typedef {import("./data.js").Day} Day @typedef {import("./poster.js").Box} Box */
/** @typedef {{ first: number, last: number, moved: number, since: number | null, years: number, before: number }} Week first, last: its days; since: the year a week last moved as much, null when none did;
 * years: how many years up to it moved less than half as much together, and before: what moved in them */

const YEAR = 2009, WEEK = 7;
const EARLY = 2011; // until then 2009's bitcoin still moved by the tens of thousands in a week, so the week told is the greatest after it
const PLAIN = `500 13px ${FACE}`;

/** The greatest week since the early years. A greater one to come takes its place by itself.
 * @param {Day[]} days @returns {Week | null} */
function greatest(days) {
  const moved = (/** @type {number} */ last) => days[last - WEEK].left - days[last].left, year = (/** @type {number} */ i) => new Date(days[i].time).getUTCFullYear();
  let last = 0, most = 0;
  for (let i = WEEK; i < days.length; i++) if (year(i - WEEK + 1) > EARLY && moved(i) > most) [last, most] = [i, moved(i)];
  if (!last) return null;
  const first = last - WEEK + 1;
  let earlier = first - 1; while (earlier >= WEEK && moved(earlier) < most) earlier--;
  const on = new Map(days.map((day, i) => [day.time, i])), eve = new Date(days[first - 1].time);
  let years = 0, before = 0;
  for (let n = 1; ; n++) {
    const from = on.get(Date.UTC(eve.getUTCFullYear() - n, eve.getUTCMonth(), eve.getUTCDate())), sum = from === undefined ? Infinity : days[from].left - days[first - 1].left;
    if (sum * 2 >= most) break;
    [years, before] = [n, sum];
  }
  return { first, last, moved: most, since: earlier >= WEEK ? year(earlier) : null, years, before };
}

/** Whether there are years before the week to set beside it: two at least, or they'd say little. @param {Week} week */
const outdid = (week) => week.years > 1 && week.before > 0;

/** All these pictures are made of. @param {Awaited<ReturnType<typeof import("./data.js").read>>["days"]} days */
export async function read(days) {
  const { days: left, others: [mined, gone] } = await days(YEAR, false, ["patoshi_supply", "patoshi_outflow_cumulative"]);
  // Those of 2009 that likely are Satoshi's. What moved of theirs later is all taken off here, though a little of it was mined in 2010
  const theirs = left.map((/** @type {Day} */ _, /** @type {number} */ i) => mined[0] - (gone[i] - gone[0]));
  const week = greatest(left);
  return { left, theirs, satoshis: week ? gone[week.last] - gone[week.first - 1] : 0, week };
}

/** @param {Awaited<ReturnType<typeof read>>} data @param {{ colour: string, millions: (v: number) => string, now: number, go: (t: number, first: boolean) => void }} page */
export function early({ left, theirs, satoshis, week }, { colour, millions, now, go }) {
  const inside = part(".inside"), one = part(".week"), last = left.length - 1, others = left.map((day, i) => day.left - theirs[i]);
  const about = (/** @type {number} */ v) => whole(Number(v.toPrecision(2)));
  /** @type {import("./canvas.js").Room} */ let room;
  const mixed = (/** @type {number} */ share) => `color-mix(in srgb, ${colour} ${share}%, ${room.ground})`;
  /** @param {CanvasRenderingContext2D} c @param {string} text @param {Box} at @param {string} ink @param {string} [cut] */
  const put = (c, text, at, ink, cut = room.ground) => box(c, text, at, ink, cut);
  const moved = () => `color-mix(in srgb, ${room.ink} 40%, ${room.ground})`;
  const tall = (/** @type {HTMLCanvasElement} */ canvas, /** @type {number} */ shape) => Math.min(560, canvas.clientWidth * shape, room.beside ? room.beside - FOOT : Infinity);

  const FOOT = 26, AIR = 4;
  /** All of 2009 when it ended, one height for each bitcoin: Satoshi's below, everybody else's above, and what has become of them since. @param {number} t */
  function names(t) {
    const { c, w, h } = clean(inside.canvas, tall(inside.canvas, 1.1) + FOOT), high = h - FOOT, x = (/** @type {number} */ i) => (i / last) * w, y = (/** @type {number} */ v) => high * (1 - v / left[0].left), split = y(theirs[0]);
    // What moved stands right of the steep years, so that they cut no letter
    const flat = Math.min(others.findIndex((v) => v - others[last] < others[0] * 0.1), Math.floor(last * 0.4)), from = x(flat) + AIR, band = split - y(theirs[0] + others[flat]), top = split - band - AIR;
    put(c, "NOT SATOSHI’S", { x: from, y: 0, w: w - from, h: top * 0.52 - AIR / 2 }, moved()); put(c, `${about(others[0] - others[last])} MOVED`, { x: from, y: top * 0.52 + AIR / 2, w: w - from, h: top * 0.48 - 2 * AIR }, moved());
    c.fillStyle = colour; c.beginPath(); c.moveTo(0, split - AIR); others.forEach((v, i) => c.lineTo(x(i), y(theirs[0] + v) - AIR)); c.lineTo(w, split - AIR); c.fill();
    const low = y(theirs[0] + others[last]) - AIR, own = split - AIR - low; if (own > 14) put(c, `${about(others[last])} STILL HERE`, { x: from + 4, y: low + own * 0.2, w: w - from - 14, h: own * 0.6 }, room.ground, colour);
    // Satoshi's: in colour what's still there, in pale ink what isn't, should it ever move
    const below = high - split, said = (/** @type {string} */ ink, /** @type {string} */ cut) => { put(c, "LIKELY", { x: 0, y: split, w, h: below * 0.3 - AIR / 2 }, ink, cut); put(c, "SATOSHI", { x: 0, y: split + below * 0.3 + AIR / 2, w, h: below * 0.7 - AIR / 2 }, ink, cut); };
    if (theirs[last] < theirs[0] * 0.99) said(moved(), room.ground);
    c.save(); c.beginPath(); c.moveTo(0, high); theirs.forEach((v, i) => c.lineTo(x(i), y(v))); c.lineTo(w, high); c.clip(); c.fillStyle = room.ground; c.fillRect(0, split, w, below); c.fillStyle = mixed(45); c.fillRect(0, split, w, below); said(colour, mixed(45)); c.restore();
    c.font = PLAIN; c.fillStyle = room.ink; c.textBaseline = "alphabetic"; c.textAlign = "left"; c.fillText(`${dated(left[0].time, true)}: ${amount(left[0].left)}`, 0, h - 7); c.textAlign = "right"; c.fillText(`Today: ${amount(left[last].left)} bitcoin`, w, h - 7);
    if (t < now) {
      const i = Math.max(0, Math.min(last, Math.round((time(t) - left[0].time) / 864e5))), px = x(i), py = y(left[i].left) - AIR;
      c.fillStyle = room.ground; c.fillRect(px - 3, py, 6, high - py); c.fillStyle = room.ink; c.fillRect(px - 1, py, 2, high - py); c.beginPath(); c.arc(Math.max(6, px), Math.max(6, py), 6, 0, 7); c.fill();
      write(inside.strong, `On ${dated(left[i].time, true)}, everybody else still had ${about(others[i])} of their ${about(others[0])}.`);
    } else write(inside.strong, `About ${about(theirs[last])} bitcoin from ${YEAR} never moved and are likely Satoshi’s.`);
  }

  /** The years before, and the week: their heights are what moved. */
  function weeks() {
    if (!week) return;
    // Beside the words on a wide screen, it takes the screen's height
    const GAP = 20, { c, w, h } = clean(one.canvas, room.beside || tall(one.canvas, 1.18)), FIGURE = 0.4, end = 0.18 * FIGURE; // end: the last comma hangs under its number
    const rows = /** @type {[string, number, string, string][]} */ ([[`${week.years} YEARS BEFORE`, week.before, moved(), ""], ["ONE WEEK", week.moved, room.ink, " BITCOIN"]]).slice(outdid(week) ? 0 : 1);
    const unit = (h - GAP * (rows.length - 1)) / (rows.reduce((s, [, v]) => s + v, 0) + week.moved * end); let y = 0;
    for (const [name, v, ink, of] of rows) {
      const all = v * unit, air = all * 0.025;
      put(c, name, { x: 0, y, w, h: all * (1 - FIGURE) - air }, ink); put(c, whole(v) + of, { x: 0, y: y + all * (1 - FIGURE), w, h: all * FIGURE }, ink); y += all + GAP;
    }
  }

  const worthNow = theirs[last] * left[last].price;
  inside.more.innerHTML = `Satoshi is the name Bitcoin’s inventor used, and nobody knows who that was. New bitcoin goes to miners, and one early miner left <a href="https://bitslog.com/2013/04/17/the-well-deserved-fortune-of-satoshi-nakamoto/">a pattern of their own</a> behind. People who studied it think that miner was Satoshi, so the ${about(theirs[last])} is an estimate.${worthNow < 1e6 ? "" : ` It’s worth ${millions(worthNow)} now.`}`;
  one.el.toggleAttribute("hidden", !week);
  if (week) {
    const { first, last: end, since } = week, start = new Date(left[first].time), stop = new Date(left[end].time);
    const years = start.getUTCFullYear() !== stop.getUTCFullYear(), months = years || start.getUTCMonth() !== stop.getUTCMonth();
    const when = `${(years ? dated : monthDay)(start, true)} to ${months ? dated(stop, true) : `${stop.getUTCDate()}, ${stop.getUTCFullYear()}`}`;
    const worth = left.slice(first, end + 1).reduce((s, d, i) => s + (left[first + i - 1].left - d.left) * d.price, 0);
    write(/** @type {Element} */ (one.el.querySelector(".when")), when);
    write(one.strong, `The most bitcoin from ${YEAR} ${since === null ? "ever to move in a week" : `to move in a week since ${since}`}.`);
    write(one.more, `${whole(week.moved)} bitcoin moved, worth ${millions(worth)}. ${satoshis ? `About ${whole(satoshis)} of it carries` : "None of it carries"} the pattern that points to Satoshi. Nobody can tell who moved it, or why.`);
  }
  const along = (/** @type {number} */ x, /** @type {boolean} */ first) => { const { clientWidth: w } = inside.canvas; go(x > w - 14 ? now : clock(left[0].time + (Math.max(0, x) / w) * (left[last].time - left[0].time)), first); };
  finger(inside.canvas, { slide: along, tap: (x) => along(x, true) });
  let drawn = "", at = NaN;
  return {
    /** Draws only what changed. @param {number} t the page's date @param {import("./canvas.js").Room} on */
    draw(t, on) {
      const size = [on.ground, inside.canvas.clientWidth, one.canvas.clientWidth, innerHeight, devicePixelRatio].join(), fresh = size !== drawn; room = on; drawn = size;
      const seen = Math.max(clock(left[0].time), t); if (fresh || seen !== at) names(seen); at = seen; if (fresh) weeks();
    },
  };
}
