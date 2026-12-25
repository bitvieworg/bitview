// @ts-check
// The page's one day. Any section may move it; all of them show it.
import { spring } from "/modules/bitview-motion/physics.js";
import { motionTime } from "/modules/bitview-motion/clock.js";
import { reduced } from "/modules/bitview-motion/reduced.js";
import { FIRST } from "./data.js";

/** A value that springs to rest. */
export function mover(v = 0) {
  /** @type {ReturnType<typeof spring> | null} */ let s = null;
  let since = motionTime(), target = v;
  return {
    get v() { return v; }, get moving() { return s !== null; },
    set(/** @type {number} */ to) { v = target = to; s = null; },
    to(/** @type {number} */ to, duration = 280, rest = .001) { if (to === target && (s || v === to)) return; target = to; if (reduced()) { v = to; s = null; return; } s = spring({ from: v, to, duration, rest }); since = motionTime(); },
    step(/** @type {number} */ now) { if (!s) return; const t = since(now); if (s.done(t)) { v = target; s = null; } else v = s.at(t); },
  };
}

/** @param {number} last today @param {number} day the one it opens on @param {(day: number) => number} nearest the nearest one that can be shown at once @param {(day: number) => Promise<void>} reach sees to it that a day can be shown @param {() => void} changed @param {(rests: boolean) => void} moved */
export function days(last, day, nearest, reach, changed, moved) {
  const lag = mover(), within = (/** @type {number} */ d) => Math.max(FIRST, Math.min(last, d)); // (`lag`: how many days it still has to glide.)
  let held = false, asks = 0;
  const tell = (/** @type {boolean} */ rests) => { moved(rests); changed(); };
  return {
    last, nearest,
    /** The day it stands on or is on its way to: one that can be shown at once. */ get day() { return held ? nearest(day) : day; },
    /** Where it is this very moment, between two days too. */ get at() { return within(day + lag.v); },
    /** The day whose figures stand there now. */ get shown() { return held || lag.moving ? nearest(within(day + lag.v)) : day; },
    get held() { return held; }, get moving() { return lag.moving; },
    step: (/** @type {number} */ now) => lag.step(now),
    /** @param {number} to @param {boolean} [glides] */
    async go(to, glides = true) {
      const mine = ++asks; to = within(Math.round(to));
      await reach(to); if (mine !== asks || held) return;
      const now = day + lag.v; lag.set(0); if (glides) { lag.set(now - to); lag.to(0, 340, 1); }
      day = to; tell(true);
    },
    /** A hand takes it, and it catches up with the hand. @param {number} to */
    take(to) { asks++; held = true; const now = day + lag.v; day = within(to); lag.set(now - day); lag.to(0, 240, 1); tell(false); },
    /** The hand moves it. @param {number} to */
    move(to) { day = within(to); changed(); },
    /** The hand lets go: it stands on the nearest day that can be shown. */
    drop() { if (!held) return; held = false; const now = day + lag.v; day = nearest(day); lag.set(now - day); lag.to(0, 160, 1); tell(true); },
  };
}
/** @typedef {ReturnType<typeof days>} Days */
