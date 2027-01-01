// @ts-check
// The film's sound, worked out from its own times and numbers. Two beats a second, and what is heard is what is seen: a note a
// year, silence for what lies still, a bounce for what moves, a fall for what gets less.
import { TAU } from "./kit.js";
import { AT, END, TURN } from "./film.js";
import { transactions } from "./numbers.js";

/** @param {number} rate @returns {Float32Array<ArrayBuffer>[]} left and right */
export function sound(rate) {
  const left = new Float32Array(Math.round(END * rate)), right = new Float32Array(left.length);
  /** A note's pitch in Hz, 69 the A over middle C. */
  const hz = (/** @type {number} */ n) => 440 * 2 ** ((n - 69) / 12);
  /** Adds wave(seconds since) from `at` on for `long` seconds; pan −1 left, 1 right. @param {number} at @param {number} long @param {number} gain @param {number} pan @param {(t: number) => number} wave */
  const add = (at, long, gain, pan, wave) => {
    const from = Math.round(at * rate), n = Math.min(Math.round(long * rate), left.length - from), l = gain * Math.cos(((pan + 1) * Math.PI) / 4), r = gain * Math.sin(((pan + 1) * Math.PI) / 4);
    for (let i = Math.max(0, -from); i < n; i++) { const v = wave(i / rate); (left[from + i] += v * l), (right[from + i] += v * r); }
  };
  const kick = (/** @type {number} */ at, g = 0.8) => add(at, 0.32, g, 0, (t) => Math.sin(TAU * (48 * t + (9 * (1 - Math.exp(-t * 32))) / 1.6)) * Math.exp(-t * 11));
  const clap = (/** @type {number} */ at) => { let y = 0; add(at, 0.18, 0.22, 0.1, (t) => { const x = Math.random() * 2 - 1; y += 0.5 * (x - y); return (x - y) * Math.exp(-t * 26) * (t < 0.024 ? 0.5 + 0.5 * Math.sign(Math.sin(t * 800)) : 1); }); };
  const hat = (/** @type {number} */ at, /** @type {number} */ g) => { let y = 0; add(at, 0.05, g, -0.2, (t) => { const x = Math.random() * 2 - 1, d = x - y; y = x; return d * Math.exp(-t * 90); }); };
  const pluck = (/** @type {number} */ at, /** @type {number} */ n, g = 0.2, pan = 0, z = 7) => add(at, 1, g, pan, (t) => { const f = hz(n) * TAU * t; return (Math.sin(f) + 0.5 * Math.sin(2 * f) * Math.exp(-t * 9) + 0.25 * Math.sin(3.99 * f) * Math.exp(-t * 20)) * Math.exp(-t * z) * Math.min(1, t * 500); });
  const bass = (/** @type {number} */ at, /** @type {number} */ n, long = 0.22) => add(at, long, 0.34, 0, (t) => Math.tanh(2.2 * Math.sin(TAU * hz(n) * t) + 0.6 * Math.sin(TAU * 2 * hz(n) * t)) * Math.min(1, t * 300, (long - t) * 60));
  const chord = (/** @type {number} */ at, /** @type {number[]} */ notes, /** @type {number} */ long, /** @type {number} */ g) => notes.forEach((n, i) => add(at, long, g, (i - 1) * 0.5, (t) => { let v = 0; for (let k = 1; k < 7; k++) v += Math.sin(TAU * hz(n) * k * t) / k ** 1.4; return v * Math.exp(-t * 2.2) * Math.min(1, t * 200, (long - t) * 40); }));
  /** The beat from a to b, its bass walking the roots, one a second and a half; `full` adds the clap and the off-beats. @param {number} a @param {number} b @param {number[]} roots */
  const groove = (a, b, roots, full = true) => {
    for (let t = a, i = 0; t < b - 0.1; t += 0.5, i++) {
      const n = roots[Math.floor(i / 3) % roots.length];
      kick(t, full ? 0.8 : 0.55), bass(t, n), hat(t + 0.25, full ? 0.08 : 0.05);
      if (full) bass(t + 0.25, n + 12, 0.12), i % 2 && clap(t);
    }
  };
  const hit = (/** @type {number} */ at, /** @type {number[]} */ notes) => { kick(at, 1), chord(at, notes, 1.6, 0.1); };
  const Am = [57, 64, 69, 72], C = [60, 64, 67, 72], F = [53, 60, 65, 69], G = [55, 62, 67, 71], HOPS = [69, 76, 72, 81, 79, 76, 84, 72];

  /** Something gets less. */
  const falls = (/** @type {number} */ at, from = 700) => add(at, 0.35, 0.25, 0, (t) => Math.sin(TAU * (from * t - from * 1.14 * t * t)) * Math.exp(-t * 4));
  const [takes, goes, means] = TURN.busy.map((t) => AT.busy + t), moves = AT.still + TURN.still[0], [once, again, signs] = TURN.cheap.map((t) => AT.cheap + t);

  // (A note a year, as high as its transactions; then the part with Runes goes, and the notes go down with the number.)
  transactions.forEach((v, i) => pluck(AT.busy + Math.max(0, i * 0.04 - 0.15), 57 + [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24][Math.round((10 * v) / Math.max(...transactions))], 0.2, i / 9 - 1, 8));
  hit(AT.busy, C), hit(takes + 0.25, G), groove(AT.busy + 0.5, goes - 0.4, [36, 31]);
  falls(goes), hit(goes + 0.03, Am), groove(goes + 0.5, AT.still - 0.4, [33, 29], false), [76, 72, 69, 64].forEach((n, i) => pluck(goes + 0.25 + i * 0.125, n, 0.16, 0.4 - i * 0.25, 6)), [57, 64].forEach((n, i) => pluck(means + i * 0.25, n, 0.26, 0, 4));
  // (What lies still: one low note. What moves: a bounce for each of the first ones, then all of it.)
  kick(AT.still + 0.03, 1), add(AT.still + 0.1, 0.8, 0.3, 0, (t) => Math.sin(TAU * hz(33) * t) * Math.exp(-t * 2.2)), groove(moves + 1, AT.cheap - 0.4, [33, 36]);
  for (let i = 0, at; (at = moves + 0.05 + i * 0.125) < AT.cheap - 0.2; i++) pluck(at, HOPS[i % 8], 0.09 + Math.min(i, 8) * 0.005, (i % 5) / 2.5 - 0.8, 11);
  // (Dear is heavy. Two falls, the second one lower, and a small coin for what's left, the last one the lightest.)
  hit(AT.cheap, F), groove(AT.cheap + 0.5, once - 0.1, [29], false);
  falls(once), [84, 88].forEach((n, i) => pluck(once + 0.35 + i * 0.1, n, 0.24, 0.2, 5)), groove(once + 0.5, again - 0.1, [31], false);
  falls(again, 560), [88, 93].forEach((n, i) => pluck(again + 0.35 + i * 0.1, n, 0.3, 0.2, 4)), groove(again + 0.5, signs - 0.1, [36, 31]);
  // (The sign, and the last chord, which ends with the picture.)
  hit(signs, [48, 60, 67, 76]), chord(signs, [72, 79, 84], 1.5, 0.05), hit(END - 1, C);

  let top = 0;
  for (const side of [left, right]) for (let i = 0; i < side.length; i++) (side[i] = Math.tanh(1.9 * side[i])), (top = Math.max(top, Math.abs(side[i])));
  for (const side of [left, right]) for (let i = 0; i < side.length; i++) side[i] *= (Math.min(1, i / (0.01 * rate), (side.length - i) / (0.05 * rate)) * 0.52) / top;
  return [left, right];
}
