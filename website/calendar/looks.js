// @ts-check
// What is seen first: the way from the highest day so far to today, in taller rows. And the words that go with it.
import { PLACE, YEAR } from "./cloth.js";
import { longDate, usd } from "./days.js";

const dated = (/** @type {number} */ i) => longDate(i).replace(/\u00a0/g, " ");
const SCALE = 22.5, // plain rows in the picture's height: the more, the taller those that stand out
  FULL = 60, // days of the way in a year for its row to stand at its tallest: the longer the wait, the taller, so a price near its highest has rows all alike
  ALONE = 1.7; // of the room there is, what one year alone leaves to the others

/** @param {Awaited<ReturnType<typeof import("./days.js").loadDays>>} days */
export function seenBy(days) {
  const priced = (/** @type {number} */ i) => days.height(i) !== null,
    top = (/** @type {number} */ i) => (priced(i) ? days.peakDay[i] : -1);
  const { last } = days,
    high = days.peakDay[last],
    /** How much of the way lies in a year, 0 to 1; and in all of them. */
    way = (/** @type {number} */ y) => (y < YEAR[high] || y > YEAR[last] ? 0 : Math.min(1, ((y === YEAR[last] ? PLACE[last] : 365) - (y === YEAR[high] ? PLACE[high] : 0)) / FULL));
  let all = 0;
  for (let y = YEAR[high]; y <= YEAR[last]; y++) all += way(y);
  /** @type {import("./rows.js").Look} */
  const look = {
    gap: 2,
    top,
    note: (i) => ["Highest day", usd(days.day.price_close[i])],
    // Today has its way down in taller rows; a day picked elsewhere has its own year open.
    year: (y, at, reading, height) => {
      const rows = YEAR[last] - YEAR[days.priced] + 1,
        room = Math.max(0, height / Math.max(15, height / SCALE) - rows), // in plain rows, what is left over once every year has one
        rest = at === last && !reading,
        share = rest ? way(y) / Math.max(ALONE, all) : y === YEAR[at] ? 1 / ALONE : 0;
      return { tall: 1 + room * share, open: +(reading && y === YEAR[at]) };
    },
  };
  /** The sentence and the line under it. @returns {[string, string]} */
  const words = (/** @type {number} */ i) => {
    const line = `${dated(i)} `;
    if (!priced(i)) return ["Bitcoin had no price yet", line];
    const h = /** @type {number} */ (days.height(i)),
      n = Math.max(1, Math.round((1 - h) * 100)),
      now = i === last;
    return [h === 1 ? (now ? "Bitcoin is at its highest" : "The highest day by then") : now ? `Bitcoin is ${n}% below its highest day` : `${n}% below the highest day by then`, `${line}<b>${usd(days.day.price_close[i])}</b>`];
  };
  return { look, words };
}
