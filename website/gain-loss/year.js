// @ts-check
// A year as one land: every day a hill and a pit at its date, run together into one skyline. Its highest hill, its deepest pit, the day shown and the last four weeks stand out.
import { monthName } from "/modules/bitview-charts/dates.js";
import { DAY, yearOf } from "/gain-loss/data.js";
import { share } from "/gain-loss/marks.js";
import { peak, reach, rise } from "/gain-loss/marks.js";
import { PAST, SIDES, dollars, near } from "/gain-loss/words.js";
/** @typedef {import("/gain-loss/data.js").Day} Day */

/** A day is 1 px wide on a phone, so hills here are far steeper than elsewhere, or a large one hides the weeks beside it; their areas are the amounts all the same. */ const STEEP = 6;
/** Free above the highest hill and under the deepest pit, for their words. */ const FLAG = 58, /** Beside those words, as the styles have it. */ PAD = 8;
/** Under it all, the months. */ const NAMES = 34, /** "May", the widest. */ NAME = 27.5;

/** @param {Day[]} days the year's days that are over @param {number} width @param {Day} shown @param {number} lately from this moment on, days stand in full color */
export function theLand(days, width, shown, lately) {
  const year = yearOf(days[0]), from = Date.UTC(year, 0), long = (Date.UTC(year + 1, 0) - from) / DAY, high = Math.min(320, Math.max(200, width * 0.5));
  const most = (/** @type {number} */ side) => days.reduce((a, b) => (share(b, SIDES[side]) > share(a, SIDES[side]) ? b : a)), tops = [most(0), most(1)], [up, down] = tops.map((d, side) => rise(d, 1)[side] * STEEP);
  const unit = Math.min(high / (up + down), (width * 0.16 * STEEP) / Math.max(...tops.map((d, side) => reach(d, 1)[side])));
  /** Both ends give way until the widest mark near them stays on the screen. */
  const half = (/** @type {Day} */ d) => Math.max(...reach(d, unit)) / STEEP, nth = (/** @type {number} */ t) => (t - from) / DAY + 0.5, step = width / long;
  const left = Math.max(0, ...days.map((d) => half(d) - nth(d.time) * step)), right = Math.max(0, ...days.map((d) => half(d) - (long - nth(d.time)) * step));
  const x = (/** @type {number} */ n) => left + (n / long) * (width - left - right), y = Math.ceil(FLAG + up * unit), bottom = Math.ceil(y + down * unit), at = (/** @type {Day} */ d) => peak(d, unit, x(nth(d.time)), y, STEEP);
  const alone = (/** @type {number} */ side) => ({ ...tops[side], [SIDES[1 - side]]: 0 });
  const land = `<g class="calm">${days.filter((d) => d.time < lately).map(at).join("")}</g>${days.filter((d) => d.time >= lately).map(at).join("")}${at(alone(0))}${at(alone(1))}${yearOf(shown) === year && !shown.block ? at(shown) : ""}`;
  const here = yearOf(shown) === year ? `<circle class="here" cx="${Math.min(width - 4, Math.max(4, x(nth(shown.time)))).toFixed(1)}" cy="${y}" r="4"/>` : "";
  /** Where twelve names don't fit, every second one. */ const every = (width - left - right) / 12 < NAME ? 2 : 1;
  const months = Array.from({ length: 12 }, (_, m) => { const at = Date.UTC(year, m), start = x((at - from) / DAY), end = x((Date.UTC(year, m + 1) - from) / DAY), some = days.some((d) => new Date(d.time).getUTCMonth() === m); return `<button class="name" data-month="${at}" ${some ? "" : "disabled"} aria-label="${monthName(at, true)} ${year}" style="left:${start.toFixed(1)}px;width:${(end - start).toFixed(1)}px"><span>${m % every ? "" : monthName(at)}</span></button>`; }).join("");
  /** Its middle over the mark, its words moved in where they would cross an edge, however large the letters are. */ const over = (/** @type {number} */ at) => `left:${at.toFixed(1)}px;translate:clamp(${(-at - PAD).toFixed(1)}px, -50%, ${(width - at + PAD).toFixed(1)}px - 100%)`;
  const flags = tops.map((d, side) => (d[SIDES[side]] ? `<button class="flag ${SIDES[side]}" data-day="${d.time}" style="${over(x(nth(d.time)))};${side ? `top:${bottom}px` : `top:${y - Math.ceil(up * unit) - FLAG + 8}px`}"><b>${dollars(d[SIDES[side]])} ${PAST[SIDES[side]]}</b><br />${near(d.time)}</button>` : "")).join("");
  return `<div class="land"><div class="terrace stretch" style="--line:${y}px"><div style="height:${bottom + FLAG + NAMES}px"><svg width="${width}" height="${bottom}" aria-hidden="true">${land}${here}</svg>${months}${flags}</div></div></div>`;
}
