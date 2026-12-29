// @ts-check
import { STATES, EPOCH, DAY, cellWords, dateOf, percents } from "/pendulum/market.js";
import { monthDay, monthName } from "/modules/bitview-charts/dates.js";
/** @typedef {import("./market.js").Days} Days */
/** Half a year in weeks, Monday first: its days run from `from` up to `to`. @typedef {{ from: number, to: number, monday: number, weeks: number }} Half */
/** `first` and `last`: its days with a mood. @typedef {{ year: number, first: number, last: number, halves: Half[] }} Year */

/** Best to worst: the moods by their days' average index. */
const ORDER = [0, 3, 1, 6, 4, 2, 5, 7, 8];
const colorOf = (/** @type {number} */ mood) => `var(--s-${STATES[mood].id})`;
const yearAt = (/** @type {number} */ day) => dateOf(day).getUTCFullYear();
const dayOf = (/** @type {number} */ year, /** @type {number} */ month) => (Date.UTC(year, month, 1) - EPOCH) / DAY;

/** Until the days are read (null), a year is all empty squares and names without numbers, in the room it will take. @returns {Year} */
function yearOf(/** @type {Days | null} */ d, /** @type {number} */ year) {
  const halves = [0, 6].map((month) => {
    // (Day 0, 1 January 2009, was a Thursday.)
    const from = dayOf(year, month), to = dayOf(year, month + 6), monday = from - ((from + 3) % 7);
    return { from, to, monday, weeks: Math.ceil((to - monday) / 7) };
  });
  return { year, first: Math.max(d?.first ?? Infinity, halves[0].from), last: Math.min(d?.last ?? -Infinity, halves[1].to - 1), halves };
}
/** The column and row of a day in its half. */
const placeOf = (/** @type {Half} */ { monday }, /** @type {number} */ day) => [Math.floor((day - monday) / 7), (day - monday) % 7];

/** A path a mood, and one for the days without; each month's name over the week of its first day. */
function halfMarkup(/** @type {Days | null} */ d, /** @type {Year} */ { first, last }, /** @type {Half} */ half) {
  const { from, to, monday, weeks } = half, paths = [...STATES, null].map(() => "");
  let months = "";
  for (let day = from; day < to; day++) {
    const [x, y] = placeOf(half, day);
    paths[d && day >= first && day <= last ? d.state[day] : STATES.length] += `M${x + 0.14} ${y + 0.14}h.72v.72h-.72z`;
    if (dateOf(day).getUTCDate() === 1) months += `<span style="--x: ${x}">${monthName(dateOf(day))}</span>`;
  }
  const squares = paths.map((path, i) => path && `<path style="--c: ${i < STATES.length ? colorOf(i) : "var(--none)"}" d="${path}"/>`).join("");
  return `<div style="--weeks: ${weeks}; --lap: ${from === monday ? 0 : 1}"><p>${months}</p><svg viewBox="0 0 ${weeks} 7" aria-hidden="true">${squares}<rect class="here" style="display: none" width=".96" height=".96" rx=".14"/></svg></div>`;
}
function daysMarkup(/** @type {Days | null} */ d, /** @type {Year} */ y) {
  const met = new Set(d?.state.subarray(y.first, y.last + 1));
  return `<div class="halves" style="--all: ${Math.max(53, Math.ceil((y.halves[1].to - y.halves[0].monday) / 7))}">${y.halves.map((half) => halfMarkup(d, y, half)).join("")}</div>
    <ul class="key">${ORDER.filter((i) => met.has(i)).map((i) => `<li style="--c: ${colorOf(i)}">${STATES[i].name}</li>`).join("")}</ul>`;
}
/** All years' shares are the compass's own, on the last day. */
function sharesMarkup(/** @type {Days | null} */ d, /** @type {Year} */ { year, first, last }) {
  const counts = STATES.map(() => 0);
  if (d) for (let day = first; day <= last; day++) counts[d.state[day]]++;
  const own = d && percents(counts.map((n) => ({ share: n / (last - first + 1) }))), usual = d && cellWords(d).shares;
  const bar = (/** @type {string} */ name, /** @type {number | undefined} */ n, some = false) => `<i class="${name}" style="--n: ${n ?? 0}"><b>${n === undefined ? "" : `${some && !n ? "&lt;1" : n}<small>%</small>`}</b></i>`;
  return `<ul class="key"><li class="own">${year}</li><li class="usual">All years</li><li>% of days</li></ul>
    <ul class="bars" style="--top: ${Math.max(1, ...(own ?? []), ...(usual ?? []))}">${ORDER.map((i) => `<li style="--c: ${colorOf(i)}"><span>${STATES[i].name}</span>${bar("own", own?.[i], counts[i] > 0)}${bar("usual", usual?.[i])}</li>`).join("")}</ul>
    <p class="since">${d ? `All years: since ${yearAt(d.first)}, with recent days counting more.` : "&nbsp;"}</p>`;
}

/**
 * A year's days and its moods' shares, in `root`: `pick` makes a day the page's (`say` false while a key repeats), `pause` stops
 * its play, `say` speaks a year turned to.
 * @param {HTMLElement} root @param {{ pick: (day: number, say?: boolean) => void, pause: () => void, say: (words: string) => void }} page
 * @returns {(d: Days, day: number) => void} tells it the page's days and the day shown
 */
export function showYears(root, { pick, pause, say }) {
  const at = (/** @type {string} */ part) => /** @type {HTMLElement} */ (root.querySelector(part));
  const calendar = at(".days"), shares = at(".shares"), read = at(".read"), choice = /** @type {HTMLSelectElement} */ (at("select"));
  const turns = /** @type {NodeListOf<HTMLButtonElement>} */ (root.querySelectorAll("[data-turn]"));
  /** @type {Days | null} */
  let d = null;
  /** @type {Year} */
  let shown;
  let day = -1, marked = -1;

  /** The page's day, or the last one of a year that doesn't have it. */
  const resting = () => (day >= shown.first && day <= shown.last ? day : shown.last);
  function mark(/** @type {number} */ next) {
    if (!d || next === marked) return;
    marked = next;
    const mood = d.state[marked];
    for (const [i, here] of /** @type {NodeListOf<SVGElement>} */ (calendar.querySelectorAll(".here")).entries()) {
      const half = shown.halves[i], [x, y] = placeOf(half, marked), within = marked >= half.from && marked < half.to;
      here.style.display = within ? "" : "none";
      if (within) here.style.translate = `${x + 0.02}px ${y + 0.02}px`;
    }
    read.innerHTML = `${monthDay(dateOf(marked))}<b style="color: ${colorOf(mood)}">${STATES[mood].name}</b>`;
  }
  function open(/** @type {number} */ year) {
    shown = yearOf(d, year);
    choice.value = String(year);
    for (const turn of turns) turn.ariaDisabled = String(!choice.querySelector(`[value="${year + Number(turn.dataset.turn)}"]`));
    calendar.innerHTML = daysMarkup(d, shown);
    shares.innerHTML = sharesMarkup(d, shown);
    marked = -1;
    mark(resting());
  }

  /** By hand: a play under way would turn it back at its next day. */
  const turnTo = (/** @type {number} */ year) => (pause(), open(year));
  choice.addEventListener("change", () => turnTo(Number(choice.value)));
  // (Not `disabled`, which would drop the focus of whoever turns to the last one.)
  for (const turn of turns) turn.addEventListener("click", () => {
    if (turn.ariaDisabled === "true") return;
    turnTo(shown.year + Number(turn.dataset.turn));
    say(String(shown.year));
  });

  /** The day under a finger or the mouse, if it has a mood. */
  function dayUnder(/** @type {PointerEvent} */ e) {
    for (const [i, svg] of calendar.querySelectorAll("svg").entries()) {
      const { from, to, monday, weeks } = shown.halves[i], box = svg.getBoundingClientRect(), cell = box.height / 7;
      const x = Math.floor((e.clientX - box.left) / cell), y = Math.floor((e.clientY - box.top) / cell), under = monday + x * 7 + y;
      if (x >= 0 && x < weeks && y >= 0 && y < 7 && under >= Math.max(from, shown.first) && under < to && under <= shown.last) return under;
    }
    return null;
  }
  for (const type of ["pointerdown", "pointermove"]) calendar.addEventListener(type, (e) => mark(dayUnder(/** @type {PointerEvent} */ (e)) ?? resting()));
  for (const type of ["pointerleave", "pointercancel"]) calendar.addEventListener(type, () => mark(resting()));
  calendar.addEventListener("pointerup", (e) => {
    const under = e.button ? null : dayUnder(e);
    if (under !== null) pick(under);
  });
  const stepOf = (/** @type {KeyboardEvent} */ e) => (e.metaKey || e.ctrlKey || e.altKey ? undefined : { ArrowUp: -1, ArrowDown: 1, ArrowLeft: -7, ArrowRight: 7 }[e.key]);
  calendar.addEventListener("keydown", (e) => {
    const step = stepOf(e);
    if (!step || !d) return;
    e.preventDefault();
    pick(Math.max(d.first, Math.min(d.last, resting() + step)), !e.repeat);
  });
  calendar.addEventListener("keyup", (e) => {
    if (d && stepOf(e)) pick(day);
  });

  let offered = "";
  /** (Written only for a new year: at each block, an open list would close.) */
  function offer(/** @type {number} */ from, /** @type {number} */ to) {
    const years = Array.from({ length: to - from + 1 }, (_, i) => `<option value="${to - i}">${to - i}</option>`).join("");
    if (years !== offered) choice.innerHTML = offered = years;
  }
  const now = new Date().getUTCFullYear();
  offer(now, now);
  open(now);

  return (days, today) => {
    if (days === d && today === day) return;
    // New days, as each block brings, leave the reader the year they turned to.
    const anew = days !== d, turned = anew && d && shown.year !== yearAt(day);
    (d = days), (day = today);
    const year = turned ? Math.max(yearAt(d.first), shown.year) : yearAt(day);
    if (anew) offer(yearAt(d.first), yearAt(d.last));
    if (anew || year !== shown.year) open(year);
    else mark(day);
  };
}
