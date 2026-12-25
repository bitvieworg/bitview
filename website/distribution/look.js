// @ts-check
// What every picture shares: its room, its colors, and the words on the day's pieces.
import { CUTS } from "./cuts.js";

/** How a picture counts: in what, and as shares of the day's whole or as amounts. @typedef {{ m: import("./data.js").Measure, share: boolean }} View */
/** What the page shows this moment: from one view to the next, how far it is, the piece that is spoken of, whether it is in sight, and whether it is near enough to be drawn as sharp as the screen. @typedef {{ from: View, to: View, t: number, piece: number, live: boolean, sharp: boolean }} Moment */
/** One of the day's pieces: `low` and `high` from the picture's top, and whether there is any of it. @typedef {{ name: string, share: string, amount: [string, string], ink: string, color: string, low: number, high: number, there: boolean }} Piece */

export const TOP = 22, AXIS = 46;
export const between = (/** @type {number} */ v, /** @type {number} */ a, /** @type {number} */ b) => Math.max(a, Math.min(b, v));

const NS = "http://www.w3.org/2000/svg";
export const put = (/** @type {Element} */ e, /** @type {Record<string, string | number>} */ at) => { for (const k in at) e.setAttribute(k, String(at[k])); return e; };
export const make = (/** @type {string} */ tag, /** @type {Element} */ into, /** @type {Record<string, string | number>} */ at = {}) => { const e = put(document.createElementNS(NS, tag), at); into.append(e); return /** @type {SVGElement} */ (e); };
export const write = (/** @type {Element} */ e, /** @type {string} */ t) => { if (e.textContent !== t) e.textContent = t; };

/** @type {Map<string, string>} */ const inks = new Map();
/** A color as the page's theme has it now, for a canvas, which can't read `light-dark()`. @param {string} color */
export function ink(color) {
  let c = inks.get(color); if (c) return c;
  const e = document.createElement("i"); e.style.color = color; document.body.append(e); c = getComputedStyle(e).color; e.remove(); inks.set(color, c); return c;
}

const WORDS = "<span></span><b></b><em><b></b> <i></i></em>";
/** The words' own sizes, and how far they have to give way for the widest of all sections to fit: measured once for a width. @type {Map<string, { fit: number, line: number, tall: number, full: number, two: number, year: number }>} */
const sizes = new Map();
export const remeasure = () => { sizes.clear(); inks.clear(); };
/** The room a picture has. @param {HTMLElement} el */
export function placed(el) {
  const W = el.clientWidth, H = el.clientHeight, wide = matchMedia("(min-width: 900px) and (min-height: 600px)").matches, slab = Math.round(wide ? W * .22 : Math.max(W / 3, 144)); // (Under 144 px its words would be too small to read.)
  el.classList.toggle("roomy", slab > 240); el.style.setProperty("--slab", `${slab}px`);
  const key = `${W} ${wide}`; let size = sizes.get(key);
  if (!size && H) {
    const box = document.createElement("div"), probe = document.createElement("div"); box.className = "slab"; probe.style.width = "max-content"; box.append(probe); el.append(box); el.style.setProperty("--fit", "1");
    const look = (/** @type {string} */ name, /** @type {string} */ html) => { probe.className = name; probe.innerHTML = html; return [probe.offsetWidth, probe.offsetHeight]; };
    const widest = Math.max(...CUTS.filter((cut) => cut.parts.length > 2).flatMap((cut) => cut.parts.map((p) => look("one many", `<span>${p.name}</span><b>10%</b><em><b>88.8</b> <i>million</i></em>`)[0])), look("full", "<span>Short term</span><b>100%</b><em><b>14.3</b> <i>million</i></em>")[0]);
    const fit = Math.min(1, (slab - 8) / widest); el.style.setProperty("--fit", String(fit));
    const year = make("text", el.querySelector("svg") ?? el); year.textContent = "2026";
    size = { fit, line: look("one many", "<span>A</span><b>1</b><em></em>")[1], tall: look("one many tall", "<span>A</span><b>1</b><em><b>1</b></em>")[1], full: look("full", "<span>A</span><b>1</b><em><b>1</b></em>")[1] + 4, two: look("two", "<span>A</span><b>1</b><em></em>")[1] + 2, year: /** @type {any} */ (year).getComputedTextLength() };
    year.remove(); box.remove(); sizes.set(key, size);
  }
  if (size) el.style.setProperty("--fit", String(size.fit));
  return { W, H, wide, slab, ratio: Math.min(3, devicePixelRatio || 1), ...(size ?? { fit: 1, line: 19, tall: 34, full: 100, two: 60, year: 32 }) };
}
/** @typedef {ReturnType<typeof placed>} Size */

/** Where each piece of a day stands. It leaves the history at its true height, and where that is too low for its words it widens to a row that holds them, so that no word ever lies on another piece.
 * `to`: where a height of the slab's near side comes to on the far side. @param {Piece[]} pieces from the floor up @param {Size} size @param {number} floor */
export function laid(pieces, size, floor) {
  const n = pieces.length, { line } = size, there = pieces.map((p, j) => ({ p, j })).filter(({ p }) => n <= 2 || p.there), tops = there.map(({ p }) => p.high); // (One of many that isn't there on this day isn't named.)
  for (let k = tops.length - 2; k >= 0; k--) tops[k] = Math.max(tops[k], tops[k + 1] + line);
  tops.forEach((top, k) => { tops[k] = Math.min(top, (k ? tops[k - 1] : floor) - line); }); // (Where the day's whole is lower than all its words, they rise above it.)
  const rows = there.map(({ p, j }, k) => {
    const high = tops[k], low = k ? tops[k - 1] : floor, room = low - high, look = n === 1 ? (room > size.full ? "sole" : "sole one") : n === 2 ? (room > size.full ? "full" : room > size.two ? "two" : "one") : p.low - p.high > size.tall + 8 && room >= size.tall + 5 ? "one many tall" : "one many";
    return { p, j, look, high, low, bent: Math.abs(high - p.high) > .5 || Math.abs(low - p.low) > .5, top: look.includes("tall") || !look.includes("one") ? high + (look.includes("one") ? Math.min(5, (room - size.tall) / 2) : 0) : room < 2.2 * line ? (low + high) / 2 - line / 2 : high + 5 };
  });
  /** @param {number} y */
  const to = (y) => { const r = rows.find(({ p }) => y >= p.high && y <= p.low && p.low > p.high); return r ? r.low - (r.p.low - y) / (r.p.low - r.p.high) * (r.low - r.high) : y; };
  return { rows, to };
}
/** @typedef {ReturnType<typeof laid>} Laid */
/** How far in from its near side the slab has widened: the words begin after it. @param {number} wide */
export const bend = (wide) => Math.round(between(wide * .06, 0, 16));
/** The upper edge of a piece, from its true height to its row's; and all that is under it. @param {number} x0 @param {number} x1 @param {number} y @param {number} to */
export const edge = (x0, x1, y, to, b = bend(x1 - x0)) => `M${x0} ${y}C${x0 + b * .6} ${y} ${x0 + b * .4} ${to} ${x0 + b} ${to}H${x1}`;
export const below = (/** @type {number} */ x0, /** @type {number} */ x1, /** @type {number} */ y, /** @type {number} */ to, /** @type {number} */ floor, b = bend(x1 - x0)) => `${edge(x0, x1, y, to, b)}V${floor}H${x0}Z`;

/** The words of the day's pieces, each in the piece it belongs to, and where each can be pressed. @param {HTMLElement} el */
export function slabWords(el) {
  const slab = /** @type {HTMLElement} */ (el.querySelector(".slab")), meant = /** @type {HTMLElement} */ (el.querySelector(".meant")), boxes = /** @type {HTMLCollectionOf<HTMLElement>} */ (slab.children);
  /** @type {Laid["rows"]} */ let spots = [];
  return {
    /** @param {Laid} laid */
    letter({ rows }) {
      while (slab.children.length < rows.length) slab.insertAdjacentHTML("beforeend", `<div>${WORDS}</div>`);
      spots = rows; rows.toReversed().forEach(({ p, look, top }, k) => { // From the top down.
        const e = boxes[k]; e.hidden = false; e.className = look;
        write(e.children[0], p.name); write(e.children[1], p.share); write(e.children[2].children[0], p.amount[0]); write(e.children[2].children[1], p.amount[1]);
        e.style.cssText = `translate: 0 ${top}px; color: ${p.ink}`;
      });
      for (let k = rows.length; k < boxes.length; k++) boxes[k].hidden = true;
    },
    /** One word for a day that has no pieces. @param {string} word @param {number} [floor] */
    none(word, floor = 0) {
      spots = []; if (!boxes.length) slab.innerHTML = `<div>${WORDS}</div>`;
      [...boxes].forEach((e, k) => { e.hidden = !!k || !word; }); boxes[0].className = "none"; write(boxes[0].children[0], word); boxes[0].style.cssText = `translate: 0 ${floor - 30}px`;
    },
    /** Frames the one that is spoken of, if any. @param {number} piece @param {number} x0 @param {number} x1 */
    frame(piece, x0, x1) {
      const spot = spots.find((s) => s.j === piece); meant.hidden = !spot; if (!spot) return;
      const from = spot.bent ? x0 + bend(x1 - x0) : x0; meant.style.cssText = `translate: ${from}px ${spot.high}px; width: ${x1 - from}px; height: ${spot.low - spot.high}px; color: ${spot.p.ink}`;
    },
    /** The piece at a height, or -1. @param {number} y */
    at(y) { return spots.length < 2 ? -1 : spots.find(({ high, low }) => y >= high && y <= low)?.j ?? -1; },
  };
}
