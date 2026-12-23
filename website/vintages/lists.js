// @ts-check
// Under the story: how the years compare at the same age, the price then and now, and a last poster: what hasn't moved since the picked year. A tap on a row picks its year.

import { FACE, clean, part, put as box, write } from "./canvas.js";
import { at } from "./data.js";
import { finger } from "./finger.js";
/** @typedef {import("./data.js").Vintage} Vintage @typedef {import("./poster.js").Box} Box */

const GAP = 3, FOOT = 40; // between two years’ lines, and the scale under them all
/** A row's height in a list as wide as W, its gap included: letters three quarters as high as they're wide, as on a phone held upright, on every screen. A list may be longer than the screen; it's never squashed to fit. @param {number} w */
const row = (w) => Math.max(30, Math.round(w * 0.066 + Math.max(6, w * 0.01)));
const PLAIN = `600 13px ${FACE}`;
const EARLY = 2011; // until a year is picked, the last poster tells of the first three

/** @param {{ years: Vintage[], ended: Vintage[], now: number, tint: (i: number, light: number) => string, inks: string[], percent: (part: number) => number, amount: (v: number) => string, picked: () => Vintage | undefined, dollars: (v: number) => string, unpriced: (y: Vintage) => number, ask: () => void, pick: (y: Vintage | undefined) => void }} page */
export function lists({ years, ended, now, tint: shade, inks, percent, amount, picked, dollars, unpriced, ask, pick }) {
  const compare = part(".compare"), prices = part(".prices"), since = part(".since"), send = /** @type {HTMLButtonElement} */ (since.el.querySelector("button"));
  const MOST = Math.min(10, Math.floor((now - ended[0].ends) / 12)); // the oldest age on the scale, in years
  let age = Math.min(24, MOST * 12); // months since a year ended
  /** @type {import("./canvas.js").Room} */ let room, /** @type {number[]} */ light;

  const mixed = (/** @type {string} */ ink, /** @type {number} */ share) => `color-mix(in srgb, ${ink} ${share}%, ${room.ground})`;
  const tint = (/** @type {number} */ i) => shade(i, light[i]);
  /** @param {CanvasRenderingContext2D} c @param {string} text @param {Box} at @param {string} ink @param {string} [cut] */
  const put = (c, text, at, ink, cut = room.ground) => box(c, text, at, ink, cut);
  const count = (/** @type {number} */ n, /** @type {string} */ word) => `${n} ${word}${n === 1 ? "" : "s"}`;
  const aged = (/** @type {number} */ months) => [Math.floor(months / 12) && count(Math.floor(months / 12), "year"), months % 12 && count(months % 12, "month")].filter(Boolean).join(", ") || "The day it ended";

  /** What was still there of each ended year at one age; undefined for one that isn't that old yet. */
  const shares = (/** @type {number} */ months) => ended.map((y) => (y.ends + months <= now ? at(y.supply, y.ends + months, now) / y.was : undefined));

  /** The age under the comparison, where the finger goes. @param {CanvasRenderingContext2D} c @param {number} w @param {number} y */
  function scale(c, w, y) {
    const x = (/** @type {number} */ months) => (months / (MOST * 12)) * w, text = aged(age);
    c.font = PLAIN; c.textAlign = "center"; c.textBaseline = "middle"; c.fillStyle = room.ink;
    const { mid, long } = pill(c, text, x(age), y, w);
    for (let k = 0; k <= MOST; k++) { const px = Math.max(0.5, Math.min(w - 0.5, x(k * 12))); c.globalAlpha = 0.45; c.fillRect(px - 0.5, y, 1, 5); c.globalAlpha = 0.7; const at = Math.max(5, Math.min(w - 8, px)); if (k && Math.abs(at - mid) > long / 2 + 12) c.fillText(String(k), at, y + 15); }
    c.globalAlpha = 1;
  }
  /** Where something stands on a scale, as the poster's date. @param {CanvasRenderingContext2D} c @param {string} text @param {number} x @param {number} y @param {number} w */
  function pill(c, text, x, y, w) {
    c.font = PLAIN; c.textAlign = "center"; c.textBaseline = "middle";
    const long = c.measureText(text).width + 20, mid = Math.max(long / 2, Math.min(w - long / 2, x));
    c.fillStyle = room.ink; c.beginPath(); c.roundRect(mid - long / 2, y + 2, long, 24, 12); c.fill(); c.fillStyle = room.ground; c.fillText(text, mid, y + 14.5); c.fillStyle = room.ink;
    return { mid, long };
  }

  /** At the same age, a year's name is as long as what was still there of it. */
  function ages() {
    line = row(compare.canvas.clientWidth);
    const { c, w } = clean(compare.canvas, ended.length * line + FOOT), ROW = line - GAP, low = ROW - 10; // low: the smaller letters in a row
    shares(age).forEach((share, i) => {
      const y = i * line, ink = tint(i), name = String(ended[i].year);
      if (share === undefined) { put(c, name, { x: 0, y, w: ROW * 2.2, h: ROW }, mixed(room.ink, 22)); c.font = PLAIN; c.textAlign = "left"; c.textBaseline = "middle"; c.fillStyle = room.ink; c.globalAlpha = 0.7; const past = Math.floor(now - ended[i].ends); c.fillText(past ? `ended ${aged(past)} ago` : "ended this month", ROW * 2.2 + 10, y + ROW / 2); c.globalAlpha = 1; return; }
      const long = Math.max(2, share * w), track = mixed(ink, 20);
      c.fillStyle = track; c.fillRect(0, y, w, ROW);
      if (long >= ROW * 1.5) put(c, name, { x: 0, y, w: long, h: ROW }, ink, track); else { c.fillStyle = ink; c.fillRect(0, y, long, ROW); put(c, name, { x: long + 5, y: y + 5, w: low * 2.5, h: low }, ink, track); }
      const said = `${percent(share)}%`, wide = said.length * low * 0.94; put(c, said, { x: w - wide - 6, y: y + 5, w: wide, h: low }, long > w - wide - 10 ? room.ground : mixed(room.ink, 50 + 50 * light[i]), long > w - wide - 10 ? ink : track);
    });
    scale(c, w, ended.length * line + 6);
    const all = shares(age), known = ended.map((y, i) => ({ year: y.year, share: all[i] ?? -1 })).filter((v) => v.share >= 0).sort((a, b) => b.share - a.share), [first, last] = [known[0], known[known.length - 1]];
    const mine = picked(), own = known.find((v) => v.year === mine?.year), others = known.length - 1, lower = known.filter((v) => own && v.share < own.share).length;
    write(compare.strong, own && age && others ? `${aged(age)} after it ended, ${own.year} still had ${percent(own.share)}% of its bitcoin, ${lower ? `more than ${lower === others ? "any" : `${lower} of the ${others}`} other year${lower === others ? "" : "s"}` : "less than any other year"}.` : mine && ended.includes(mine) && !own ? `${mine.year} ended ${aged(Math.floor(now - mine.ends)).replace("The day it ended", "less than a month")} ago, so it can’t be compared at that age yet.` : !age ? "Every year begins whole. Slide to see it empty." : known.length < 2 ? "" : `${aged(age)} after each year ended, ${first.year} still had ${percent(first.share)}% of its bitcoin and ${last.year} had ${percent(last.share)}%.`);
  }

  const known = years.filter((y) => y.left && y.cost && y.change !== null && !unpriced(y)), today = known.length ? Number(known[0].cost) * (1 + Number(known[0].change)) : 0;
  const plain = (/** @type {number} */ v) => dollars(v).replace(/\.\d+$/, "");
  let line = 30; // a row of either list, both as wide
  const none = years.filter(unpriced).map((y) => (unpriced(y) === 1 ? String(y.year) : `${unpriced(y) > 0.5 ? "most" : "part"} of ${y.year}`));
  const absent = years.filter((y) => y.left && y.cost == null).map((y) => y.year);
  /** The prices themselves, highest first, today's among them. Never as lengths: 2011 is a few dollars and 2025 a hundred thousand. @type {{ year: Vintage | undefined, price: number }[]} */
  const ladder = [...known.map((year) => ({ year, price: Number(year.cost) })), { year: undefined, price: today }].sort((a, b) => b.price - a.price);
  /** The bitcoin prices of the years and of today, as a list one reads down. */
  function then() {
    const own = known.find((y) => y === picked()), higher = known.filter((y) => Number(y.change) < 0).length;
    if (!known.length) { clean(prices.canvas, 1); write(prices.strong, "We can’t read today’s price right now, so there is nothing to compare."); write(prices.more, ""); return; }
    line = row(prices.canvas.clientWidth); const gap = Math.max(6, Math.round(prices.canvas.clientWidth * 0.01)), tall = line - gap, { c, w } = clean(prices.canvas, ladder.length * line), letter = w / (4.4 + Math.max(...ladder.map(({ price }) => plain(price).length))); // one width for every letter, so that the longest price fills the line and a small one is short
    ladder.forEach(({ year, price }, i) => {
      const y = i * line + gap / 2, said = plain(price), wide = said.length * letter;
      if (!year) { c.fillStyle = room.ink; c.fillRect(0, y - gap / 2, w, line - 1); put(c, "TODAY", { x: 6, y: y + 2, w: 4 * letter - 6, h: tall - 4 }, room.ground, room.ink); put(c, said, { x: w - wide, y: y + 2, w: wide - 6, h: tall - 4 }, room.ground, room.ink); return; }
      const ink = tint(years.indexOf(year)); put(c, String(year.year), { x: 0, y, w: 4 * letter, h: tall }, ink); put(c, said, { x: w - wide, y, w: wide, h: tall }, ink);
    });
    write(prices.strong, own ? `The bitcoin of ${own.year} last moved at ${plain(Number(own.cost))}, on average.` : higher === known.length ? "In every one of these years, the price was higher than today." : higher ? `In the blue ${higher === 1 ? "year" : "years"}, the price was higher than today.` : "In every one of these years, the price was lower than today.");
    write(prices.more, `Average price when each year’s bitcoin last moved.${none.length ? ` ${none.join(" and ")} had no price.` : ""}${absent.length ? ` We can’t read that of ${absent.join(", ")} right now.` : ""}`);
  }

  /** What the last poster tells: all bitcoin that hasn't moved since a year ended. */
  function kept() {
    const mine = picked(), last = ended.find((y) => y === mine) ?? ended.find((y) => y.year === EARLY) ?? ended[0], old = years.filter((y) => y.year <= last.year);
    return { last, remain: old.reduce((s, y) => s + y.left, 0), before: old.reduce((s, y) => s + at(y.supply, last.ends, now), 0) };
  }
  /** Its letters, in the colour of the year it names. @param {CanvasRenderingContext2D} c @param {Box} box */
  function letters(c, { x, y, w, h }) {
    const { last, remain } = kept(), [number, million] = amount(remain).toUpperCase().split(" "), air = h * 0.02, ink = inks[years.indexOf(last)];
    /** @type {[string, number][]} */ const lines = [[number, 0.5], [million ? `${million} BITCOIN` : "BITCOIN", 0.17], ["HAVEN’T MOVED", 0.14], [`SINCE ${last.year} ENDED`, 0.12]];
    // Much wider than tall, the number stands left of its words
    if (w > h * 1.6) { const [[text]] = lines.splice(0, 1), side = w * 0.4; put(c, text, { x, y, w: side, h }, ink); x += side + air * 3; w -= side + air * 3; }
    const whole = lines.reduce((s, [, part]) => s + part, 0); let top = y;
    for (const [text, part] of lines) { const tall = (part / whole) * (h - air * (lines.length - 1)); put(c, text, { x, y: top, w, h: tall }, ink); top += tall + air; }
  }
  function lasting() {
    const { last, remain, before } = kept();
    since.el.toggleAttribute("hidden", !remain); if (!remain) return;
    write(since.strong, `That’s ${percent(remain / before)}% of all the bitcoin there was when ${last.year} ended.`);
    const under = document.documentElement.scrollHeight - since.canvas.getBoundingClientRect().bottom - scrollY; // its sentence and the page's end
    const { c, w, h } = clean(since.canvas, Math.min(since.canvas.clientWidth * 1.5, Math.max(180, innerHeight - under - 16)));
    letters(c, { x: 0, y: 2, w, h: h - 4 }); since.canvas.ariaLabel = `${amount(remain)} bitcoin haven’t moved since ${last.year} ended`;
  }

  /** The poster as a picture of its own. @returns {Promise<File>} */
  const file = () => new Promise((done) => {
    const canvas = document.createElement("canvas"), c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), W = 1080, H = 1350, M = 60; canvas.width = W; canvas.height = H;
    c.fillStyle = room.ground; c.fillRect(0, 0, W, H); letters(c, { x: M, y: M, w: W - 2 * M, h: H - 2 * M - 70 });
    c.fillStyle = room.ink; c.font = `600 36px ${FACE}`; c.fillText("Bitview", M, H - M + 6);
    canvas.toBlob((b) => done(new File([/** @type {Blob} */ (b)], "bitcoin-by-year.png", { type: "image/png" })));
  });
  send.hidden = !navigator.canShare?.({ files: [new File([], "a.png", { type: "image/png" })] });
  send.onclick = async () => { const files = [await file()]; navigator.share({ files, url: location.href }).catch((e) => { if (e.name !== "AbortError") throw e; }); };

  const older = (/** @type {number} */ x) => { age = Math.round(Math.max(0, Math.min(1, x / compare.canvas.clientWidth)) * MOST * 12); ask(); };
  finger(compare.canvas, { slide: older, tap: (x, y) => (y < ended.length * line ? pick(ended[Math.floor(y / line)]) : older(x)) });
  finger(prices.canvas, { slide: () => {}, tap: (_, y) => pick(ladder[Math.floor(y / line)]?.year) });
  let last = "";
  return {
    /** Draws only when something of it changed. @param {number[]} lit @param {import("./canvas.js").Room} on */
    draw(lit, on) {
      light = lit; room = on; const state = [age, picked()?.year, lit, on.ground, compare.canvas.clientWidth, since.canvas.clientWidth, innerHeight, devicePixelRatio].join(); if (state === last) return; last = state;
      ages(); then(); lasting();
    },
  };
}
