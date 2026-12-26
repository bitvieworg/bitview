/** What the page and its layer (lay.js, a worker) both know of a stone: how large it is, which one, and how the tide's edge runs. */

/** The same random numbers for the same stone, always. @param {number} n */
export const rnd = n => { n = Math.imul(n ^ n >>> 15, 0x2c1b3c6d); n = Math.imul(n ^ n >>> 12, 0x297a2d39); return ((n ^ n >>> 15) >>> 0) / 4294967296; };
/** The edge a wave leaves on the sand. @param {number} x @param {number} k @param {number} unit */
export const reach = (x, k, unit) => (9 * Math.sin(x / (61 * unit) + k * 2.1) + 5 * Math.sin(x / (23 * unit) + k)) * unit;
/** By a root of the amount: 2,000 BTC and 300 sats lie on one beach, and yet a few are far larger than all others. @param {number} sats @param {number} unit */
export const radius = (sats, unit) => (.8 + .034 * sats ** .27) * unit;
/** The ground a stone takes with the gaps around it, by its radius squared (its own would be 3.14, less where small ones lie in those of large ones), as lay.js packs them. */
export const GROUND = 4.1;
/** Its colour is what it pays for its room, from the cheapest (0, 0.1 sat/vB) to the dearest (1, 1,000 sat/vB), each quarter ten times the last; a little chance, as no two stones are alike. @param {number} rate sat/vB @param {number} seed */
export const tone = (rate, seed) => Math.min(.999, Math.max(0, (1 + Math.log10(rate + .001)) / 4 + (rnd(seed + 3) - .5) * .16));
