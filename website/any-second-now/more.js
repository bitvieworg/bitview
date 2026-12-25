// @ts-check
// More of what the waits tell: the longest of each year, six blocks in a row, how luck evens out up to block 1,000,000, and why it stays ten minutes.
import * as waits from "./waits.js";
import { pay } from "./pay.js";
import { $, colour, drawings, figures, keep, light, lost, sheet, whole } from "./draw.js";
import { dated, monthDay } from "/modules/bitview-charts/dates.js";

const AGAIN = 15_000; // how long after a failure it asks anew, ms
/** The answers' data, asked for until they come. @param {string[]} paths @param {HTMLElement} canvas the picture that waits for them @returns {Promise<number[][]>} */
async function sure(paths, canvas) {
  for (;;) try { const answers = await Promise.all(paths.map(waits.ask)); lost(canvas, false); return answers.map(({ data }) => data); } catch (error) { console.warn(error); lost(canvas, true); await new Promise((done) => setTimeout(done, AGAIN)); }
}

const orange = () => colour("--next"), ink = () => colour("--ink"), soft = () => colour("--soft");

/** Each year's longest wait, and how far this one has come. */
function ever() {
  const canvas = $("#ages"), all = waits.longest().map(({ year, minutes }) => ({ year, m: Math.round(minutes) })), LEFT = 50, HEAD = 26, NUMBER = 40, top = Math.round(waits.record()); // (the record's bar ends where its number still fits; the first two years run over the edge)
  const now = () => Math.floor((waits.now() - waits.last()) / 60_000); let shown = -1;
  figures("#was-it-ever-stuck p", top);
  keep(canvas, () => {
    const [c, w, h] = sheet(canvas), row = (h - HEAD) / all.length, thick = Math.min(14, row * 0.56), x = (/** @type {number} */ m) => LEFT + (m / top) * (w - LEFT - NUMBER);
    c.textBaseline = "middle"; shown = now();
    all.forEach(({ year, m }, i) => {
      const y = HEAD + row * (i + 0.5), over = m > top, loud = over || m === top, text = over ? `${Math.round(m / 30) / 2} hours` : String(m); // (those the words speak of)
      c.fillStyle = loud ? light(60) : soft(); c.globalAlpha = loud ? 1 : 0.38; c.beginPath(); c.roundRect(LEFT, y - thick / 2, (over ? w + 20 : x(m)) - LEFT, thick, thick / 2); c.fill(); c.globalAlpha = 1;
      c.font = `${loud ? 600 : 500} 15px Jost`; c.fillStyle = loud ? ink() : soft(); c.textAlign = "left"; c.fillText(String(year), 0, y); if (!over) return c.fillText(text, x(m) + 8, y);
      c.textAlign = "right"; const wide = c.measureText(text).width; c.fillStyle = colour("--ground"); c.beginPath(); c.roundRect(w - wide - 42, y - 10, wide + 14, 20, 10); c.fill(); c.fillStyle = loud ? ink() : soft(); c.fillText(text, w - 35, y);
    });
    const at = Math.min(w - 1.5, x(shown)), text = shown < 1 ? "now" : `now, ${shown} min`; c.font = "600 15px Jost"; const wide = c.measureText(text).width;
    c.fillStyle = orange(); c.fillRect(at - 1.5, HEAD - 6, 3, h - HEAD + 6); c.fillStyle = ink(); c.textAlign = "left"; c.fillText(text, Math.min(w - wide, Math.max(0, at - wide / 2)), 9);
  });
  return () => { if (now() !== shown) drawings.get(canvas)?.(); };
}

/** Six blocks in a row, from moments picked by chance. */
function six() {
  const canvas = $("#tracks"), stamps = waits.blocks(), LAST = stamps.length - 7, COUNT = 12;
  /** The first block after a moment. */ const after = (/** @type {number} */ s) => waits.first(stamps, (at) => at > s);
  const span = stamps[LAST] - stamps[0], took = Float64Array.from({ length: 20_000 }, (_, i) => { const s = stamps[0] + ((i + 0.5) / 20_000) * span; return (stamps[after(s) + 5] - s) / 60; }).sort(), part = (/** @type {number} */ p) => Math.round(took[Math.floor(took.length * p)]);
  figures("#span", part(0.1), part(0.9));
  /** @type {number[][]} */ let tracks = [];
  const choose = () => { tracks = Array.from({ length: COUNT }, () => { const s = stamps[0] + Math.random() * span, k = after(s); return stamps.slice(k, k + 6).map((at) => (at - s) / 60); }); };
  const draw = () => {
    const [c, w, h] = sheet(canvas), FOOT = 30, END = Math.max(130, ...tracks.map((t) => t[5] + 4)), row = (h - FOOT) / COUNT, thick = row * 0.6, x = (/** @type {number} */ m) => (m / END) * w;
    tracks.forEach((track, i) => track.forEach((at, k) => {
      const from = k ? track[k - 1] : 0, wide = Math.max(1.5, x(at) - x(from) - 2); c.fillStyle = light(at - from); c.beginPath(); c.roundRect(x(from), row * (i + 0.5) - thick / 2, wide, thick, Math.min(4, wide / 2)); c.fill();
    }));
    c.fillStyle = soft(); c.fillRect(0, h - FOOT, w, 1.5); c.font = "600 15px Jost"; c.fillStyle = ink(); c.fillRect(x(60) - 1, 0, 2, h - FOOT);
    for (let m = 0; m < END - 12; m += 30) { c.textAlign = m ? "center" : "left"; c.fillText(m === 60 ? "an hour" : m ? String(m) : "0 min", x(m), h - 9); }
  };
  $("#others").addEventListener("click", () => { choose(); draw(); });
  choose(); keep(canvas, draw);
}

/** How long so many blocks take, from every such stretch of the past: the more of them, the closer to the usual. All on one scale, in times of the usual. */
async function million(/** @type {Promise<number[][]>} */ reading) {
  const GOAL = 1_000_000, DAY = 86_400, left = GOAL - waits.tip(); if (($("#the-millionth-block").hidden = left <= 144)) return; // (by then it is no easier to tell than a day's blocks)
  const [data] = await reading, stamps = waits.blocks(), canvas = $("#gather");
  const stretch = (/** @type {number} */ n) => Float64Array.from(stamps.slice(n), (at, i) => at - stamps[i]);
  /** The stretch to block 1,000,000 is months long: the past year holds too few of them, four years by the day do. */
  const long = () => Float64Array.from(data.flatMap((from, i) => { const k = waits.first(data, (height) => height >= from + left); return k < data.length ? [(k - (data[k] - from - left) / (data[k] - data[k - 1]) - i) * DAY] : []; }));
  const time = (/** @type {number} */ s) => (s < 60 ? `${Math.round(s)} s` : s < 5400 ? `${Math.round(s / 60)} min` : `${Math.floor(s / 3600)} h ${Math.round((s % 3600) / 60)}`), day = (/** @type {number} */ s) => monthDay(waits.now() + s * 1000, true);
  /** @type {[string, Float64Array, (from: number, to: number) => string][]} */ const kinds = [
    ["The next block", stretch(1), (a, z) => `${time(a)} to ${time(z)}`],
    ["The 6th", stretch(6), (a, z) => `${time(a)} to ${time(z)}`],
    ["The 144th", stretch(144), (a, z) => `${Math.round(a / 3600)} to ${Math.round(z / 3600)} hours`],
    ["The 2,016th", stretch(2016), (a, z) => `${Math.round(a / DAY)} to ${Math.round(z / DAY)} days`],
    ["Block 1,000,000", long(), (a, z) => `${day(a)} to ${day(z)}`],
  ];
  const LINES = 160, rows = kinds.map(([name, took, said]) => {
    took.sort(); const usual = took.reduce((a, b) => a + b, 0) / took.length, part = (/** @type {number} */ p) => took[Math.floor(took.length * p)];
    return { name, from: part(0.05), to: part(0.95), said: said(part(0.05), part(0.95)), lines: Array.from({ length: LINES }, (_, i) => part((i + 0.5) / LINES) / usual) };
  }), last = rows[rows.length - 1];
  figures("#should", whole(Math.round(left / 100) * 100), day(last.from), dated(waits.now() + last.to * 1000, true));
  keep(canvas, () => {
    const [c, w, h] = sheet(canvas), END = 3, FOOT = 30, row = (h - FOOT) / rows.length, x = (/** @type {number} */ times) => 1 + (times / END) * (w - 2);
    rows.forEach(({ name, said, lines }, i) => {
      const top = i * row + 26, deep = row - 36;
      c.fillStyle = soft(); c.globalAlpha = 0.14; c.fillRect(0, top, w, deep);
      for (const at of lines) if (at < END) for (const [wide, strong] of [[4, 0.12], [1.4, 0.75]]) { c.globalAlpha = strong; c.fillStyle = light(at * 13); c.fillRect(x(at) - wide / 2, top, wide, deep); }
      c.globalAlpha = 1; c.font = "600 16px Jost"; c.fillStyle = ink(); c.textAlign = "left"; c.fillText(name, 0, top - 7); c.font = "500 16px Jost"; c.fillStyle = soft(); c.textAlign = "right"; c.fillText(said, w, top - 7);
    });
    c.fillStyle = ink(); c.globalAlpha = 0.35; for (let i = 1; i <= rows.length; i++) c.fillRect(x(1) - 0.5, i * row - 10, 1, i < rows.length ? 14 : 8); c.globalAlpha = 1; // (the usual time, from row to row)
    c.font = "600 15px Jost"; for (const [at, text] of /** @type {[number, string][]} */ ([[0, "now"], [1, "usual time"], [2, "twice"], [3, "3 times"]])) { c.textAlign = at === 0 ? "left" : at === END ? "right" : "center"; c.fillText(text, at === 0 ? 0 : at === END ? w : x(at), h - 6); }
  });
}

/** Ever more guesses, ever the same wait. */
async function ten() {
  const canvas = $("#hill"), [guesses, seconds] = await sure(["hashrate_sma_1y", "block_interval_avg_1y"].map((name) => `series/${name}/year?start=1`), canvas), grown = guesses[guesses.length - 1] / guesses[0];
  const [size, name] = grown >= 1e12 ? [1e12, "trillion"] : [1e9, "billion"];
  figures("#harder", `${Math.round(grown / size)} ${name}`);
  keep(canvas, () => {
    const [c, w, h] = sheet(canvas), n = guesses.length, wide = w / n, ground = h * 0.56, top = Math.max(...guesses), deep = 62, foot = h - 28, x = (/** @type {number} */ i) => (i + 0.5) * wide;
    c.font = "600 16px Jost"; c.fillStyle = ink(); c.textAlign = "left"; c.fillText("guesses a second", 0, 14); c.fillText("minutes for a block", 0, foot - deep - 12);
    const f = c.createLinearGradient(0, 0, 0, ground); f.addColorStop(0, light(0)); f.addColorStop(1, light(16)); c.fillStyle = f; c.beginPath(); c.moveTo(0, ground);
    guesses.forEach((g, i) => c.lineTo(x(i), ground - (g / top) * (ground - 4))); c.lineTo(w, ground - (guesses[n - 1] / top) * (ground - 4)); c.lineTo(w, ground); c.fill();
    seconds.forEach((s, i) => { const tall = (s / 600) * deep; c.fillStyle = light(10); c.beginPath(); c.roundRect(i * wide + 1.5, foot - tall, wide - 3, tall, 3); c.fill(); });
    c.font = "600 13px Jost"; c.textAlign = "center"; c.fillStyle = "#17181d"; seconds.forEach((s, i) => { if (wide > 19) c.fillText(String(Math.round(s / 60)), x(i), foot - 9); });
    c.font = "500 15px Jost"; c.fillStyle = soft(); for (let i = 0; i < n; i += w < 500 ? 4 : 2) { c.textAlign = i === n - 1 ? "right" : i ? "center" : "left"; c.fillText(String(2010 + i), i === n - 1 ? w - 1 : i ? x(i) : 0, h - 6); }
  });
}

/** Asks for all of it at once. @returns what to call once the waits are read; that returns what to call after each reading */
export function more(/** @type {import("./pay.js").Bell} */ bell) {
  pay(bell); ten(); const days = sure([`series/first_height/day1?start=-${4 * 365 + 1}`], $("#gather"));
  return () => { const again = ever(); six(); million(days); return again; };
}
