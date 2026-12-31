// @ts-check
// What the fireworks sound like, worked out from the same plan: near ones thump, far ones arrive later and duller, willows crackle as they fall, the far bank answers. One bell at the end.
import { SHAPES, dice } from "./plan.js";
/** @typedef {import("./plan.js").Shell} Shell */

/** @param {{ shells: Shell[], at: number[], biggest: number, over: number, end: number }} p @param {number} rate @returns {[Float32Array, Float32Array]} */
export function sound({ shells, at, biggest, over, end }, rate) {
  const N = Math.round(end * rate), out = /** @type {[Float32Array, Float32Array]} */ ([new Float32Array(N), new Float32Array(N)]), room = new Float32Array(N), roll = dice(3), crackles = SHAPES.map(([name]) => name === "crackle" || name === "willow");
  /** @param {number} t @param {number} long @param {number} pan 0 left, 1 right @param {number} far how much the far bank answers @param {(t: number, i: number) => number} wave */
  const add = (t, long, pan, far, wave) => { const from = Math.round(t * rate), l = Math.sqrt(1 - pan), r = Math.sqrt(pan); for (let i = Math.max(0, -from); i < long * rate && from + i < N; i++) { const v = wave(i / rate, i); out[0][from + i] += v * l; out[1][from + i] += v * r; room[from + i] += v * far; } };
  for (const s of shells) {
    const near = Math.min(1, Math.max(0, (s.reach - 80) / 420)), loud = (s.n / 1000) ** 1.1 * (.055 + .95 * near ** 1.5) * (s.reach > 600 ? 2.1 : 1), pan = .22 + .56 * s.x / 1080, t = s.t + .03 + .20 * (1 - near) ** 2, deep = 78 - 34 * near + 10 * roll(), hold = 7.5 - 4.6 * near;
    let turn = 0, a = 0, b = 0; const soft = .0012 + .010 * (1 - near), open = .025 + .20 * near ** .8; // (a far one has lost its edge on the way)
    const [drop, body, snap, wash] = [34, hold, 15 - 8 * near, 2.6].map((v) => Math.exp(-v / rate)), noise = 5.2 / Math.sqrt(open * 10); let pitch = 1, thump = 1, crack = 1, air = 1; // (falling curves as running products: an exp for each of 30 million samples took seconds)
    add(t, .5 + 1.1 * near, pan, .5 + .3 * near, (u) => { turn += 2 * Math.PI * deep * (1 + 2.2 * pitch) / rate; a += open * (roll() * 2 - 1 - a); b += open * (a - b); const v = loud * Math.min(1, u / soft) * (Math.sin(turn) * thump * .85 + Math.sin(turn * 4.03) * thump * crack * .42 + b * noise * (crack + .10 * air)); pitch *= drop; thump *= body; crack *= snap; air *= wash; return v; });
    if (crackles[s.shape] || s.n > 1500 || s.reach > 330) { // crackle: each star that goes out is a tiny click of its own
      const clicks = Math.min(260, s.n * .22 * (.4 + near)), life = s.life; for (let j = 0; j < clicks; j++) { const u = life * (.45 + .75 * Math.sqrt(roll())), hiss = .25 + .5 * roll(), fade = 700 + 1500 * roll(); let c = 0; add(t + u, .006, Math.min(.95, Math.max(.05, pan + .5 * (roll() - .5))), .25, (v) => { const n = roll() * 2 - 1; c += hiss * (n - c); return (n - c) * .055 * (.35 + near) * Math.exp(-v * fade) * (.3 + roll()); }); }
    }
  }
  // the biggest day's shell on its way up: a thin whistle in the dark, then nothing
  const up = 1.05, from = at[biggest] - up - .08; let turn = 0; add(from, up, .5, .7, (u) => { const q = u / up; turn += 2 * Math.PI * (760 + 900 * q ** .6 + 14 * Math.sin(u * 41)) / rate; return .030 * Math.sin(Math.PI * q ** .7) ** 1.4 * (Math.sin(turn) + .25 * Math.sin(2 * turn)); });
  // the last burst's echo goes on as a low chord, and midnight's one bell comes out of it
  const last = at[at.length - 1]; for (const [ratio, level] of [[.5, .5], [.75, .22], [1, .34], [1.5, .12]]) add(last + .12, 6.2, .5, .6, (u) => .085 * level * Math.min(1, u / .35) * Math.exp(-u * .34) * (1 + .12 * Math.sin(u * 4.4 * ratio)) * Math.sin(2 * Math.PI * 293.66 * ratio * u));
  for (const [ratio, level, fade] of [[.5, .30, .55], [1, .42, .8], [1.2, .26, 1.1], [1.5, .16, 1.4], [2, .30, 1.5], [2.52, .12, 2.4], [2.67, .10, 2.6], [3.01, .10, 3.1], [4.1, .07, 4.4], [5.4, .04, 6]]) add(over + .55, 3.6, .5, .5, (u) => .34 * level * Math.min(1, u / .012) * Math.exp(-u * fade) * Math.sin(2 * Math.PI * 293.66 * ratio * u * (1 + .0004 * Math.sin(u * 5))));
  // the far bank: echoes that come late, dull and wide
  for (const [e, taps] of [[0, [.137, .293, .419, .631, .877]], [1, [.163, .271, .457, .597, .921]]]) { const o = out[/** @type {0|1} */ (e)], lines = /** @type {number[]} */ (taps).map((d) => ({ b: new Float32Array(Math.round(d * rate)), i: 0, low: 0 })); for (let i = 0; i < N; i++) { let v = 0; for (const q of lines) { const x = q.b[q.i]; q.low += .10 * (x - q.low); q.b[q.i] = room[i] + q.low * .46; q.i = (q.i + 1) % q.b.length; v += q.low; } o[i] += v * .24; } }
  // as loud as a phone needs, never cut off hard
  const rms = Math.sqrt(out[0].reduce((m, v) => m + v * v, 0) / N), gain = .17 / rms; for (const o of out) for (let i = 0; i < N; i++) o[i] = Math.tanh(o[i] * gain) * .78 * Math.min(1, i / 200, (N - i) / (.5 * rate));
  return out;
}

// As a worker (the post's film): a plan and a rate come in, the two sides go out.
if (typeof document === "undefined" && "WorkerGlobalScope" in globalThis) onmessage = ({ data }) => { const [left, right] = sound(data.plan, data.rate); /** @type {any} */ (globalThis).postMessage([left, right], [left.buffer, right.buffer]); };
