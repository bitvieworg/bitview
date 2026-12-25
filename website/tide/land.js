// @ts-check
// When a payment gets into a block, reckoned from how much is paid more than it, how fast blocks come and how many of them took its rate. Nothing here asks a server or reads the page, so it can be judged on past moments
// (chance.mjs in the notes does, and fits the figures below again).
/** @typedef {ReturnType<typeof landing>} Wait */

/** @param {number[]} values @param {number} part */
export function quantile(values, part) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.floor(part * sorted.length))];
}

/** How far waits lie apart that begin at the same place: the higher, the closer together. (The month fits 1.6 best, its halves 1.8 and 1.45.) */
const SPREAD = 1.6;
/** A rate that fewer of the last day's blocks took than this waits so many times longer, and one never knows how long: its waits lie further apart. Without that such a rate was in 10 to 20 times in 100 less often than said. */
const RARELY = 0.3, LONGER = 1.4, WIDER = 1;
/**
 * How long one waits who stands so many blocks deep, in seconds. `share`: how often one is in within a time; `within`: the time in which one is in that often.
 * At the front half are in once half of all next blocks are found (ln 2 of a gap); further back it grows with the square of the depth, as while one waits others come who pay more.
 * How near it came to what blocks took: words.js, TIMES. (Tried, and hardly better: what came in during the last hour, the last twelve blocks, the hour, the weekday.)
 * @param {number} deep in blocks @param {number} pace in seconds a block @param {number} taken the part of the last day's blocks that took the rate
 */
export function landing(deep, pace, taken) {
  const rare = taken < RARELY, spread = rare ? WIDER : SPREAD, half = Math.LN2 * pace * (rare ? LONGER : 1) * (1 + deep) ** 2;
  return {
    share: (/** @type {number} */ time) => 1 / (1 + (half / time) ** spread),
    within: (/** @type {number} */ share) => half * (share / (1 - share)) ** (1 / spread),
  };
}
