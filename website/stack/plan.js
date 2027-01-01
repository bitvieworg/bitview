// @ts-check
// Stack's plans, day by day: when each buys, and what it came to. The page draws them; Home says what the page opens with (`opened`). A day is counted from 1 January 2009, and `price` holds each day's close by that count.

/** @typedef {"day" | "week" | "month"} Every */
/** @typedef {{ start: number, data: (number | null)[] }} Series */
/** @typedef {{ price: Float64Array, from: number, to: number, every: Every, amount: number, spent: Float64Array, held: Float64Array, cash: Float64Array, buys: number }} Run */
/** @typedef {{ day: (d: number, saved: boolean) => void, put: number, coins: number, cash: number, buys: number }} Stepper */
/** @typedef {ReturnType<typeof ruleOf>} Rule */

export const DAY = 86_400_000, ORIGIN = Date.UTC(2009, 0, 1);
/** What a bare address opens on: the smart plan, over the last `years` years to the last day. @type {{ amount: number, every: Every, years: number }} */
export const OPENING = { amount: 100, every: "week", years: 4 };
/** Highest to deepest: a close at or under one buys its share of the savings (the deepest it's under). @type {[string, number][]} */
export const FLOORS = [["p95", 0.1], ["p98", 0.2], ["p99", 0.4], ["p99_5", 0.8], ["p99_9", 1]];
/** What the rule reads: the floors, then what young coins cost, on average and at the median. */
export const SERIES = [...FLOORS.map(([p]) => `bedrock_mobile_supply_floor_${p}`), "age_under_6m_mobile_capitalized_price", "age_under_6m_mobile_median_capitalized_price"];
/** WAIT nothing, FLOOR a share of the savings, RETAKE all of them, DCA each saving as it comes. */
export const WAIT = 0, FLOOR = 1, RETAKE = 2, DCA = 3;

export const ymd = (/** @type {number} */ day) => {
  const at = new Date(ORIGIN + day * DAY);
  return [at.getUTCFullYear(), at.getUTCMonth(), at.getUTCDate()];
};
/** 29 Feb: 28 Feb's. */
export const yearsBefore = (/** @type {number} */ day, /** @type {number} */ years) => {
  const [y, m, d] = ymd(day);
  return (Date.UTC(y - years, m, Math.min(d, new Date(Date.UTC(y - years, m + 1, 0)).getUTCDate())) - ORIGIN) / DAY;
};
/** A shorter month: its last day. */
export function* buyDays(/** @type {number} */ from, /** @type {Every} */ every) {
  if (every !== "month") for (let day = from; ; day += every === "week" ? 7 : 1) yield day;
  const [y, m, d] = ymd(from);
  for (let k = 0; ; k++) yield (Date.UTC(y, m + k, Math.min(d, new Date(Date.UTC(y, m + k + 1, 0)).getUTCDate())) - ORIGIN) / DAY;
}

/** What the smart plan does on each day from `first` to `last`, and why. @param {Float64Array} price @param {number} first @param {number} last @param {Series[]} all SERIES, in its order */
export function ruleOf(price, first, last, all) {
  // The server publishes a series from the day it can say one (a floor, only once it has history to rank), so
  // plans start once every one has begun. From then each is whole: a day missing would change the rule's answer.
  const since = Math.max(first, ...all.map((series) => series.start + series.data.findIndex((v) => v !== null)));
  for (const series of all) {
    if (series.start + series.data.length - 1 < last || series.data.slice(since - series.start).some((v) => v === null)) throw new Error("Some of its days are missing.");
  }
  const level = (/** @type {number} */ k, /** @type {number} */ d) => /** @type {number} */ (all[k].data[d - all[k].start]);
  const MEAN = FLOORS.length, MEDIAN = MEAN + 1, n = last + 1;
  const phase = new Uint8Array(n), share = new Float64Array(n), high = new Float64Array(n), highDay = new Int32Array(n), began = new Int32Array(n);
  let now = WAIT, top = 0, topDay = first;
  for (let d = first; d <= last; d++) {
    const p = price[d], record = d > first && p > top, was = now;
    if (p > top) [top, topDay] = [p, d];
    [high[d], highDay[d]] = [top, topDay];
    if (record) now = WAIT;
    else if (now === RETAKE) now = DCA;
    else {
      if (now === WAIT && d >= since && p <= level(0, d)) now = FLOOR;
      if (now === FLOOR && p > Math.max(level(MEAN, d), level(MEDIAN, d))) now = RETAKE;
    }
    phase[d] = now;
    began[d] = d === first || now !== was ? d : began[d - 1];
    if (now === FLOOR) FLOORS.forEach(([, s], k) => p <= level(k, d) && (share[d] = s));
  }
  return { since, level, phase, share, high, highDay, began };
}

/** The same amount every time. @returns {Stepper} */
export function plainly(/** @type {Float64Array} */ price, /** @type {number} */ amount) {
  return {
    put: 0,
    coins: 0,
    cash: 0,
    buys: 0,
    day(d, saved) {
      if (!saved) return;
      this.put += amount;
      this.coins += amount / price[d];
      this.buys++;
    },
  };
}
/** The same amount saved every time, bought as the rule says. @returns {Stepper} */
export function smartly(/** @type {Float64Array} */ price, /** @type {number} */ amount, /** @type {Rule} */ { phase, share }) {
  return {
    put: 0,
    coins: 0,
    cash: 0,
    buys: 0,
    day(d, deposit) {
      if (deposit) {
        this.put += amount;
        this.cash += amount;
      }
      const spend = Math.min(this.cash, phase[d] === FLOOR ? this.cash * share[d] : phase[d] === RETAKE ? this.cash : phase[d] === DCA && deposit ? amount : 0);
      if (spend > 0) {
        this.coins += spend / price[d];
        this.cash -= spend;
        this.buys++;
      }
    },
  };
}

/** A plan from one day to another: the smart one with its rule, the plain one without. @returns {Run} */
export function run(/** @type {Float64Array} */ price, /** @type {number} */ from, /** @type {number} */ to, /** @type {Every} */ every, /** @type {number} */ amount, /** @type {Rule | null} */ rule = null) {
  const n = to - from + 1, spent = new Float64Array(n), held = new Float64Array(n), cash = new Float64Array(n), days = buyDays(from, every);
  const step = rule ? smartly(price, amount, rule) : plainly(price, amount);
  let next = /** @type {number} */ (days.next().value);
  for (let i = 0; i < n; i++) {
    const saved = from + i === next;
    step.day(from + i, saved);
    if (saved) next = /** @type {number} */ (days.next().value);
    spent[i] = step.put;
    held[i] = step.coins;
    cash[i] = step.cash;
  }
  return { price, from, to, every, amount, spent, held, cash, buys: step.buys };
}
export const worthOf = (/** @type {Run} */ r, /** @type {number} */ i) => r.held[i] * r.price[r.from + i] + r.cash[i];

/** What the plan the page opens with is worth on the last day. Its rule begins anew at each record close, so its series are read from the last one before the plan, not whole.
 * @param {Float64Array} price @param {(start: number) => Promise<Series[]>} read SERIES from a day on */
export async function opened(price, read) {
  const last = price.length - 1, from = yearsBefore(last, OPENING.years) + 1;
  let record = 0;
  for (let d = 1; d <= from; d++) if (price[d] > price[record]) record = d;
  return worthOf(run(price, from, last, OPENING.every, OPENING.amount, ruleOf(price, record, last, await read(record))), last - from);
}
