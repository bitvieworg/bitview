// @ts-check
// A year opened: its months at a thumb's size and the days of the one chosen.
import { dated, monthName, monthYear } from "/modules/bitview-charts/dates.js";
import { monthOf, together, yearOf } from "/gain-loss/data.js";
import { pair, reach, rise } from "/gain-loss/marks.js";
/** @typedef {import("/gain-loss/data.js").Day} Day @typedef {{ time: number, gain: number, loss: number, worth: number, days: Day[], whole: Day[] }} Month  whole: those of its days that are over */
/** Where a small pair stands on the screen: its middle on the ground, and its unit, in CSS pixels. @typedef {{ x: number, y: number, unit: number, steep?: number }} Spot */

/** A place in the grid: its ground lies half way down its 100. */ const WIDE = 140;
/** The largest unit at which each pair stays in its own place. @param {import("/gain-loss/marks.js").Amounts[]} some */
const fits = (some) => 1 / Math.max(...some.flatMap((d) => { const [hill, pit] = reach(d, 1); return [(hill + pit) / (WIDE / 2 - 4), ...rise(d, 1).map((high) => high / 48)]; }));
const mark = (/** @type {import("/gain-loss/marks.js").Amounts} */ of, /** @type {number} */ unit) => `<svg viewBox="${-WIDE / 2} -50 ${WIDE} 100" aria-hidden="true">${pair(of, unit, 0, 0)}</svg>`;
const monthAt = (/** @type {number} */ t) => new Date(t).getUTCMonth();

/** @param {HTMLDialogElement} sheet the year opened @param {() => void} every leads to all years @param {() => Day[]} days the last one is the last 24 hours @param {() => Day} shown the day the page shows
 * @param {(day: { gain: number, loss: number }) => string} amounts what a day, or days put together, gained and lost, in words @param {(time: number, from?: Spot) => void} pick `from`: where a finger found the day */
export function calendar(sheet, every, days, shown, amounts, pick) {
  const [year, months, title, sum, rest] = /** @type {HTMLElement[]} */ ([".every span", ".months", "h3", ".sum", ".days"].map((q) => sheet.querySelector(q)));
  const [before, after] = /** @type {HTMLButtonElement[]} */ ([...sheet.querySelectorAll(".step")]);
  /** @type {Month[]} */ let all = [];
  /** The month opened, as its place in `all`, and its days' unit. */ let at = 0, small = 1, beside = false;
  const over = (/** @type {Month} */ m) => m !== all[all.length - 1];
  const named = (/** @type {Month} */ m) => `${monthYear(m.time, true)}${over(m) ? "" : " so far"}`;

  /** Read anew each time the sheet opens. A month adds up the days that are over; the last 24 hours reach into yesterday. */
  function gather() {
    const live = days()[days().length - 1];
    all = [...Map.groupBy(days(), (d) => monthOf(d.time))].map(([time, some]) => { const whole = some.filter((d) => d !== live); return { time, days: some, whole, ...together(whole) }; });
  }

  /** @param {number} next a month's place in `all` */
  function turn(next) {
    at = Math.min(Math.max(next, 0), all.length - 1);
    const m = all[at], y = yearOf(m), own = all.filter((o) => yearOf(o) === y), unit = fits(own);
    year.textContent = String(y); before.disabled = own[0] === all[0]; after.disabled = own[own.length - 1] === all[all.length - 1];
    months.innerHTML = Array.from({ length: 12 }, (_, i) => { const o = own.find((o) => monthAt(o.time) === i); return o ? `<button data-month="${o.time}" tabindex="${o === m ? 0 : -1}" aria-label="${named(o)}" aria-pressed="${o === m}">${mark(o, unit)}<span>${monthName(o.time)}</span></button>` : "<i></i>"; }).join("");
    title.textContent = named(m); sum.textContent = m.whole.length ? amounts(m) : "Its first day isn’t over yet.";
    small = fits(m.days);
    rest.innerHTML = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map((w) => `<span>${w}</span>`).join("") + "<i></i>".repeat((new Date(m.days[0].time).getUTCDay() + 6) % 7) + m.days.map((d) => `<button data-time="${d.time}" aria-label="${dated(d.time)}: ${amounts(d)}" aria-current="${d.time === shown().time ? "date" : "false"}">${mark(d, small)}<span>${new Date(d.time).getUTCDate()}</span></button>`).join("") + "<i></i>".repeat((7 - new Date(m.days[m.days.length - 1].time).getUTCDay()) % 7);
  }
  /** Opens the year of a time, or of the day shown, at that month. */
  const open = (time = shown().time) => { gather(); turn(all.findIndex((m) => m.time === monthOf(time))); beside = false; sheet.showModal(); };

  /** @type {HTMLElement} */ (sheet.querySelector(".every")).addEventListener("click", () => { sheet.close(); every(); });
  before.addEventListener("click", () => turn(at - 12)); after.addEventListener("click", () => turn(at + 12));
  /** A press beside the sheet closes it, when the finger went down there too: after a slide, Safari on an iPhone adds a click outside everything, which closed a popover by itself. */
  sheet.addEventListener("pointerdown", (e) => { const { left, right, top } = sheet.getBoundingClientRect(); beside = e.clientX < left || e.clientX > right || e.clientY < top; });
  sheet.addEventListener("click", (e) => { if (beside || /** @type {HTMLElement} */ (e.target).closest(".close")) sheet.close(); });
  months.addEventListener("click", (e) => { const b = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest("[data-month]")); if (b) turn(all.findIndex((m) => m.time === Number(b.dataset.month))); });
  /** One stop for the Tab key, the arrows go from month to month; the line below is half a year on. */
  months.addEventListener("keydown", (e) => {
    const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -6, ArrowDown: 6 }[e.key];
    if (!step) return;
    e.preventDefault(); e.stopPropagation(); turn(at + step);
    /** @type {HTMLElement} */ (months.querySelector(`[data-month="${all[at].time}"]`)).focus();
  });
  rest.addEventListener("click", (e) => {
    const b = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest("[data-time]"));
    if (!b) return;
    const r = /** @type {Element} */ (b.querySelector("svg")).getBoundingClientRect(), scale = Math.min(r.width / WIDE, r.height / 100);
    sheet.close(); pick(Number(b.dataset.time), e.detail ? { x: r.left + r.width / 2, y: r.top + r.height / 2, unit: small * scale } : undefined);
  });
  return open;
}
