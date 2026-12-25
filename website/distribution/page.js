// @ts-check
// Distribution: all bitcoin, and the ways to cut it, one under the other. The sections, what the page counts in, and what is drawn when.
import { failed } from "/assets/read.js";
import { dated } from "/modules/bitview-charts/dates.js";
import { motionTime } from "/modules/bitview-motion/clock.js";
import { reduced } from "/modules/bitview-motion/reduced.js";
import { history as reader, MEASURES, START, DAY, FIRST } from "./data.js";
import { CUTS } from "./cuts.js";
import { days as dayOf } from "./days.js";
import { forget, hill } from "./hill.js";
import { form } from "./forms.js";
import { remeasure } from "./look.js";
import { says } from "./words.js";
import { floatingSwitch } from "./bar.js";
/** @typedef {import("./data.js").Measure} Measure @typedef {import("./cuts.js").Cut} Cut @typedef {import("./look.js").View} View */

const TURN = 520;
const $ = (/** @type {string} */ q) => /** @type {any} */ (document.querySelector(q));
const later = (/** @type {() => void} */ f) => globalThis.requestIdleCallback ? requestIdleCallback(f, { timeout: 100 }) : setTimeout(f, 30);

const history = reader(), first = $("section"), shares = $(".share"), foot = $(".foot");
// ── What it is counted in ──────────────────────────────────────────
// The address says what it opens on. (`t`: how far the blade is that brings a new measure in.)
const link = new URLSearchParams(location.search), linked = Math.round((Date.parse(link.get("day") ?? "") - START) / DAY);
let m = MEASURES.find((x) => x === link.get("in")) ?? "bitcoin", relative = link.has("shares"), before = { m, relative }, t = 1;
/** @param {Cut} cut @param {{ m: Measure, relative: boolean }} page @returns {View} */
const viewed = (cut, page) => ({ m: cut.stays?.includes(page.m) ? "bitcoin" : page.m, share: cut.shares || page.relative && cut.id !== "all" }); // (The whole, uncut, has no shares.)

/** What is on screen, in a measure. */
const inView = (measure = m) => sections.filter((s) => s.seen).map((s) => s.wants(measure)), nearest = (/** @type {number} */ day) => history.nearest(inView(), day);
/** Sees to it that all that is on screen can be shown on a day. (What that is may change on the way.) @param {number} day */
async function reach(day, measure = () => m) {
  try { do await history.near(inView(measure()), day, true); while (!inView(measure()).every(([table, m]) => history.at(table, m, day))); }
  catch (error) { for (const s of sections) if (s.seen) s.tell("That didn’t load, so nothing here changed. Please try again."); throw error; }
}
const days = dayOf(history.last, linked >= FIRST && linked < history.last ? linked : history.last, nearest, reach, () => { version++; ask(); }, (rests) => { if (rests) { keep(); gather(); } else { clearTimeout(wrote); handed(); } });
/** A hand is on the way through the years: all it passes is read for what is on screen, by the week where a month is wider than it can tell. (A failure shows when it lets go.) */
const handed = () => { for (const read of [history.load, ...(innerWidth * 30 / history.last > 3 ? [history.weekly] : [])]) read(inView()).then(ask, () => {}); };
/** @type {Awaited<ReturnType<typeof history.records>> | null} */ let records = null;
let version = 0, asked = 0, wrote = 0;

// ── The sections ───────────────────────────────────────────────────
const blank = $(".chart").innerHTML;
/** @type {HTMLElement} */ (document.querySelector("#all a[href='#questions']")).textContent = `${CUTS.length - 2} other ways`;
const sections = /** @type {HTMLElement[]} */ ([...document.querySelectorAll("section")]).map((el) => {
  const cut = /** @type {Cut} */ (CUTS.find(({ id }) => id === el.id)), h = /** @type {HTMLElement} */ (el.querySelector("h1, h2")), p = /** @type {HTMLElement} */ (el.querySelector(".words p")), plot = /** @type {HTMLElement} */ (el.querySelector(".chart")), stands = p.innerHTML;
  if (el !== first) plot.innerHTML = blank;
  let piece = -1, seen = false, close = false, sharp = false, drawn = -1, ready = false, broken = false;
  const picture = (cut.form ? form : hill)(plot, cut, history, days, (j) => { const n = cut.parts.length; piece = j === -2 ? (piece < 0 ? n - 1 : Math.max(0, piece) - 1) : j === piece ? -1 : j; drawn = -1; ask(); }); // (By a key: from the top down, and after the lowest none.)
  /** @param {Measure} measure @returns {import("./data.js").Want} */
  const wants = (measure = m) => [cut.table, viewed(cut, { m: measure, relative }).m, !cut.form];
  /** Whether it has all it shows: the day, and for a picture through time the years. */
  const whole = () => { const [table, m, through] = wants(); return !!history.at(table, m, days.day) && (!through || history.loaded(table, m)); };
  /** Reads its figures, if it hasn't. */
  function read() {
    broken = false; if (whole()) return;
    history.near([wants()], days.day).then(() => { drawn = -1; ask(); }, (error) => { if (!whole()) { broken = true; delete p.dataset.said; h.textContent = "This part didn’t load."; p.replaceChildren(...failed(error, () => { gather(); ask(); })); } throw error; });
  }
  return {
    cut, el, wants, gather: read, get seen() { return seen; }, set seen(is) { seen = is; if (is && drawn !== version) ask(); }, get stale() { return drawn !== version; },
    /** Near enough to have its figures. */ get close() { return close; }, set close(is) { close = is; if (is) read(); },
    /** Near enough to be drawn as sharp as the screen; farther off a small picture stands for it, so that any number of them fits in a phone's memory and none is ever missing. */ set sharp(/** @type {boolean} */ is) { sharp = is; drawn = -1; ask(); },
    /** Said in place of what stands there, until it is next drawn. */ tell(/** @type {string} */ words) { if (broken) return; delete p.dataset.said; p.textContent = words; },
    room: picture.room, worst: picture.worst, redo() { drawn = -1; },
    /** Draws it as the page stands now, and says whether it is still moving. @param {number} now */
    draw(now) {
      const [table, own] = wants(); if (broken || !history.has(own) || !ready && !history.at(table, own, days.shown)) return false;
      if (!ready) { ready = true; el.classList.remove("waiting"); if (el === first) delete document.documentElement.dataset.drawing; picture.room(); }
      const view = viewed(cut, { m, relative }), moves = picture.draw(now, { from: viewed(cut, before), to: view, t, piece, live: seen, sharp: sharp || seen }), day = days.shown, reading = history.at(cut.table, view.m, day);
      if (reading && !days.moving && !moves && t >= 1) drawn = version; else if (reading) drawn = -1;
      if (!reading) return moves; // (Its figures are on their way.)
      const [title, under] = says({ cut, m: view.m, relative, now: day === days.last, day, edges: reading.edges, price: reading.price, records, stands, stays: view.m !== m }, piece);
      if (h.textContent !== title) h.textContent = title; if (p.dataset.said !== under) { p.innerHTML = under; p.dataset.said = under; }
      if (!days.held && !days.moving) picture.describe(`${dated(START + day * DAY, true)}. ${title}`);
      return moves;
    },
  };
});

// ── What is drawn when ─────────────────────────────────────────────
// What is on screen, every frame that something moves; all the rest once it has come to rest, the nearest first, so that every picture stands before it is seen.
const ask = () => { asked ||= requestAnimationFrame(frame); };
let sweeps = /** @type {((now: number) => number) | null} */ (null), tidying = false;
function frame(/** @type {number} */ now) {
  asked = 0; days.step(now); if (sweeps) { const x = sweeps(now); t = x < .5 ? 2 * x * x : 1 - 2 * (1 - x) ** 2; if (x >= 1) { sweeps = null; t = 1; } }
  let moves = days.moving || !!sweeps; for (const s of sections) if (s.seen && s.stale) moves = s.draw(now) || moves;
  if (moves) ask(); else tidy();
}
function tidy() {
  if (tidying) return; tidying = true;
  later(() => {
    tidying = false; if (days.held || days.moving || sweeps) return; // (The end of that asks again.)
    const middle = scrollY + innerHeight / 2, next = sections.filter((s) => s.stale && !s.seen).map((s) => ({ s, far: Math.abs(s.el.offsetTop + s.el.offsetHeight / 2 - middle) })).sort((a, b) => a.far - b.far).map(({ s }) => s).find((s) => { s.draw(performance.now()); return !s.stale; });
    if (next) tidy();
  });
}
/** Tells the sections which of them are within some screens of what is on screen. @param {number} screens @param {"seen" | "sharp" | "close"} what */
const within = (screens, what) => { const o = new IntersectionObserver((entries) => { for (const e of entries) { const s = sections.find((s) => s.el === e.target); if (s) s[what] = e.isIntersecting; } }, { rootMargin: `${screens * 100}% 0px` }); for (const { el } of sections) o.observe(el); };
within(0, "seen"); within(2, "sharp"); within(6, "close");
const gather = () => { name(); for (const s of sections) if (s.close) s.gather(); };
/** All is to be drawn again. */
const fresh = () => { forget(); version++; ask(); };
/** Each has its own room: a longer headline takes from its picture alone. Drawn before the page is painted, so that none is seen stretched. */
const sizes = new ResizeObserver((entries) => {
  let changed = false; for (const s of sections) if (entries.some((e) => s.el.contains(e.target)) && s.room()) { changed = true; s.redo(); }
  if (changed) { forget(); if (asked) cancelAnimationFrame(asked); frame(performance.now()); }
});
for (const { el } of sections) sizes.observe(/** @type {HTMLElement} */ (el.querySelector(".chart")));
const relearn = () => { remeasure(); for (const s of sections) s.room(); fresh(); };
document.fonts.ready.then(relearn); matchMedia("(prefers-color-scheme: dark)").addEventListener("change", relearn);
/** The browser may drop what a canvas holds while the page is away, and says nothing: one dot is kept to tell. */
const dot = document.createElement("canvas"); dot.width = dot.height = 8;
const pen = /** @type {CanvasRenderingContext2D} */ (dot.getContext("2d")); pen.fillRect(0, 0, 8, 8);
const lost = () => { if (pen.getImageData(4, 4, 1, 1).data[3]) return; pen.fillRect(0, 0, 8, 8); fresh(); };
for (const when of ["visibilitychange", "pageshow", "scrollend", "pointerup"]) addEventListener(when, () => later(lost)); // (Reading it waits for all that is still being painted: never as a hand comes down.)

/** A page come back to on a later day opens anew on it: the day chosen, the measure and the place are kept. */
for (const when of ["visibilitychange", "pageshow", "online"]) addEventListener(when, () => { if (!document.hidden && navigator.onLine && Date.now() >= START + (days.last + 1) * DAY) location.reload(); });

// ── The address ────────────────────────────────────────────────────
/** The day and the measure, so that a link opens on them. (The section is the address's path, which the page's place script keeps.) */
function search() {
  const q = new URLSearchParams(); if (days.day !== days.last) q.set("day", new Date(START + days.day * DAY).toISOString().slice(0, 10)); if (m !== "bitcoin") q.set("in", m); if (relative) q.set("shares", "");
  return q.size ? `?${String(q).replace("shares=", "shares")}` : "";
}
/** The questions lead to their sections as the page is counted now: with another search the browser would load the page again. */
const leads = () => { for (const a of /** @type {NodeListOf<HTMLAnchorElement>} */ (document.querySelectorAll("nav a"))) a.search = location.search; };
function keep() { clearTimeout(wrote); wrote = setTimeout(() => { window.history.replaceState(window.history.state, "", location.pathname + search()); leads(); }, 400); }
leads(); addEventListener("popstate", keep); // (After a step Back too, the day and the measure stay as they are.)

// ── The floating switch ────────────────────────────────────────────
/** What was asked for last: two presses in a row both count, also while the first is still being read. */
let wish = { m, relative }, asks = 0;
async function counted(/** @type {Measure} */ next, /** @type {boolean} */ share) {
  const mine = ++asks; wish = { m: next, relative: share };
  try { let day; do await reach(day = days.day, () => next); while (day !== days.day); } catch (error) { if (mine === asks) { wish = { m, relative }; shown(); } throw error; } // (It stays on what it could read.)
  if (mine !== asks) return;
  before = { m, relative }; m = next; relative = share; version++; gather();
  if (!reduced()) { const since = motionTime(); t = 0; sweeps = (now) => Math.min(1, since(now) / TURN); }
  ask(); keep();
}
const bar = floatingSwitch($(".switch"), (k) => { counted(MEASURES[k], wish.relative); });
const shown = () => { shares.ariaPressed = String(relative); bar.set(MEASURES.indexOf(m)); };
shown();
shares.onclick = () => { const share = !wish.relative; shares.ariaPressed = String(share); counted(wish.m, share); };
$("main").addEventListener("click", (/** @type {MouseEvent} */ e) => { const to = /** @type {HTMLElement} */ (e.target).dataset?.day; if (to && !e.metaKey && !e.ctrlKey) { e.preventDefault(); days.go(Number(to)); } });
// The whole has no shares, and at its end the page needs no switch.
new IntersectionObserver(([e]) => { shares.inert = e.isIntersecting; }, { rootMargin: "0px 0px -60% 0px" }).observe(first.querySelector(".chart"));
new IntersectionObserver(([e]) => { foot.inert = e.isIntersecting; }).observe($(".sign"));

// Once the first figures stand, what is said of the highest days, then what a hand may want next: another measure.
let naming = /** @type {Promise<void> | null} */ (null);
/** Once, and if it failed again with whatever is read next. */
function name() {
  naming ??= (async () => {
    [records] = await Promise.all([history.records(), history.first("bitcoin").then(ask)]); const { worst } = records; for (const s of sections) s.worst(worst); version++; ask();
    await history.detail(worst); version++; ask(); later(() => history.first("cost"));
  })().catch((error) => { naming = null; throw error; });
}
name();
