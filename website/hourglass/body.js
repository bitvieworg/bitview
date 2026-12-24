// @ts-check
// The glass as a thing in the hand: where it is, how it's turned, and what the hand and the ground do to it.
// Lengths in bulb radii, times in seconds, everything in the room's frame: x right, y up, z towards the eye.

import { HALF, WIDE } from "./shape.js";

/** @typedef {[number, number, number]} V3 @typedef {[number, number, number, number]} Q x, y, z, w */
/** @param {V3} a @param {V3} b */ export const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
/** @param {V3} a @param {V3} b @returns {V3} */ export const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** @param {V3} a @param {number} k @returns {V3} */ export const times = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
/** @param {V3} a @param {V3} b @returns {V3} */ const plus = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
/** @param {V3} a @param {number} most @returns {V3} */ const atMost = (a, most) => times(a, Math.min(1, most / (Math.hypot(...a) || 1)));
/** @param {Q} a @param {Q} b @returns {Q} first b, then a */
const mul = (a, b) => { const v = plus(plus(times([b[0], b[1], b[2]], a[3]), times([a[0], a[1], a[2]], b[3])), cross([a[0], a[1], a[2]], [b[0], b[1], b[2]])); return [...v, a[3] * b[3] - dot([a[0], a[1], a[2]], [b[0], b[1], b[2]])]; };
/** @param {V3} v a turn: its axis, as long as its angle @returns {Q} */
const turnBy = (v) => { const a = Math.hypot(...v), s = a > 1e-9 ? Math.sin(a / 2) / a : 0.5; return [v[0] * s, v[1] * s, v[2] * s, Math.cos(a / 2)]; };
/** @param {Q} q @returns {V3} */
const turnOf = (q) => { const k = q[3] < 0 ? -1 : 1, s = Math.hypot(q[0], q[1], q[2]), a = 2 * Math.atan2(s, q[3] * k); return times([q[0], q[1], q[2]], s > 1e-9 ? (a * k) / s : 0); };
/** @param {Q} q @returns {[V3, V3, V3]} the room's x, y and z, as the glass sees them */
export const frame = ([x, y, z, w]) => [[1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)], [2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)], [2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)]];

/** How high the middle stands when the glass touches the ground, leaning so its axis rises by `lean` (1 upright, 0 lying). @param {number} lean */
const standing = (lean) => { const a = Math.abs(lean), s = Math.sqrt(Math.max(0, 1 - a * a)); return Math.max(HALF * a + 0.8 * s, 1.2 * a + WIDE * s); };

export function createBody() {
  /** @type {Q} */ let q = [0, 0, 0, 1];
  /** @type {Q} */ let to = q;
  /** @type {V3} */ let turn = [0, 0, 0];
  /** @type {V3} */ let at = [0, HALF, 0];
  /** @type {V3} */ let speed = [0, 0, 0];
  /** @type {V3} */ let carried = [0, 0, 0];
  let held = false;

  return {
    get held() { return held; },
    get at() { return at; },
    get frame() { return frame(q); },
    /** Which half is up (1 or -1), and how upright it stands (0 to 1). */
    get lean() { return frame(q)[1][1]; },
    get still() { return !held && Math.hypot(...turn) < 0.004 && Math.hypot(...speed) < 0.004 && Math.abs(frame(q)[1][1]) > 0.99999; },
    grab() { held = true, to = q, carried = plus(at, [0, -standing(frame(q)[1][1]), 0]); },
    letGo() { held = false; },
    /** The finger went from one place on the glass's ball to another, and that far in the room. @param {V3} a @param {V3} b @param {V3} by @param {number} [reach] how much further it turns than the finger goes @param {number} [side] 1 for a finger on its upper half, -1 on its lower: a push sideways, which would only spin a round thing unseen, tips it over that way */
    drag(a, b, by, reach = 1, side = 0) {
      const [x, y, z] = cross(a, b), axis = /** @type {V3} */ (side ? [x, 0, z - side * y] : [x, y, z]), s = Math.hypot(...axis);
      if (s > 1e-9) to = mul(turnBy(times(axis, (reach * Math.atan2(s, dot(a, b))) / s)), to);
      carried = atMost(plus(carried, times(by, 0.3)), 0.7);
    },
    /**
     * Moves it on, and says what the sand inside feels, in the glass's frame.
     * @param {number} dt
     */
    step(dt) {
      const lean = frame(q)[1][1];
      /** @type {V3} */ let twist;
      /** @type {V3} */ let push;
      if (held) {
        const stiff = 24, e = turnOf(mul(to, [-q[0], -q[1], -q[2], q[3]]));
        twist = plus(times(e, stiff * stiff), times(turn, -2 * stiff));
        const home = /** @type {V3} */ ([carried[0], Math.max(0.22, carried[1] + 0.22) + standing(lean), carried[2]]);
        push = plus(times(plus(home, times(at, -1)), 18 * 18), times(speed, -36));
      } else {
        // It rights itself to the end it is falling towards, and lands. Its spin about the vertical runs out by itself.
        const axis = /** @type {V3} */ (frame(q).map((row) => row[1])), soon = plus(axis, times(cross(turn, axis), 0.2)), up = Math.sign(soon[1]) || 1;
        const tip = cross(axis, [0, up, 0]), s = Math.hypot(...tip), angle = Math.atan2(s, axis[1] * up);
        twist = plus(times(tip, s > 1e-6 ? (angle / s) * 52 : 0), [-turn[0] * 9.5, -turn[1] * 2.6, -turn[2] * 9.5]);
        push = plus(times(plus([0, HALF - 0.02, 0], times(at, -1)), 70), times(speed, -13));
      }
      twist = atMost(twist, 900), push = atMost(push, 420);
      const was = speed;
      turn = plus(turn, times(twist, dt)), q = mul(turnBy(times(turn, dt)), q);
      const n = Math.hypot(...q); q = [q[0] / n, q[1] / n, q[2] / n, q[3] / n];
      speed = plus(speed, times(push, dt)), at = plus(at, times(speed, dt));
      const low = standing(frame(q)[1][1]);
      if (at[1] < low) at = [at[0], low, at[2]], speed = [speed[0] * 0.9, speed[1] < -0.6 ? -0.22 * speed[1] : Math.max(0, speed[1]), speed[2] * 0.9];
      const [x, y, z] = frame(q), inside = (/** @type {V3} */ v) => plus(plus(times(x, v[0]), times(y, v[1])), times(z, v[2]));
      const shove = atMost(times(plus(speed, times(was, -1)), 1 / dt), 420);
      return { pull: inside(plus([0, -45, 0], times(shove, -1))), turn: inside(turn), twist: inside(twist), down: inside([0, -1, 0]) };
    },
  };
}
