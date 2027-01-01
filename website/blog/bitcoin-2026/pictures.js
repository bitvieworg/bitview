// @ts-check
// The pictures of this post that answer a finger (/blog/touch.js): each is drawn from where the finger is, in the film's own
// way, a color as big as its number. `at` is the year or the age that is picked; t the clock, s the seconds since it was picked.
import { DARK, GREEN, INK, LEAF, LILAC, LIME, ORANGE, RED, SKY, TAU, W, WHITE, chance, dots, heap, millions, mix, rect, sign } from "./kit.js";
import { fee, runes, transactions, unmovedFor } from "./numbers.js";

/** @typedef {CanvasRenderingContext2D} C */
/** @typedef {import("./kit.js").Rows} Rows */
const H = 1200, M = 54, IN = W - 2 * M, WORDS = 470;
/** The floor of every column, and the line the handle runs on. */
const FLOOR = 1060, RAIL = 1130;
const whole = (/** @type {number} */ v) => v.toLocaleString("en-US");

/** What says the picture can be slid: a knob under what is picked, an arrow to each side it can go. @param {C} c @param {number} at @param {number} n @param {string} ground @param {string} ink */
function knob(c, at, n, ground, ink) {
  const x = mix(M, W - M, (at + 0.5) / n), r = 50;
  rect(c, M, RAIL - 4, IN, 8, ink), dots(c, [[x, RAIL]], r, ink);
  (c.strokeStyle = ground), (c.lineWidth = 9), (c.lineCap = c.lineJoin = "round"), c.beginPath();
  for (const side of [-1, 1]) if (side < 0 ? at > 0 : at < n - 1) c.moveTo(x + side * 14, RAIL - 15), c.lineTo(x + side * 29, RAIL), c.lineTo(x + side * 14, RAIL + 15);
  c.stroke();
}
/** One column for each value, side by side over the knob: where the i-th stands, and how wide it is. @param {number} i @param {number} n */
const column = (i, n) => { const w = IN / n; return { x: M + i * w + w * 0.06, w: w * 0.88 }; };
/** The picked words, standing up one after the other as they come. @param {C} c @param {Rows} rows @param {string} color @param {number} s */
const say = (c, rows, color, s) => sign(c, rows, M, M, IN, WORDS - M, color, { t: s, from: 0, beat: 0.16, lift: 0.35, gap: 38 });
/** Words have stood up by then. */
const SETTLED = 1;

/** @type {Record<string, import("/blog/touch.js").Picture>} */
export const pictures = {
  years: {
    n: transactions.length, at: transactions.length - 1, what: "Year",
    says: (at) => `${2009 + at}: ${whole(transactions[at])} transactions${runes[at] ? `, ${whole(runes[at])} of them with Runes` : ""}`,
    draw(c, at, _t, s) {
      const n = transactions.length, most = Math.max(...transactions), high = FLOOR - WORDS - 40;
      rect(c, 0, 0, W, H, GREEN);
      transactions.forEach((v, i) => {
        const { x, w } = column(i, n), h = (high * v) / most, r = (high * runes[i]) / most, on = i === at;
        rect(c, x, FLOOR - h, w, h, on ? WHITE : LEAF);
        if (r) rect(c, x, FLOOR - h, w, r, on ? LIME : "#6fc24a");
      });
      say(c, [[`${2009 + at}`, 0.8], [millions(transactions[at]), 1.2], ["TRANSACTIONS", 0.8], .../** @type {Rows} */ (runes[at] ? [[`${millions(runes[at])} WITH RUNES`, 0.7, LIME]] : [])], WHITE, s), knob(c, at, n, GREEN, WHITE);
      return s < SETTLED;
    },
  },
  coins: {
    n: Object.keys(unmovedFor).length, at: Object.keys(unmovedFor).indexOf("1y"), what: "How long",
    says: (at) => { const [age, share] = Object.entries(unmovedFor)[at]; return `${Math.round(share)} of 100 bitcoin hadn’t moved for ${span(age)}`; },
    draw(c, at, t, s) {
      const r = 23, top = WORDS + 10, [age, share] = Object.entries(unmovedFor)[at], still = Math.round(share), line = mix(FLOOR, top, share / 100);
      rect(c, 0, 0, W, H, SKY), rect(c, 0, line, W, H - line, DARK), dots(c, heap(still, 21, r, FLOOR - 4), r, ORANGE);
      // (Those that move can't stand still; they never hop as high as the words.)
      const hops = heap(100 - still, 21, r, line), room = Math.min(120, hops[hops.length - 1][1] - r - top);
      dots(c, hops.map(([x, y], i) => [x + Math.sin(TAU * (t * 0.5 + chance(i + 9))) * 12, y - Math.abs(Math.sin(Math.PI * (t * 1.6 + chance(i)))) * room * (0.25 + 0.75 * chance(i + 5))]), r, ORANGE);
      say(c, [[`${still} OF 100`, 1.3], ["BITCOIN DIDN’T MOVE", 0.8], [`FOR ${span(age).toUpperCase()}`, 0.9]], INK, s), knob(c, at, Object.keys(unmovedFor).length, DARK, WHITE);
      return true;
    },
  },
  fees: {
    // (Before 2012 most transactions paid nothing.)
    n: fee.length - 3, at: fee.length - 4, what: "Year",
    says: (at) => `${2012 + at}: usually ${dollars(fee[at + 3]).toLowerCase()} a transaction${runes[at + 3] ? ", not counting Runes" : ""}`,
    draw(c, at, _t, s) {
      const list = fee.slice(3), most = Math.max(...list), high = FLOOR - WORDS - 40;
      rect(c, 0, 0, W, H, LILAC);
      list.forEach((v, i) => { const { x, w } = column(i, list.length), h = Math.max(4, (high * v) / most); rect(c, x, FLOOR - h, w, h, i === at ? RED : "#a48ae6"); });
      say(c, [[`IN ${2012 + at}`, 0.7], [dollars(list[at]), 1.5], .../** @type {Rows} */ (runes[at + 3] ? [["NOT COUNTING RUNES", 0.5]] : [])], INK, s), knob(c, at, list.length, LILAC, INK);
      return s < SETTLED;
    },
  },
};
/** An age as it's said: "4m" is 4 months. @param {string} age */
function span(age) {
  const n = parseInt(age), unit = age.endsWith("m") ? "month" : "year";
  return `${n} ${unit}${n === 1 ? "" : "s"}`;
}
/** A fee as it's said, in cents under a dollar and to ten cents above, as the count is no finer. @param {number} v */
function dollars(v) {
  return v >= 0.995 ? `$${v.toFixed(1)}0`.replace(".00", "") : v < 0.01 ? "HALF A CENT" : `${Math.round(v * 100)} CENTS`;
}
