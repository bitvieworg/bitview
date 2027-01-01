// @ts-check
// The film's sound, worked out from its own times and numbers. Two beats a second, and what is heard is what is seen: a note a
// year, silence for what lies still, a bounce for what moves, December's requests one by one.
import { TAU, chance } from "./kit.js";
import { AT, END, FALL, RATE, TURN } from "./film.js";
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
  const beep = (/** @type {number} */ at, /** @type {number} */ n) => add(at, 0.11, 0.07, 0, (t) => Math.sign(Math.sin(TAU * hz(n) * t)) * Math.min(1, t * 400, (0.11 - t) * 200));
  const Am = [57, 64, 69, 72], C = [60, 64, 67, 72], F = [53, 60, 65, 69], G = [55, 62, 67, 71], HOPS = [69, 76, 72, 81, 79, 76, 84, 72];

  // (A note a year, as high as its transactions.)
  transactions.forEach((v, i) => pluck(AT.busy + Math.max(0, i * 0.04 - 0.15), 57 + [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24][Math.round((10 * v) / Math.max(...transactions))], 0.2, i / 9 - 1, 8));
  hit(AT.busy, C), hit(AT.busy + TURN.busy + 0.25, G), groove(AT.busy + 0.5, AT.still - 0.4, [36, 31]);
  // (What lies still: one low note, then nothing. What moves: a bounce for each of the first ones, then all of it.)
  kick(AT.still + 0.03, 1), add(AT.still + 0.1, 1.8, 0.3, 0, (t) => Math.sin(TAU * hz(33) * t) * Math.exp(-t * 2.2));
  for (let i = 0; i < 16; i++) pluck(AT.still + TURN.still + 0.05 + i * 0.125, HOPS[i % 8], 0.08 + i * 0.004, (i % 5) / 2.5 - 0.8, 11);
  hit(AT.rest, Am), groove(AT.rest + 0.5, AT.cheap, [33, 36, 29]);
  for (let i = 0; i < (AT.cheap - AT.rest - 0.75) * 8; i++) pluck(AT.rest + i * 0.125, HOPS[i % 8], 0.11, (i % 5) / 2.5 - 0.8, 11);
  // (Dear is heavy; cheap is the fall, and one small coin.)
  const fall = AT.cheap + TURN.cheap;
  hit(AT.cheap, F), groove(AT.cheap + 0.5, fall - 0.1, [29], false);
  add(fall, 0.35, 0.25, 0, (t) => Math.sin(TAU * (700 * t - 800 * t * t)) * Math.exp(-t * 4)), pluck(fall + 0.4, 88, 0.3, 0.2, 6), pluck(fall + 0.5, 93, 0.3, 0.2, 4), groove(fall + 0.5, AT.asked - 0.4, [36, 31]);
  // (January: its requests one by one, as each lands and bounces, and nothing else.)
  kick(AT.asked, 0.6);
  for (let i = 0; i < 3; i++) for (const [down, g] of [[0.87, 0.3], [1.66, 0.13], [2.05, 0.05]]) { const at = 0.1 + i / RATE.january + down; if (at < AT.rain - AT.asked - 0.1) pluck(AT.asked + at, 76 + [0, 3, 7][i], g, [-0.1, 0.5, -0.5][i], 5); }
  // (The year, louder month by month; then December's requests, as many as there are.)
  for (let m = 0; m < 11; m++) pluck(AT.rain + 1.05 * (m / 11) ** 0.8, [57, 60, 62, 64, 67, 69, 72, 74, 76, 79, 81][m], 0.05 + m * 0.025, m / 6 - 0.9, 9);
  hit(AT.rain + 1.1, Am), kick(AT.rain + 1.1, 0.6), groove(AT.rain + 1.5, AT.robots, [33, 29]);
  for (let k = 0, at; (at = AT.rain + TURN.rain + k / RATE.december + FALL.december) <= AT.robots - 0.1; k++) { const n = [69, 72, 74, 76, 79, 81, 84, 88][Math.floor(chance(k) * 8)]; add(at, 0.05, 0.075, chance(k + 5) * 1.6 - 0.8, (t) => Math.sin(TAU * hz(n + 12) * t) * Math.exp(-t * 90)); }
  // (Robots say hello.)
  kick(AT.robots, 1), [57, 57, 64, 57].forEach((n, i) => beep(AT.robots + 0.5 + i * 0.25, n)), groove(AT.robots + 0.5, AT.card, [33, 33, 36], false);
  [76, 72, 79, 84, 79].forEach((n, i) => beep(AT.robots + 2 + i * 0.125, n)), [84, 88].forEach((n, i) => beep(AT.robots + 3 + i * 0.125, n));
  // (The card: a note a field, and the last chord.)
  kick(AT.card - 0.06, 1), [60, 64, 67, 72, 76].forEach((n, i) => { pluck(AT.card + 0.5 + i * 0.25, n + 12, 0.26, i / 2.5 - 0.8, 4), kick(AT.card + 0.5 + i * 0.25, 0.35); });
  hit(AT.card + 2, [48, 60, 67, 76]), chord(AT.card + 2, [72, 79, 84], 3, 0.05), groove(AT.card + 2.5, END - 1, [36, 31], false), hit(END - 1, C);

  let top = 0;
  for (const side of [left, right]) for (let i = 0; i < side.length; i++) (side[i] = Math.tanh(1.9 * side[i])), (top = Math.max(top, Math.abs(side[i])));
  for (const side of [left, right]) for (let i = 0; i < side.length; i++) side[i] *= (Math.min(1, i / (0.01 * rate), (side.length - i) / (0.05 * rate)) * 0.52) / top;
  return [left, right];
}
