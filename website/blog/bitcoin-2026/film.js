// @ts-check
// Bitcoin's 2026 as one film: a color is as big as its number, and the words are stretched to fill it. Its screens in
// order, each with its own clock (u, seconds since it began), on the half-second beat.
import { DARK, GREEN, INK, LEAF, LILAC, LIME, ORANGE, RED, SKY, W, WHITE, chance, clipped, dots, fill, heap, mark, mix, out, part, rect, sign, spring, wide, words } from "./kit.js";
import { fee, runes, transactions, unmovedFor } from "./numbers.js";

/** @typedef {CanvasRenderingContext2D} C */
const H = 1440, M = 54, IN = W - 2 * M;
/** X lays the time left over the lower left corner: no word in the last of it. */
const FOOT = 132;
/** The white the sign stands on at the end. The film stops there, and the page's buttons lie over the lower right corner, 80 high: the sign stays above them. */
const BAND = 264;
/** How long each screen stands: its words at a slow reader's pace, and a second to look. (The dots get half of one: the hopping is seen while one reads.) */
const LONG = { busy: 9, still: 4, cheap: 7.5 };
/** @typedef {keyof typeof LONG} Screen */
const NAMES = /** @type {Screen[]} */ (Object.keys(LONG));
/** When each begins. */
export const AT = /** @type {Record<Screen, number>} */ (Object.fromEntries(NAMES.map((k, i) => [k, NAMES.slice(0, i).reduce((a, n) => a + LONG[n], 0)])));
/** Inside a screen, when it turns: 2026 takes it, its part with Runes goes, and what that means; the 37 begin to hop; the price falls to 2025's, then to 2026's, and the sign comes. */
export const TURN = { busy: [1.75, 4, 6], still: [0.5], cheap: [3, 4.5, 6] };
export const END = NAMES.reduce((a, k) => a + LONG[k], 0);

const last = /** @type {number} */ (transactions.at(-1)), without = transactions.map((v, i) => v - runes[i]), plain = /** @type {number} */ (without.at(-1)), fewer = 2009 + without.slice(0, -1).findLastIndex((v) => v < plain), still = Math.round(unmovedFor["1y"]);
const [dear, middle, now] = fee.slice(-3), cents = (/** @type {number} */ v) => `${Math.round(v * 100)}`, M0 = (/** @type {number} */ v) => `${Math.round(v / 1e6)} MILLION`;
/** A small line under the big words. @param {C} c @param {string} text @param {number} y @param {string} color */
const note = (c, text, y, color, size = 62) => words(c, text, M, y, size, color, { face: "bold" });

/** The film, drawn on a canvas of its shape. @param {C} c */
export async function film(c) {
  // (A hundred bitcoin: those that move stand on the line, the others lie on the floor.)
  const r = IN / 30.56, EDGE = H * (1 - still / 100), lie = heap(still, 15, r, H - M), hop = heap(100 - still, 15, r, EDGE);
  /** Those that move, v seconds since the first one went: each column hops together, once a second, its upper ones higher, so that none covers another. @param {number} v */
  const hopping = (v) =>
    dots(c, hop.map(([x, , , col, row]) => {
      const s = Math.max(0, v - chance(col) * 0.5), p = Math.min(1, s * 4), deep = hop.reduce((top, h) => (h[3] === col ? h[4] : top), 0), lot = chance(col + 5);
      const high = Math.min(70 + 190 * lot, ((EDGE - 20 - (deep + 1) * r * 2.04) / (1 + 0.3 * deep)) * mix(0.55, 1, lot));
      return [x - p * (row % 2) * r * 1.02, EDGE - r - row * r * mix(1.77, 2.04, p) - 4 * (s % 1) * (1 - (s % 1)) * high * (1 + 0.3 * row)];
    }), r, ORANGE);
  /** Draws with everything y further down. @param {number} y @param {() => void} what */
  const lowered = (y, what) => { c.save(), c.translate(0, y), what(), c.restore(); };

  /** @type {Record<Screen, (u: number) => void>} */
  const draw = {
    // Under the words, every year a column as high as its transactions; the highest then takes the screen. Then the part of it with Runes goes, and the number with it.
    busy(u) {
      const [takes, goes, means] = TURN.busy, n = transactions.length, w = W / n, room = H / 2, grow = part(u, takes, takes + 0.25) ** 2, full = grow === 1;
      const high = (/** @type {number} */ i) => ((room * transactions[i]) / last) * spring(u + 0.25 - i * 0.04, 1.5, 7), h = room * Math.min(1, spring(u + 0.25 - n * 0.04, 1.2, 6) * 1.02), x = mix(W - w, 0, grow), y = mix(H - h, 0, grow);
      const say = (/** @type {string} */ color) => sign(c, [["2026 WAS", 0.55], ["BITCOIN’S", 0.8], ["BUSIEST YEAR", 1]], M, M, IN, 552, color, { t: u, from: 0, beat: 0.4 });
      if (!full) {
        rect(c, 0, 0, W, H, GREEN);
        for (let i = 0; i < n - 1; i++) { const tall = high(i); if (tall > 0) rect(c, i * w + 2, H - tall, w - 4, tall, LEAF); }
        if (!grow) words(c, "2009", M, H - FOOT, 62, WHITE);
        if (h > 0 && !grow) words(c, "2026", W - M, Math.min(y, H - Math.max(high(n - 3), high(n - 2))) - 22, 62, WHITE, { anchor: 1 });
        say(WHITE);
      }
      clipped(c, x, y, W - x, H - y, () => {
        rect(c, 0, 0, W, H, LIME);
        if (!grow) return;
        // (On every beat the white's edge jumps.)
        const v = u - goes, gone = spring(v, 1.3, 7), share = H * (1 - plain / last), edge = share * gone - (v > 0.5 ? 14 * Math.exp(-7 * (v % 0.5)) : 0), top = Math.max(668, edge + M), late = out(part(u, means, means + 0.5));
        if (v < 0.5) say(INK);
        if (!full) return;
        const rows = /** @type {import("./kit.js").Rows} */ ([[M0(mix(last, plain, Math.min(1, gone))), 1.3], ["TRANSACTIONS", mix(1, 0.75, late)], .../** @type {import("./kit.js").Rows} */ (late ? [["THE FEWEST", 0.85 * late], [`SINCE ${fewer}`, 0.85 * late]] : [])]);
        sign(c, rows, M, top, IN, H - FOOT - top, INK, { t: u, from: takes + 0.2, beat: 0.6 });
        if (v > 0) rect(c, 0, 0, W, edge, WHITE), lowered(edge - share, () => { sign(c, [["BUT WITHOUT", 0.75], ["RUNES", 1.25]], M, M, IN, share - M - 138, INK, { t: v, from: 0, beat: 0.6, lift: 0.3 }), note(c, "Tokens people make on Bitcoin", share - 48, INK); });
      });
    },
    // One part lies dead still; the other can't.
    still(u) {
      rect(c, 0, 0, W, EDGE + 1, SKY), hopping(u - TURN.still[0]), rect(c, 0, EDGE, W, H - EDGE, DARK), dots(c, lie, r, ORANGE);
      sign(c, [[`${still} OF EVERY`, 0.9], ["100 BITCOIN", 0.9], ["DIDN’T EVEN", 1], ["MOVE ALL YEAR", 0.9]], M, EDGE + M, IN, 470, ORANGE, { t: u, from: 0, lift: 0.4 });
    },
    // The red is as high as the price: 2024's fills the screen, and each year after it is what's left of that, the price in it. Last, the words make room for the sign.
    cheap(u) {
      const [one, two, signs] = TURN.cheap, year = u < one ? 0 : u < two ? 1 : 2, a = spring(u - one, 1.3, 7), b = spring(u - two, 1.3, 7), second = (H * middle) / dear, third = (H * now) / dear;
      const comes = out(part(u, signs, signs + 0.4)), low = H - mix(FOOT + 24, BAND + M, comes), beat = part(u, END - 1 - AT.cheap, END - 0.7 - AT.cheap);
      /** What it is in each of the three years, and on its way between them. @param {number} x @param {number} y @param {number} z */
      const at = (x, y, z) => mix(mix(x, y, a), z, b), line = at(H, second, third), from = at(450, second + M, third + M);
      const say = (/** @type {string} */ color) => {
        fill(c, year ? `${cents(year === 1 ? middle : now)} CENTS` : `ABOUT $${Math.round(dear)}`, M, M, IN, Math.min(340, line - 2 * M), color);
        sign(c, [["TO SEND", 0.8], ["BITCOIN", 1], [`IN ${2024 + year}`, 1]], M, from, IN, low - 94 - from, color, { t: u, from: 0.5, beat: 0.5, lift: 0.3 }), note(c, "The usual fee, without Runes", low, color);
      };
      rect(c, 0, 0, W, H, LILAC), say(INK), clipped(c, 0, 0, W, line, () => { rect(c, 0, 0, W, H, RED), say(WHITE); });
      // (The sign hops once, on the last chord.)
      if (comes) lowered(H - BAND * comes, () => { const size = 112, track = -4, half = (wide("Bitview", size, track) + 116) / 2; rect(c, 0, 0, W, BAND, WHITE), words(c, "Bitview", W / 2 + half, BAND / 2 + 38, size, INK, { anchor: 1, track }), mark(c, W / 2 + 47 - half, BAND / 2 - 88 * beat * (1 - beat), 104, INK); });
    },
  };
  return {
    seconds: END,
    draw(/** @type {number} */ t) {
      const i = Math.max(0, NAMES.findLastIndex((k) => AT[k] - 0.12 <= t)), k = NAMES[i], u = t - AT[k], s = c.canvas.width / W;
      // (Each screen comes up from below over the one before; the last few pixels of its way aren't worth a seam.)
      const low = i ? H * (1 - out(part(u, -0.12, 0.28))) : 0;
      c.setTransform(s, 0, 0, s, 0, 0);
      if (low <= 5) return draw[k](u);
      draw[NAMES[i - 1]](LONG[NAMES[i - 1]] + u), lowered(low, () => draw[k](Math.max(0, u)));
    },
    sound: async (/** @type {number} */ rate) => (await import("./sound.js")).sound(rate),
  };
}
