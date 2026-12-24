// @ts-check
// One bitcoin of the visitor's own: what it would gain or lose, sent now. The day they pick stays on their device.
import { iso } from "/gain-loss/data.js";
import { terraces } from "/gain-loss/marks.js";
import { PAST, date, dollars, each } from "/gain-loss/words.js";
/** @typedef {import("/gain-loss/data.js").Day} Day */

/** Bitcoins sent now, each by the day it was last sent. @param {Day[]} some @param {Day} now @param {number} width */
export const sentNow = (some, now, width) => terraces(some.map((d) => {
  const change = now.price - d.price, side = change < 0 ? "loss" : "gain";
  return { amounts: { gain: Math.max(0, change), loss: Math.max(0, -change), worth: now.price }, name: `Last sent ${date(d.time)},<br />at ${each(d.price)}:`, more: `<b class="${side}">${each(Math.abs(change))} ${PAST[side]}</b>` };
}), { width, cols: [some.length], high: 190 }).html;

/** The same calendar day some years before. @param {number} t @param {number} years */
const before = (t, years) => { const d = new Date(t); return Date.UTC(d.getUTCFullYear() - years, d.getUTCMonth(), d.getUTCDate()); };
/** Two bitcoins of the past eight years: the latest that was worth more then than now, and the one worth less whose gain is closest to that loss; at a record price only the second. @param {Day[]} days */
export function example(days) {
  const now = days[days.length - 1], then = [1, 2, 3, 4, 5, 6, 7, 8].flatMap((years) => days.find((d) => d.time === before(now.time, years)) ?? []), change = (/** @type {Day} */ d) => now.price - d.price;
  const lost = then.find((d) => change(d) < 0), off = (/** @type {Day} */ d) => Math.abs(change(d) + (lost ? change(lost) : 0)), gained = then.filter((d) => change(d) > 0).toSorted((a, b) => off(a) - off(b))[0];
  return [gained, lost].filter((d) => d !== undefined);
}

/** @param {HTMLElement} box @param {() => Day[]} days @param {() => number} across */
export function yours(box, days, across) {
  const field = /** @type {HTMLInputElement} */ (box.querySelector("input")), picture = /** @type {HTMLElement} */ (box.querySelector(".picture"));
  const draw = () => {
    const all = days(), now = all[all.length - 1], over = all.slice(0, -1);
    /** Ten years ago to begin with; a field emptied later stays empty. */ if (!picture.innerHTML && !field.value) field.value = iso(before(now.time, 10));
    const day = over.find((d) => iso(d.time) === field.value);
    /** @type {HTMLElement} */ (box.querySelector(".said b")).textContent = dollars(now.price);
    field.min = iso(over[0].time); field.max = iso(over[over.length - 1].time);
    picture.innerHTML = day ? sentNow([day], now, across()) : `<p>Pick a day from ${date(over[0].time)}, the first with a price, to ${date(over[over.length - 1].time)}.</p>`;
  };
  field.addEventListener("input", draw);
  return draw;
}
