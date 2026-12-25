// @ts-check
// What the page reads from the server, kept once read: each day's coins by the price they last moved at, with what of them
// is in profit and in loss, and the prices.
import { json } from "/assets/read.js";
import { STEP, dayOf, isoOf } from "./words.js";

/** What is measured, and which coins, how each counts. @typedef {{ data: "supply" | "realized_cap" | "unrealized_pnl", cohort: string, weight: string }} Asked */
/**
 * A day's coins: each measure by step of $1,000, at [84] those that last moved from $84,000 up to $85,000; `reach`, the
 * highest step that has any; and each measure of what is in profit and in loss, split by the server at each coin's exact price
 * (undefined from a server older than the page: v2026.12.4 is the first to say it).
 * @typedef {{ day: number, close: number, reach: number, inProfit?: Record<Asked["data"], number>, inLoss?: Record<Asked["data"], number>, supply: Float64Array, realized_cap: Float64Array, unrealized_pnl: Float64Array }} Coins
 */

/** Each age the server keeps: its name there, here, and from how many days to how many. @type {[id: string, name: string, from: number, to: number][]} */
export const AGES = [
  ["age_under_1h", "Under 1 hour", 0, 0], ["age_1h_to_1d", "1 hour to 1 day", 0, 1], ["age_1d_to_1w", "1 day to 1 week", 1, 7], ["age_1w_to_1m", "1 week to 1 month", 7, 30],
  ["age_1m_to_2m", "1 to 2 months", 30, 60], ["age_2m_to_3m", "2 to 3 months", 60, 90], ["age_3m_to_4m", "3 to 4 months", 90, 120], ["age_4m_to_5m", "4 to 5 months", 120, 150], ["age_5m_to_6m", "5 to 6 months", 150, 180], ["age_6m_to_9m", "6 to 9 months", 180, 270], ["age_9m_to_1y", "9 months to 1 year", 270, 365],
  ["age_1y_to_18m", "1 year to 18 months", 365, 540], ["age_18m_to_2y", "18 months to 2 years", 540, 730], ["age_2y_to_3y", "2 to 3 years", 730, 1095], ["age_3y_to_4y", "3 to 4 years", 1095, 1460], ["age_4y_to_5y", "4 to 5 years", 1460, 1825], ["age_5y_to_6y", "5 to 6 years", 1825, 2190], ["age_6y_to_7y", "6 to 7 years", 2190, 2555], ["age_7y_to_8y", "7 to 8 years", 2555, 2920],
  ["age_8y_to_10y", "8 to 10 years", 2920, 3650], ["age_10y_to_12y", "10 to 12 years", 3650, 4380], ["age_12y_to_15y", "12 to 15 years", 4380, 5475], ["age_over_15y", "Over 15 years", 5475, 36500],
];

// ── A day's coins ──

/** @type {Map<string, Coins>} */
const kept = new Map();
/** @type {Map<string, Promise<Coins>>} */
const asked = new Map();
/** How many answers have come in: what is worked out from them is worked out again when it moves on. */
export let arrivals = 0;

const keyOf = (/** @type {string} */ cohort, /** @type {string} */ weight, /** @type {number | "last"} */ day) => `${cohort}:${weight}:${day}`;
export const coins = (/** @type {string} */ cohort, /** @type {string} */ weight, /** @type {number} */ day) => kept.get(keyOf(cohort, weight, day));

/** Reads a day's coins, or the last day's, always anew. Two asks at once are one. @returns {Promise<Coins>} */
export function readCoins(/** @type {string} */ cohort, /** @type {string} */ weight, /** @type {number | "last"} */ day) {
  const key = keyOf(cohort, weight, day), pending = asked.get(key);
  if (pending) return pending;
  const read = (async () => {
    const said = await json(`/api/urpd/${cohort}${day === "last" ? "" : `/${isoOf(day)}`}?agg=lin1000${weight === "none" ? "" : `&weight=${weight}`}`);
    const { price, supply } = said.buckets, size = price.length ? Math.round(price.at(-1) / STEP) + 1 : 1;
    const bySteps = (/** @type {number[]} */ amounts) => {
      const steps = new Float64Array(size);
      for (let i = 0; i < price.length; i++) steps[Math.round(price[i] / STEP)] = amounts[i];
      return steps;
    };
    const top = supply.findLastIndex((/** @type {number} */ amount) => amount > 0);
    const its = { day: dayOf(said.date), close: said.close, reach: top < 0 ? 0 : Math.round(price[top] / STEP), inProfit: said.in_profit, inLoss: said.in_loss, supply: bySteps(supply), realized_cap: bySteps(said.buckets.realized_cap), unrealized_pnl: bySteps(said.buckets.unrealized_pnl) };
    kept.set(keyOf(cohort, weight, its.day), its);
    arrivals++;
    return its;
  })().finally(() => asked.delete(key));
  asked.set(key, read);
  return read;
}
/** A day's coins, read only if they aren't here; asked a second time at once, or one answer lost of some 500 would stop the land. */
export const needCoins = async (/** @type {string} */ cohort, /** @type {string} */ weight, /** @type {number} */ day) => coins(cohort, weight, day) ?? readCoins(cohort, weight, day).catch(() => readCoins(cohort, weight, day));

/** Reads again all that is kept of a day: one that has just ended stands as it was last asked for, hours before in a tab left open. */
export const readAgain = (/** @type {number} */ day) => Promise.all([...kept.keys()].map((key) => key.split(":")).filter(([, , of]) => Number(of) === day).map(([cohort, weight]) => readCoins(cohort, weight, day)));

/** What is still to be read, in order, and how many are on their way. @type {[cohort: string, weight: string, day: number][]} */
let waiting = [];
let reading = 0;
/**
 * Reads these, a few at a time, in place of whatever was still waiting: `came` after each, `failed` at each that
 * fails, which takes no other: one bad answer leaves the rest to come, a lost line soon ends them all.
 * None starts in a hidden tab: the page asks again when it is back in sight.
 * @param {typeof waiting} list @param {() => void} came @param {(error: unknown) => void} failed
 */
export function fill(list, came, failed) {
  waiting = list.filter(([cohort, weight, day]) => !coins(cohort, weight, day));
  const next = async () => {
    const one = document.hidden ? undefined : waiting.shift();
    if (!one) return;
    reading++;
    try {
      await needCoins(...one);
    } catch (error) {
      return failed(error);
    } finally {
      reading--;
    }
    came();
    void next();
  };
  while (reading < 32 && waiting.length && !document.hidden) void next();
}

// ── The prices ──

/** Each day's lowest, highest and closing price since 2009, by its number. @typedef {{ low: number[], high: number[], close: number[] }} Prices */
/** @type {Prices | undefined} */
export let prices;
/** @type {Promise<Prices> | undefined} */
let pricesAsked;
/** Reads them, once, or `anew`: a day has begun. */
export function readPrices(anew = false) {
  if (anew) pricesAsked = undefined;
  pricesAsked ??= json("/api/series/bulk?series=price_low,price_high,price_close&index=day1").then(([low, high, close]) => (arrivals++, (prices = { low: low.data, high: high.data, close: close.data })));
  pricesAsked.catch(() => (pricesAsked = undefined));
  return pricesAsked;
}
/** The price this second. @returns {Promise<number>} */
export const readPrice = () => json("/api/oracle/price", { limit: 5000 });
