// @ts-check
// What is said below the picture. Every sentence is worked out from the days as they stand: a new high, a year that ends, a first of January.
import { AT, BORN, YEAR } from "./cloth.js";
import { MEASURES, count, dayMonth, indexOf, isoOf, longDate, many, usd } from "./days.js";

/** @typedef {Awaited<ReturnType<typeof import("./days.js").loadDays>>} Days */
const WORDS = "no one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty".split(" ");
export const word = (/** @type {number} */ n) => WORDS[n] ?? count(n);
const NTH = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
const percent = (/** @type {number} */ x) => `${Math.abs(x) < 0.0995 ? +Math.abs(x * 100).toFixed(1) : count(Math.abs(x * 100))}%`;

// ---- The waits between two highest closes -----------------------------------------------------------------------------------
const LONG = 365;
/** Every wait of more than a year for a higher close, newest first, and the one under way however short: `to` is null while it lasts. */
export function waits(/** @type {Days} */ days) {
  const P = days.day.price_close,
    all = /** @type {{ from: number, to: number | null, end: number, days: number, low: number, fall: number }[]} */ ([]);
  for (let i = days.priced; i < days.n;) {
    let j = i + 1,
      low = i;
    while (j < days.n && days.peakDay[j] === i) (P[j] < P[low] && (low = j), j++);
    const over = j < days.n;
    if (over ? j - i > LONG : j - i > 1) all.unshift({ from: i, to: over ? j : null, end: over ? j : days.last, days: (over ? j : days.last) - i, low, fall: 1 - P[low] / P[i] });
    i = j;
  }
  return all;
}
/** How long ago the highest close was: true and as good in any year. How far under it the price is stands with the picture. */
export function waitsSay(/** @type {Days} */ days) {
  const ago = days.last - days.peakDay[days.last];
  return ago ? `It’s ${many(ago, "day")} since Bitcoin’s highest price.` : `Bitcoin is higher than any day has ended before, at ${usd(days.peak[days.last])}.`;
}
/** Over the picture of the wait under way: the highest close, its day, and now. */
export function waitsNow(/** @type {Days} */ days) {
  const i = days.peakDay[days.last],
    under = 1 - /** @type {number} */ (days.height(days.last));
  return i === days.last ? "" : `<b>${usd(days.peak[days.last])}</b> on ${longDate(i).replaceAll(" ", "\u00a0")}, now\u00a0${percent(under)}\u00a0less`;
}
/** Over the waits there were: how long the shortest and the longest of them took. */
export function waitsBefore(/** @type {ReturnType<typeof waits>} */ past) {
  const long = past.map((w) => w.days);
  return `Earlier long waits for a new high lasted ${count(Math.min(...long))} to ${many(Math.max(...long), "day")}.`;
}

// ---- The years ----------------------------------------------------------------------------------------------------------------
/** A year's days, its last one, and the day whose close is its first price: the year before's last, or the first there ever was. */
export function ends(/** @type {Days} */ days, /** @type {number} */ y) {
  const strip = AT[y].filter((i) => i >= BORN),
    last = strip[strip.length - 1],
    from = Math.max(strip[0] - 1, days.priced),
    P = days.day.price_close,
    priced = P[last] > 0;
  return { y, year: 2009 + y, strip, last, from, priced, rise: priced ? P[last] / P[from] - 1 : 0, done: isoOf(last).endsWith("12-31") && last !== days.today };
}
export const years = (/** @type {Days} */ days) => AT.map((_, y) => ends(days, y));
/** The four prices of a year, the one place they come from: the first screen, the stairs and an opened year all read them here. */
export async function prices(/** @type {Days} */ days, /** @type {number} */ y) {
  const { from, last } = ends(days, y),
    [low, high] = await days.range(y);
  return { first: days.day.price_close[from], low, high, last: days.day.price_close[last] };
}
/** How many of the full years ended higher than they began: a year under way isn't counted, nor the first, which had no price until its August. */
export function yearsSay(/** @type {Days} */ days) {
  const full = years(days).filter((y) => y.priced && y.done && y.from > days.priced);
  return `Bitcoin ended ${full.filter((y) => y.rise > 0).length} of its ${full.length} full years higher than it began them.`;
}
/** The day that holds a measure's record among the finished ones: its highest, or its lowest when `sign` is -1. `days.whole()` must have read it. */
function holder(/** @type {Days} */ days, /** @type {string} */ id, sign = 1) {
  const v = days.day[id];
  let k = -1;
  for (let i = id === "move" ? days.priced + 1 : indexOf("2010-01-01"); i < days.today; i++) if (Number.isFinite(v[i]) && (k < 0 || sign * v[i] > sign * v[k])) k = i;
  return k;
}
/** What happened in each year, newest first: the landmarks, and the days that hold a record. */
export function happened(/** @type {Days} */ days) {
  const all = days.landmarks.map((l) => ({ i: l.i, text: l.text, source: l.outside ? l.link : "" }));
  if (days.ready())
    for (const m of MEASURES)
      for (const [sign, name] of /** @type {[number, string][]} */ ([[1, m.high], [-1, m.low]])) {
        if (m.id === "price_close" || (sign < 0 && m.id !== "move")) continue; // The highest close is a landmark; the lowest of the rest is only how small Bitcoin began.
        const k = holder(days, m.id, sign);
        all.push({ i: k, text: `${name}: ${m.unit(days.day[m.id][k])}.`, source: "" });
      }
  return Map.groupBy(all.sort((a, b) => b.i - a.i), (e) => YEAR[e.i]);
}

// ---- The days that stand out ------------------------------------------------------------------------------------------------------
/** Bitcoin's story, oldest first: the halvings and the days that still hold a record, with `what` they are and the thing itself, `text`; and the landmarks, `told` in a sentence. What fell on one day shares it. */
export async function standOut(/** @type {Days} */ days) {
  await days.whole();
  const D = days.day,
    of = (/** @type {string} */ id, sign = 1) => {
      const i = holder(days, id, sign);
      return { i, v: D[id][i] };
    },
    millions = (/** @type {number} */ n) => (n >= 1e6 ? `${count(n / 1e6)}\u00a0million` : count(n)),
    [price, rise, fall, moved, fees, tx] = [of("price_close"), of("move"), of("move", -1), of("transfer_volume"), of("fees"), of("tx_count")];
  const all = [
    ...days.halvings.map((h, k) => ({ i: days.dayOfHeight(h.height), what: `the ${NTH[k] ?? `${k + 1}th`} halving`, text: `From ${h.reward * 2}${k ? "" : " new bitcoin a block"} to ${h.reward}${k ? " a block" : ""}` })),
    { i: price.i, what: "the highest price at the end of a day", text: usd(price.v) },
    { i: rise.i, what: "the biggest rise in a day", text: `The price rose ${percent(rise.v)}` },
    { i: fall.i, what: "the biggest fall in a day", text: `The price fell ${percent(fall.v)}` },
    { i: moved.i, what: "the most bitcoin moved in a day", text: `${millions(moved.v)}, counting every move` },
    { i: fees.i, what: "the most paid in fees in a day", text: `${count(fees.v)} bitcoin` },
    { i: tx.i, what: "the most transactions in a day", text: count(tx.v) },
  ];
  const known = new Set(all.map((e) => e.i)),
    landmarks = days.landmarks.filter((l) => !(l.here && known.has(l.i)) && !days.halvings.some((h) => h.text === l.text)); // Said above already: a halving, a high or a low that is a record too.
  return [...Map.groupBy([...all, ...landmarks.map((l) => ({ i: l.i, told: l.text }))].sort((a, b) => a.i - b.i), (e) => e.i)].map(([i, same]) => {
    const join = (/** @type {"what" | "text" | "told"} */ k, by = ", ") => same.map((e) => /** @type {any} */ (e)[k]).filter(Boolean).join(by);
    return { i, what: join("what"), text: join("text"), told: join("told", " ") };
  });
}

// ---- One's own days ----------------------------------------------------------------------------------------------------------------
const KEY = "calendar.since";
/** The visitor's own date: kept in this browser, sent nowhere, never in the address. */
export const since = () => {
  try {
    const i = indexOf(localStorage.getItem(KEY) ?? "");
    return Number.isNaN(i) ? null : i;
  } catch {
    return null;
  }
};
export const keepSince = (/** @type {number} */ i) => {
  try {
    localStorage.setItem(KEY, isoOf(i));
  } catch {}
};
/** `now` beside `then`: how many times as much, or how much more or less. */
function beside(/** @type {number} */ then, /** @type {number} */ now) {
  const times = now / then,
    rise = times - 1;
  if (times >= 1.995) return `${times < 9.95 ? +times.toFixed(1) : count(+times.toPrecision(3))} times as\u00a0much.`;
  return Math.abs(rise) < 0.0005 ? "the same." : `${percent(rise)} ${rise < 0 ? "less" : "more"}.`;
}
/** From which day the picture runs, what a bitcoin cost then and costs now, and what that comes to. With no date, the question. */
export function mine(/** @type {Days} */ days, /** @type {number | null} */ own) {
  if (own === null) return { from: days.priced, say: "What did a bitcoin cost on a day you remember?", point: "" };
  const P = days.day.price_close,
    from = Math.max(BORN, Math.min(own, days.last)),
    now = usd(P[days.last]),
    on = `On\u00a0${longDate(own < BORN ? own : from)}`,
    today = `On\u00a0${longDate(days.last)}`; // Its date, never "now": the picture is kept and sent.
  if (own < BORN) return { from, say: `${on} there was no Bitcoin. ${today} one cost`, point: `${now}.` };
  if (!(P[from] > 0)) return { from, say: `${on} a\u00a0bitcoin had no price. ${today} it cost`, point: `${now}.` };
  if (from === days.last) return { from, say: `${on} a bitcoin costs`, point: `${now}.` };
  return { from, say: `${on} a\u00a0bitcoin cost ${usd(P[from])}. ${today} it cost ${now},`, point: beside(P[from], P[days.last]) };
}
export { count, dayMonth, longDate, many, usd };
