// @ts-check
/** The one way every history is drawn: week by week, ending on what it is now. */

/** A life of days by its weeks, counted back from the last day: of each the average of its days, those without a value left out. (Its highest day instead would stand above every usual one, and the line would fall off a cliff at today's.) @param {(number | null)[]} days */
export const weeksOf = (days) => Array.from({ length: Math.ceil(days.length / 7) }, (_, i, last = days.length - 7 * (Math.ceil(days.length / 7) - 1 - i)) => { const some = days.slice(Math.max(0, last - 7), last).filter((v) => v != null).map(Number); return some.reduce((a, b) => a + b, 0) / (some.length || 1); });

/** Bitcoin's first two years, in weeks: a handful of people, whose one odd day would flatten all that came after. They don't set the scale; what is higher there ends at the top. */
const FIRST = 104;
/** A line in a box: its points across and up, 0 to 1.
 * @param {number[]} steps weeks or days @param {number} now what the last of them is now @param {{ near?: boolean, first?: boolean, most?: number }} [scale] near: whether it may stand on its lowest instead of on zero, as its scale says so; first: whether it begins with 2009; most: the record, which fits too unless it is a day so wild that all else would lie flat under it
 * @returns {{ floor: number, top: number, points: [number, number][] }} */
export function hill(steps, now, { near = false, first = false, most = 0 } = {}) {
  const all = [...steps.slice(0, -1), now], last = all.length - 1;
  const later = Math.max(0, ...all.slice(first ? FIRST : 0)), line = later || Math.max(0, ...all), top = most > 1.4 * line ? line : Math.max(line, most), least = Math.min(...all), floor = near && least > top / 2 ? Math.max(0, least - (top - least) / 4) : Math.min(0, least);
  return { floor, top, points: all.map((v, i) => [last ? i / last : 1, Math.min(1, (v - floor) / (top - floor || 1))]) };
}
