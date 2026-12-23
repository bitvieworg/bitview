// @ts-check
import { failed } from "/assets/read.js";
import { below } from "./below.js";
import { dark, gauge, heat } from "./colour.js";
import { BORN, places } from "./cloth.js";
import { HOME, link, show } from "./day.js";
import { indexOf, isoOf, loadDays, longDate, many, shortDate, usd } from "./days.js";
import { letter } from "./letters.js";
import { seenBy } from "./looks.js";
import { rowsOf } from "./rows.js";

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
/** @type {Awaited<ReturnType<typeof loadDays>>} */ let days;
let at = 0;
const TITLE = document.title;
/** Written into the page by home.mjs: an entry of the page's own, its place kept. @type {{ start: (url: string, top: number, o?: { replace?: boolean, state?: object }) => void, back: () => number | undefined }} */
const entryPlace = /** @type {any} */ (window).entryPlace;
/** @type {ReturnType<typeof rowsOf>[]} */ const cloths = [];
const shade = (/** @type {number} */ i) => {
  const h = days.height(i);
  return h === null ? null : heat(h);
};

// ---- The picked day, over the picture -----------------------------------------------------------------------------------
/** @type {ReturnType<typeof seenBy>} */ let seen;
const key = () => (/** @type {HTMLElement} */ ($("key").querySelector("i")).style.background = gauge());
function read(/** @type {number} */ i) {
  at = i;
  const go = /** @type {HTMLAnchorElement} */ ($("go")),
    [large, small] = seen.words(i);
  letter($("large"), large);
  $("small").innerHTML = small;
  $("what").textContent = `What happened ${i === days.today ? "today" : "that day"}`;
  go.href = link(i);
  $("now").hidden = OPEN.yes || i === days.last;
  // Its field holds the same day, so an iPhone has no empty field to write today in; a day picked in the field stays as it was typed.
  // Never as the field is pressed: Safari then drops the press.
  const input = /** @type {HTMLInputElement} */ ($("find"));
  if (dayIn(input) !== i) input.value = isoOf(i);
  for (const c of cloths) c.to(i);
}
const tell = (/** @type {number} */ i) => `${shortDate(i)}\n${days.day.price_close[i] > 0 ? usd(days.day.price_close[i]) : many(days.day.block_count[i] || 0, "block")}`;

/** A day picked on the picture is a step of its own, so Back leaves it as "‹ Today" does. Kept once a finger or a key is done,
 * not at each day it passes. */
function keep() {
  if (OPEN.yes) return;
  const held = history.state?.picked;
  if (at === days.last) return void (held !== undefined && history.replaceState({ ...history.state, picked: null }, "")); // Never a step back here: this may be the first page of the visit.
  if (held === undefined) entryPlace.start(location.pathname + location.search, scrollY, { state: { picked: at } });
  else history.replaceState({ ...history.state, picked: at }, "");
}

// ---- Between the picture and a day ----------------------------------------------------------------------------------------
/** The date the address opens: `?date=`, or today for `?view=day` alone; null is the picture. (`?date=…&view=year` opened a year, before 2027: the picture, with that day picked.) */
const opened = () => {
  const query = new URLSearchParams(location.search),
    view = query.get("view");
  return view === "year" ? null : (query.get("date") ?? (view === "day" ? "today" : null));
};
/** The day the address opens, or null. One still to come opens the last there is. */
const asked = () => {
  const date = opened();
  if (date === "today") return days.last;
  const i = date && /^\d{4}-\d\d-\d\d$/.test(date) ? indexOf(date) : NaN;
  return Number.isNaN(i) || isoOf(i) !== date ? null : Math.min(i, days.last);
};
const OPEN = { yes: false };
/** The view on screen, by its address's search. */
let shown = "";
/** What each view had at the top of the screen when it was last read: the row or the section, how far into it, and the page's width then. */
const reading = /** @type {Map<string, { row: Element, into: number, wide: number }>} */ (new Map());
/** The layout's width: `innerWidth` grows for a moment while a chart is still as wide as before a turn. */
const width = () => document.documentElement.clientWidth;
let wide = width(),
  put = -1;
/** How far down the screen a reader's row is looked for: under a day's bar and the year that stays in sight. */
const READ = 60;
/** Puts what was being read back at the top of the screen; `put` tells this scroll from the reader's own, so turning back finds the same row again. */
function putBack(/** @type {{ row: Element, into: number, wide: number }} */ was) {
  const r = was.row.getBoundingClientRect();
  scrollTo(0, Math.round(scrollY + r.top + was.into * r.height - READ));
  put = scrollY;
  was.wide = wide;
}
/** Done when all that is under the picture is there. */
let laid = Promise.resolve(),
  showing = laid;
/** What had the keyboard when a day was opened: it goes back there when the day closes. */
let left = /** @type {Element | null} */ ($("price"));
const focus = () => /** @type {HTMLElement | null} */ (OPEN.yes ? document.querySelector("#day h1") : left)?.focus({ preventScroll: true });
function render() {
  const i = asked();
  shown = location.search;
  OPEN.yes = i !== null;
  $("picture").hidden = OPEN.yes;
  $("day").hidden = !OPEN.yes;
  $("back").hidden = $("all").hidden = !OPEN.yes;
  if (i !== null) {
    const find = /** @type {HTMLInputElement} */ ($("back").querySelector("input"));
    find.value = "";
    pick(find); // Its label and button as they began.
    find.value = isoOf(i);
    showing = show(days, i);
    $("now").hidden = true; // An opened day has its own way out.
    if (i >= BORN) read(i);
  } else {
    showing = laid;
    document.title = TITLE;
    $("day").replaceChildren();
    read(history.state?.picked ?? days.last); // The picture as this step left it.
  }
  // The page is drawn once the view on screen is whole, so its place is held until then.
  const view = showing;
  view.then(() => view === showing && document.documentElement.removeAttribute("data-drawing"));
}
/** Changes the view; when the picture's own thread is on screen, that thread opens into the day, or the day closes into it. */
function change(/** @type {() => void} */ step, /** @type {HTMLElement | null} */ from = null, back = false) {
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches,
    fill = /** @type {HTMLElement | null} */ (document.querySelector("#day .fill"));
  if (!document.startViewTransition || still || (!from && !back)) return step();
  const cell = from ?? cloths[0].cell;
  cell.classList.add("flying");
  if (from) from.style.viewTransitionName = "day";
  else if (fill) fill.style.viewTransitionName = "day";
  const t = document.startViewTransition(() => {
    step();
    if (from) {
      from.style.viewTransitionName = "";
      const f = /** @type {HTMLElement | null} */ (document.querySelector("#day .fill"));
      if (f) f.style.viewTransitionName = "day";
    } else {
      const r = cell.getBoundingClientRect();
      if (r.bottom > 0 && r.top < innerHeight) cell.style.viewTransitionName = "day";
    }
  });
  t.ready.catch(() => {}); // Skipped by the next press: the view has changed all the same.
  t.finished.catch(() => {}).finally(() => {
    cell.style.viewTransitionName = "";
    cell.classList.remove("flying");
  });
}
/** From the picture a day is a step forward, so Back returns; from a day to another it takes its place, at `top`. */
function go(/** @type {string} */ to, /** @type {HTMLElement | null} */ from = null, top = 0) {
  const replace = OPEN.yes || !!history.state?.sheet; // A sheet's step becomes the day's.
  if (!replace) left = document.activeElement?.closest("a, [tabindex]") ?? null; // Never a date field: a phone would open its wheel.
  const step = () => {
    entryPlace.start(to, top, { replace, state: { from: OPEN.yes ? history.state?.from : "picture", sheet: false } });
    render();
    focus();
    scrollTo(0, top);
  };
  replace ? step() : change(step, from);
}
/** A step back is on its way: a second press on the way out would leave the page. */
let leaving = false;
function close() {
  if (leaving) return;
  if (history.state?.from === "picture") (leaving = true), history.back();
  else
    change(
      () => {
        entryPlace.start(HOME, 0);
        render();
        focus();
        scrollTo(0, 0);
      },
      null,
      true,
    );
}
addEventListener("popstate", () => {
  leaving = false;
  if (!days) return;
  // A step within one view: a day picked or left, a sheet closed.
  if (location.search === shown) return void (OPEN.yes || read(history.state?.picked ?? days.last));
    change(
      () => {
        render();
        focus();
        const was = reading.get(shown);
        // Turned or folded since: the place kept is a height at the old width, so the row that was being read says where it is now.
        if (was && was.wide !== wide && was.row.isConnected) {
          putBack(was);
          entryPlace.start(location.pathname + location.search, put, { replace: true });
          return void requestAnimationFrame(() => putBack(was)); // The entry's own place is put back in this frame, before this.
        }
        const top = entryPlace.back();
        if (top !== undefined) scrollTo(0, top);
      },
      null,
      OPEN.yes && asked() === null,
    );
});
addEventListener("click", (e) => {
  const a = /** @type {HTMLElement} */ (e.target).closest?.("a"),
    to = a?.getAttribute("href");
  if (!days || !a || !to || e.metaKey || e.ctrlKey || e.shiftKey) return;
  if (a.id === "all") (e.preventDefault(), close());
  else if (to.startsWith(`${HOME}?`)) (e.preventDefault(), go(to, a.id === "go" ? cloths[0].cell : null, a.closest(".near") ? scrollY : 0));
});
addEventListener("keydown", (e) => {
  if (!days || e.metaKey || e.ctrlKey || e.altKey || /** @type {HTMLElement} */ (e.target).closest("input, dialog")) return;
  if (e.key === "Escape") return OPEN.yes ? close() : (read(days.last), keep());
  if (!OPEN.yes) return;
  const id = e.key === "ArrowLeft" ? "prev" : e.key === "ArrowRight" ? "next" : "";
  const a = id && document.querySelector(`#day #${id}[href]`);
  if (a) (e.preventDefault(), go(a.getAttribute("href") ?? ""));
});
$("now").addEventListener("click", () => (read(days.last), keep(), scrollTo(0, 0)));
// A date field, wherever it is: a date picks a day, and the button after the field opens it, or Enter. No date opens by itself, since
// no browser tells when the choosing is over: an iPhone reports today as an empty field is tapped, then every year its wheel passes,
// an iPad says nothing at "Done", and a typed year goes through 0002, 0020 and 0201.
const field = (/** @type {Event} */ e) => (e.target instanceof HTMLInputElement && e.target.type === "date" ? e.target : null);
const buttonOf = (/** @type {HTMLInputElement} */ input) => /** @type {HTMLAnchorElement} */ (input.id === "find" ? $("go") : input.parentElement?.nextElementSibling);
/** The day in a field, one to come being the last there is; null while it holds no whole date, or a year half typed. */
const dayIn = (/** @type {HTMLInputElement} */ { value, validity }) => (value && !validity.rangeUnderflow ? Math.min(indexOf(value), days.last) : null);
/** Says the day a field holds: over the picture, or in the field's own label. */
function pick(/** @type {HTMLInputElement} */ input) {
  const i = dayIn(input),
    button = buttonOf(input);
  if (button === $("go")) return i === null || (read(i), keep());
  /** @type {Element} */ (input.previousElementSibling).textContent = i === null ? input.ariaLabel : shortDate(i);
  button.hidden = i === null;
  if (i === null) return;
  button.href = link(i);
  button.ariaLabel = `Open ${longDate(i)}`;
}
document.addEventListener("input", (e) => {
  const input = field(e);
  if (input) pick(input);
});
document.addEventListener("keydown", (e) => {
  const input = field(e);
  if (!input || e.key !== "Enter") return;
  e.preventDefault();
  if (dayIn(input) !== null && !buttonOf(input).hidden) buttonOf(input).click();
});
document.addEventListener("click", (e) => {
  try {
    field(e)?.showPicker();
  } catch {}
});

// ---- Below the picture ------------------------------------------------------------------------------------------------------
const under = () => below(days, (i) => go(link(i)));

addEventListener("touchstart", () => {}, { passive: true }); // Safari takes a button that appears under a slide (Today) for a hover and swallows the next tap, but not on a page that hears touches

// ---- Start --------------------------------------------------------------------------------------------------------------------
async function start() {
  days = await loadDays(opened() !== null);
  places(days.n);
  at = days.last;
  seen = seenBy(days);
  key();
  // The date fields waited for the days: until now no date could be answered.
  for (const input of /** @type {NodeListOf<HTMLInputElement>} */ (document.querySelectorAll("input[type=date]"))) ((input.min = "1900-01-01"), (input.max = isoOf(days.last)), (input.disabled = false));
  cloths.push(
    rowsOf($("price"), {
      look: seen.look,
      days,
      colour: shade,
      read,
      done: keep,
      open: (i, from) => go(link(i), from),
      tell,
      label: "Every day of Bitcoin",
    }),
  );
  // An old `?date=…&view=year` address: that day, picked on the picture.
  const query = new URLSearchParams(location.search),
    was = query.get("view") === "year" ? indexOf(query.get("date") ?? "") : NaN;
  if (was >= BORN && was < days.last) history.replaceState({ ...history.state, picked: was }, "");
  // The first screen is drawn before the rest is made.
  laid = new Promise((done) => requestAnimationFrame(() => setTimeout(() => done(under()), 0)));
  render();
}
// Seen again: the last price is read anew, or the whole page when a day has ended or begun since.
document.addEventListener("visibilitychange", async () => {
  if (document.hidden || !days) return;
  if (await days.again()) {
    for (const c of cloths) c.draw();
    return (under(), read(at));
  }
  location.reload(); // (The picked day is in the entry's state.)
});
dark.addEventListener("change", () => {
  if (!days) return;
  key();
  for (const c of cloths) c.draw();
  read(at);
  under();
  if (OPEN.yes) render();
});
// A turn, a fold or a new window width keeps what was being read at the top of the screen.
addEventListener(
  "scroll",
  () => {
    if (scrollY === put || width() !== wide || location.search !== shown) return;
    put = -1;
    const row = document.elementFromPoint(wide * 0.7, READ)?.closest("li, figure, main > section");
    if (!row) return;
    const r = row.getBoundingClientRect();
    reading.set(shown, { row, into: (READ - r.top) / r.height, wide });
  },
  { passive: true },
);
addEventListener("resize", () => {
  if (width() === wide) return;
  wide = width();
  const was = reading.get(shown);
  // (A reader at the top stays there. Safari can set 0 itself as a phone turns back upright: `put` still holds our own scroll then.)
  if (!was || (!scrollY && put < 0)) return;
  putBack(was);
  requestAnimationFrame(() => setTimeout(() => scrollY === put && putBack(was), 0)); // Again once the charts are drawn at their new size, unless the reader has moved.
});
start().catch((e) => {
  $("small").textContent = "Could not be read";
  $("price").replaceChildren(...failed(e, () => location.reload(), "act"));
  document.documentElement.setAttribute("data-drawing", `the days could not be read: ${e instanceof Error ? e.message : e}`); // Not a page to be made a picture of (/assets/card.js).
});
