// @ts-check
// How many bitcoin existed on a day, and the other way round: the chain's own count at the end of each month, a straight line between.
// Until that is read, or without it, the halvings on their real days, each worth 210,000 blocks.

export const GRAINS = 1_000_000, PER_GRAIN = 21;
const day = (/** @type {string} */ s) => Date.parse(s) / 86_400_000;
export const FIRST = day("2009-01-03");
/** A day (counted from 1970) and the bitcoin out by its end. @type {[number, number][]} */
let known = [[FIRST, 0], [day("2012-11-28"), 10_500_000], [day("2016-07-09"), 15_750_000], [day("2020-05-11"), 18_375_000], [day("2024-04-20"), 19_687_500], [day("2028-04-17"), 20_343_750]];
/** @param {number[]} months bitcoin out at the end of each month from January 2009, the last one until now */
export function learn(months) {
  known = [[FIRST, 0], ...months.map((n, i) => /** @type {[number, number]} */ ([i < months.length - 1 ? Date.UTC(2009, i + 1) / 86_400_000 : Date.now() / 86_400_000, n]))];
}
/** @param {number} v @param {0 | 1} from @param {0 | 1} to */
function between(v, from, to) {
  const past = known.findIndex((k) => k[from] > v), i = past < 0 ? known.length - 1 : Math.max(1, past), a = known[i - 1], b = known[i];
  return a[to] + ((v - a[from]) / (b[from] - a[from])) * (b[to] - a[to]);
}
/** Grains out by a day. @param {number} at */
export const grainsBy = (at) => between(at, 0, 1) / PER_GRAIN;
/** The day on which that many were out. @param {number} grains */
export const dayOf = (grains) => between(grains * PER_GRAIN, 1, 0);
