// @ts-check
// Amounts, fees and waits as people say them.
import { LONG } from "./fees.js";
import { heard } from "./server.js";

const grouped = new Intl.NumberFormat("en-US");
/** @param {number} n */
export const number = (n) => grouped.format(n);
/** @param {string} text */
export const capital = (text) => text[0].toUpperCase() + text.slice(1);
/** @param {number} n @param {string} what */
export const many = (n, what) => `${number(n)} ${what}${n === 1 ? "" : "s"}`;

/** Dollars for so many sats; null when there's no price. @param {number} sats */
export const dollars = (sats) => (heard.prices && heard.prices.USD > 0 ? (sats / 1e8) * heard.prices.USD : null);
const inSats = (/** @type {number} */ sats) => `${number(Math.ceil(sats))} sats`;
/** Dollars and cents, or in sats when there's no price. @param {number} sats */
export function money(sats) {
  const usd = dollars(sats);
  if (usd === null) return inSats(sats);
  if (usd >= 1e9) return `$${(usd / 1e9).toPrecision(2)} billion`;
  if (usd >= 1e6) return `$${(usd / 1e6).toPrecision(3)} million`;
  if (usd < 0.00995) return "under 1¢";
  return `$${usd >= 1000 ? number(Math.round(usd)) : usd.toFixed(2)}`;
}
/** @param {number} sats */
export const bitcoin = (sats) => `${(sats / 1e8).toLocaleString("en-US", { maximumFractionDigits: 8 })}\u00a0BTC`;
/** A fee: in cents below a dollar, two figures, so that a step in the queue shows. @param {number} sats */
export function fee(sats) {
  const usd = dollars(sats);
  if (usd === null) return inSats(sats);
  const cents = usd * 100;
  if (cents < 99.5) return `${cents >= 2.95 ? Math.round(cents) : cents.toFixed(1).replace(".0", "")}¢`;
  return `$${usd >= 9.995 ? number(Math.round(usd)) : usd.toFixed(2)}`;
}
/** An amount where there is little room: 40¢, $38K, $229M. @param {number} usd */
export function short(usd) {
  if (usd < 0.995) return `${usd >= 0.005 ? Math.max(1, Math.round(usd * 100)) : 0}¢`;
  const [n, unit] = usd >= 999.5e6 ? [usd / 1e9, "B"] : usd >= 999_500 ? [usd / 1e6, "M"] : usd >= 999.5 ? [usd / 1e3, "K"] : [usd, ""];
  return `$${unit && n < 9.95 ? n.toFixed(1).replace(".0", "") : Math.round(n)}${unit}`;
}

/** @param {number} seconds */
export function span(seconds) {
  if (seconds > LONG) return "a day or more";
  const minutes = Math.max(5, Math.ceil(seconds / 300 - 0.4) * 5);
  if (minutes < 55) return `${minutes}\u00a0minutes`;
  const halves = Math.max(2, Math.round(minutes / 30)), hours = Math.floor(halves / 2);
  if (halves % 2 && halves < 8) return hours === 1 ? "an hour and a half" : `${hours} and a half hours`;
  return hours === 1 ? "an hour" : `${Math.round(minutes / 60)} hours`;
}
/** @param {number} seconds */
export const about = (seconds) => (seconds > LONG ? span(seconds) : `about ${span(seconds)}`);
/** The same where there is little room. @param {number} seconds */
export const aboutShort = (seconds) => about(seconds).replace("minutes", "min");
/** @param {number} ms */
export const clock = (ms) => new Date(ms).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }).replace(/\s/g, "\u00a0");
