// @ts-check
/** How a value is written, whole and short, by the type the server gives it, and what a whole life says about today. */
import { dated, monthName, timed } from "/modules/bitview-charts/dates.js";

const small = new Intl.NumberFormat("en-US", { maximumSignificantDigits: 3 });
/** (A multiple says something by which side of 1 it is on: 1.002, never 1.) */
const fine = new Intl.NumberFormat("en-US", { maximumFractionDigits: 3 });
const digits = (/** @type {string} */ type, /** @type {number} */ v) => (type === "Multiple" && v < 10 ? fine : small).format(v);
const whole = new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 });

/** 57170679 → "57.2 million" @param {number} v @param {{ format(v: number): string }} [round] */
function short(v, round = small) {
  const a = Math.abs(v);
  for (const [size, word] of /** @type {const} */ ([[1e12, "trillion"], [1e9, "billion"], [1e6, "million"]]))
    if (a >= size * 0.9995) return `${round.format(v / size)} ${word}`;
  return a >= 1000 ? whole.format(v) : round.format(v);
}

/** What stands before and after a value of each type. A type not here is written plain. @type {Record<string, [string, string]>} */
const AROUND = {
  Dollars: ["$", ""], OHLCDollars: ["$", ""], Bitcoin: ["", " BTC"], Sats: ["", " sats"], SatsFract: ["", " sats"], Percent: ["", "%"], FeeRate: ["", " sat/vB"], VSize: ["", " vB"], CoinDays: ["", " coin days"], Days: ["", " days"], Multiple: ["", "×"],
  Bytes: ["", " bytes"], BytesFract: ["", " bytes"], Weight: ["", " WU"], WeightFract: ["", " WU"], PerSecond: ["", " a second"], PerDay: ["", " a day"], HashPrice: ["$", " per PH/s"], HashValue: ["", " sats per PH/s"], Work: ["", " hashes"],
};
/** Types counted in something larger than what the server counts in. @type {Record<string, [number, string]>} */
const IN = { Share: [0.01, "%"], Hashrate: [1e18, " EH/s"], Seconds: [60, " minutes"], SecondsFract: [60, " minutes"] };
/** 7.8e25 → "7.8 × 10²⁵" @param {number} v @param {{ format(v: number): string }} [round] */
const power = (v, round = small) => { const e = Math.floor(Math.log10(v)); return `${round.format(v / 10 ** e)} × 10${[...String(e)].map((d) => "⁰¹²³⁴⁵⁶⁷⁸⁹"[+d]).join("")}`; };

const two = new Intl.NumberFormat("en-US", { maximumSignificantDigits: 2 });
/** A fee in dollars, in cents under a dollar: "1.2 cents". @param {number} v */
const fee = (v) => (v && v < 0.0005 ? "under 0.1 cents" : v < 0.995 ? single(`${two.format(v * 100)} cents`) : v < 1000 ? `$${v.toFixed(2)}` : `$${short(v)}`);

/** @param {string} type @param {any} v @param {{ format(v: number): string }} [round] how its digits are cut, by its type where not said */
export function write(type, v, round) {
  if (v == null) return "No value";
  if (type === "FeeDollars") return fee(v);
  if (typeof v === "boolean") return v ? "Yes" : "No";
  if (type === "Flag") return v ? "Yes" : "No";
  if (type === "Timestamp") return timed(v * 1000);
  if (Array.isArray(v)) return write(type, v.at(-1));
  if (typeof v === "object") return Object.values(v).join(":");
  // (A pool's tag holds whatever its miner wrote, unprintable signs included.)
  if (typeof v === "string") return v.replace(/[\p{C}\uFFFD]+/gu, " ").trim() || "Nothing readable";
  const [unit, many] = IN[type] ?? [1, ""], [before, after] = many ? ["", many] : AROUND[type] ?? ["", ""];
  const size = Math.abs(v) / unit, text = size >= 1e15 ? power(size, round) : size && size < 0.001 ? "under 0.001" : size < 1000 ? round?.format(size) ?? digits(type, size) : short(size, round);
  return `${v < 0 ? "−" : ""}${before}${text}${after}`;
}

const START = Date.UTC(2009, 0, 1), DAY = 864e5;
/** The place in a line of the day a moment is in. @param {number} ms */
export const dayOf = (ms) => Math.floor((ms - START) / DAY);
/** The moment a place's day begins. @param {number} i */
export const momentOf = (i) => START + i * DAY;
/** Its date: "April 20, 2024". @param {number} i */
export const dateOf = (i) => dated(momentOf(i), true);
/** The same, short: "Apr 20, 2024". @param {number} i */
export const shortDate = (i) => dated(momentOf(i));

/** The dates under a hill: the first of January of evenly chosen years up to this one, or of every so many months where there are few; with their place in percent.
 * @param {number} start @param {number} days @param {number} width in pixels @returns {[string, number][]} */
export function datesOf(start, days, width) {
  const from = new Date(momentOf(start)), to = new Date(momentOf(start + days - 1)), long = days > 800, room = Math.min(9, Math.floor(width / 76));
  const months = (/** @type {Date} */ d) => d.getUTCFullYear() * 12 + d.getUTCMonth(), many = long ? to.getUTCFullYear() - from.getUTCFullYear() : months(to) - months(from), step = Math.ceil((many + 1) / Math.min(room, long ? 9 : 5)) || 1;
  const all = /** @type {[string, number][]} */ ([]);
  for (let k = 0; k <= many; k += step) {
    const at = long ? Date.UTC(to.getUTCFullYear() - k, 0, 1) : Date.UTC(to.getUTCFullYear(), to.getUTCMonth() - k, 1), place = (((at - START) / DAY - start) / (days - 1 || 1)) * 100;
    if (place * width < 1900 || (100 - place) * width < 1900) continue; // (No room for the whole of it at its own place.)
    if (!all.length || ((all[0][1] - place) / 100) * width > 56) all.unshift([long ? String(new Date(at).getUTCFullYear()) : monthName(at), place]);
  }
  return all;
}

/** Where a line begins: the first day with something to show, or its start when there never was. @param {(number | null)[]} life */
export const begins = (life) => Math.max(0, life.findIndex((v) => v));

/** Whether a number is much or little: beside its last day stands its highest, by one rule for all.
 * @param {string} type @param {(number | null)[]} days a value a day @param {number} start the place of the first of them
 * @returns {{ high: number, says: string, near: boolean }} high: the place of the highest day, the first of several alike; near: the last day is as high, or nearly. Nothing is said of what is no amount */
export function standing(type, days, start) {
  const values = days.map(Number), now = values[values.length - 1], top = Math.max(...values), high = values.indexOf(top), near = now === top || (now > 0 && top / now < 1.05);
  return { high, near, says: /^(Timestamp|Flag|Height|PlanStep)$/.test(type) || top <= 0 ? "" : now === top ? "The highest yet." : near ? "Close to the record." : `The record is ${brief(type, top, now)}, set in ${dateOf(start + high).slice(-4)}.` };
}

/** Types a line writes shorter than the number's own page does: what it is divided by, and what stands after it. @type {Record<string, [number, string]>} */
const LINE = { Share: [0.01, "%"], Bitcoin: [1, " BTC"], Sats: [1, " sats"], SatsFract: [1, " sats"], Percent: [1, "%"], FeeRate: [1, " sat/vB"], Days: [1, " days"], Multiple: [1, "×"], VSize: [1, " vB"], Weight: [1, " WU"], WeightFract: [1, " WU"], HashValue: [1, " sats"], Hashrate: [1e18, " EH/s"], Seconds: [60, " min"], SecondsFract: [60, " min"] };
/** What stands before a value in a line. @param {string} type */
const sign = (type) => (/Dollars|^HashPrice$/.test(type) ? "$" : "");
/** "1 sat", not "1 sats". @param {string} said */
export const single = (said) => said.replace(/^1 (\w[\w ]*)s$/, "1 $1");
/** A value in a line: $951B, 20.1M BTC. @param {string} type @param {any} v @param {any} [beside] the value it is held against: where that one is written whole, so is this, up to a billion */
export function brief(type, v, beside = v) {
  if (v == null) return "none";
  if (type === "FeeDollars") return fee(v);
  if (type === "Timestamp") return dated(v * 1000);
  if (typeof v !== "number") return write(type, v);
  if (/^Bytes/.test(type)) { const [by, unit] = Math.abs(v) >= 1e9 ? [1e9, "GB"] : Math.abs(v) >= 1e6 ? [1e6, "MB"] : Math.abs(v) >= 1e3 ? [1e3, "KB"] : [1, "bytes"]; return `${small.format(v / by)} ${unit}`; }
  const [by, after] = LINE[type] ?? [1, ""], size = Math.abs(v) / by;
  if (size >= 1e15) return write(type, v);
  // (From a hundred thousand on, a value with its unit behind it is too wide for its place.)
  const cut = (/** @type {number} */ size) => /** @type {[number, string][]} */ ([[1e12, "T"], [1e9, "B"], [1e6, "M"], [after.length > 2 ? 1e5 : Infinity, "K"]]).find(([s]) => size >= s * 0.9995) ?? /** @type {const} */ ([1, ""]);
  const [step, letter] = cut(size < 1e9 && cut(Math.abs(beside) / by)[0] === 1 ? 1 : size);
  const text = step > 1 ? small.format(size / (letter === "K" ? 1e3 : step)) + letter : size && size < 0.001 ? "<0.001" : size >= 1000 ? whole.format(size) : digits(type, size);
  return single(`${v < 0 ? "−" : ""}${sign(type)}${text}${after}`);
}

/** Round values between the foot and the head of a chart, and how they are written beside it. @param {string} type @param {number} floor @param {number} top @returns {{ at: number, says: string }[]} at: how far up, in percent */
export function marks(type, floor, top) {
  if (type === "Flag") return [];
  const [by, after] = LINE[type] ?? [1, ""], rough = (top - floor) / by / 4.2, ten = 10 ** Math.floor(Math.log10(rough)), step = [1, 2, 2.5, 5, 10].map((n) => n * ten).find((s) => s >= rough);
  if (!step || !Number.isFinite(step)) return [];
  const from = Math.ceil(floor / by / step - 1e-9), count = Math.floor(top / by / step + 1e-9) - from + 1;
  return Array.from({ length: count }, (_, i) => { const v = (from + i) * step; return { at: ((v * by - floor) / (top - floor)) * 100, says: `${v < 0 ? "−" : ""}${sign(type)}${axis.format(Math.abs(v))}${after}` }; });
}
const axis = { format: (/** @type {number} */ v) => (v >= 1e15 ? power(v) : (v < 1e4 ? plainly : compact).format(v)) }, plainly = new Intl.NumberFormat("en-US", { maximumSignificantDigits: 4 }), compact = new Intl.NumberFormat("en-US", { notation: "compact", maximumSignificantDigits: 4 });

/** The spans a change is said over, the shortest first. @type {[days: number, say: string][]} */
const SPANS = [[1, "day"], [7, "week"], [30, "month"], [365, "year"]];
/** How a number differs from what it was: "up 2% in a day", "from $48,550". One rule for all: over the shortest span in which, this past year, it mostly changed by half a percent or more, so the price is held against yesterday, the difficulty against a month ago, all coins against a year ago.
 * A share goes up or down by points; an amount by percent; a small count, or what was or is nothing or below it, by how much. It is always the number's with its sign: a loss that shrinks goes up. Nothing is said of a date, or of days that only pass.
 * @param {string} type @param {(number | null)[]} days a value a day, the last of them the one that stands @param {any} now
 * @returns {{ says: string, from: string } | null} */
export function change(type, days, now) {
  const last = days.length - 1, at = (/** @type {number} */ i) => Number(days[i]), passes = type === "Days" && [0, 1, 2].every((k) => Math.round(Math.abs(at(last - k) - at(last - k - 1))) === 1);
  if (/^(Timestamp|Flag|Height|Boolean|PlanStep)$/.test(type) || passes || typeof now !== "number") return null;
  const lived = days.length - begins(days), fits = SPANS.filter(([span]) => lived > 2 * span);
  const mostly = (/** @type {number} */ span) => { const n = Math.min(365, lived - span); let moved = 0; for (let i = last; i > last - n; i--) if (at(i) !== at(i - span) && Math.abs(at(i) - at(i - span)) >= 0.005 * Math.max(Math.abs(at(i)), Math.abs(at(i - span)))) moved++; return 2 * moved >= n; };
  const [span, word] = fits.find(([span]) => mostly(span)) ?? fits.at(-1) ?? [0, ""], was = days[last - span];
  if (!span || typeof was !== "number") return null;
  const points = /^(Percent|Share)$/.test(type), few = /Count/.test(type) && Math.max(was, now) < 100;
  const by = points ? (now - was) / (type === "Share" ? 0.01 : 1) : was > 0 && now > 0 && !few ? (now / was - 1) * 100 : null, size = Math.abs(by ?? now - was);
  // (Points are said as finely as the share itself is written, three digits of it: 0.0538% to 0.0261% is down 0.0277 points.)
  const fine = points ? 10 ** Math.max(1, 2 - Math.floor(Math.log10(Math.max(Math.abs(was), Math.abs(now)) / (type === "Share" ? 0.01 : 1) || 1))) : 10;
  const much = by == null ? size : size < 9.95 ? Math.round(size * fine) / fine : Math.round(size);
  const said = by == null ? brief(type, size) : `${plainly.format(much)}${points ? (much === 1 ? " point" : " points") : "%"}`;
  return { says: `${!much ? "unchanged" : `${now < was ? "down" : "up"} ${said}`} in a ${word}`, from: much ? `from ${brief(type, was, now)}` : "" };
}
