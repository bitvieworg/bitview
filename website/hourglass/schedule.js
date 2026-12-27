// @ts-check
// How many bitcoin existed on a day: the chain's own count at the end of each month, a straight line between.
// Until that is read, or without it, the halvings on their real days, each worth 210,000 blocks, and the first year's end.

export const day = (/** @type {string} */ s) => Date.parse(s) / 86_400_000; // (counted from 1970)
/** The halvings so far, and about when the next one comes. */
export const HALVINGS = ["2012-11-28", "2016-07-09", "2020-05-11", "2024-04-20", "2028-04-17"].map(day);
const START = day("2009-01-03");
/** A day and the bitcoin out by its end. @type {[number, number][]} */
let known = [[START, 0], [day("2009-12-31"), 1_624_450], ...HALVINGS.map((at, i) => /** @type {[number, number]} */ ([at, 21e6 * (1 - 0.5 ** (i + 1))]))];
/** @param {number[]} months bitcoin out at the end of each month from January 2009, the last one until now */
export function learn(months) {
  known = [[START, 0], ...months.map((n, i) => /** @type {[number, number]} */ ([i < months.length - 1 ? Date.UTC(2009, i + 1, 0) / 86_400_000 : Date.now() / 86_400_000, n]))];
}
/** @param {number} at a day */
export function bitcoinBy(at) {
  const past = known.findIndex(([day]) => day > at), i = past < 0 ? known.length - 1 : Math.max(1, past), [from, a] = known[i - 1], [to, b] = known[i];
  return a + ((at - from) / (to - from)) * (b - a);
}
