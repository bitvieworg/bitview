// @ts-check
import { clock, monthYear } from "/modules/bitview-charts/dates.js";
import { reduced } from "/modules/bitview-motion/reduced.js";
import { calendar } from "/gain-loss/calendar.js";
import { DAY, FIRST, iso, larger, latest, newest, read, together, usual, yearOf } from "/gain-loss/data.js";
import { theDay } from "/gain-loss/day.js";
import { drawAfter } from "/gain-loss/long.js";
import { around, compared, reach, rise, share, terraces } from "/gain-loss/marks.js";
import { PAST, SIDES, billions, date, dollars, fresh, list, near, percent, title } from "/gain-loss/words.js";
import { theLand } from "/gain-loss/year.js";
import { example, sentNow, yours } from "/gain-loss/yours.js";
/** @typedef {import("/gain-loss/data.js").Day} Day @typedef {import("/gain-loss/data.js").Side} Side */

/** @template {Element} T @param {string} q @param {ParentNode} [from] @returns {T} */
const $ = (q, from = document) => /** @type {T} */ (from.querySelector(q));

/** All days; until they are there the last few. @type {Day[]} */ let days = [];
/** Are they still to come? */ const building = () => "drawing" in document.documentElement.dataset;
/** The days that are over: lists, weeks and years hold no others. */ const whole = () => days.slice(0, -1);
const FOUR_WEEKS = 28;
/** The day shown, as its place in `days`; the last one is the last 24 hours. */ let at = 0;

/* What is said of a day */

const COUNTS = ["", "", "twice", "three times", "four times", "five times", "six times", "seven times", "eight times", "nine times", "ten times", "eleven times", "twelve times"];
/** What an ordinary day gains and loses. */ let ordinary = { gain: 0, loss: 0, worth: 100 };
/** How many times an ordinary day's. @param {Day} day @param {Side} side */ const times = (day, side) => share(day, side) / ordinary[side];
/** The side of a day that stands further above an ordinary day's: the one its sentence tells. @param {Day} day @returns {Side} */ const further = (day) => (times(day, "loss") > times(day, "gain") ? "loss" : "gain");
/** The first screen's sentence, how unusual the day was, no finer than an eye does: "Losses were about four times the usual. Since 2010, one day in 8 was worse." @param {Day} day */
function told(day) {
  const side = further(day), other = side === "loss" ? "gain" : "loss", most = times(day, side), many = Math.round(most);
  if (most < 0.67) return "A quiet day: less gained and less lost than usual.";
  if (most < 1.5) return times(day, other) < 0.67 ? `An ordinary day for what was ${PAST[side]}, a quiet one for what was ${PAST[other]}.` : "An ordinary day: about as much gained and lost as usual.";
  /** Both as far above theirs: neither is told alone. */ const both = times(day, other) > most * 0.9, count = COUNTS[many] ?? `${(many < 100 ? many : Math.round(many / 50) * 50).toLocaleString("en-US")} times`;
  return `${both ? "Gains and losses" : side === "loss" ? "Losses" : "Gains"} were ${most < 1.75 ? "higher than" : `about ${count} the`} usual.${both ? "" : ` ${rare(day, side)}.`}`;
}
/** How rare an unusual day is, by one of its sides: "Since 2010, one day in 8 was worse". @param {Day} day @param {Side} side */
function rare(day, side) {
  const more = day.more?.[side] ?? whole().filter((d) => share(d, side) > share(day, side)).length, part = (more * DAY) / (days[days.length - 1].time - Date.parse(FIRST));
  return `Since 2010, ${!more ? "no other day" : more === 1 ? "only one other day" : `one day in ${Math.round(1 / part).toLocaleString("en-US")}`} was ${side === "loss" ? "worse" : "better"}`;
}

/* The day shown */

const section = $(".sheet"), again = /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll(".again")), pick = $(".pick"), view = /** @type {HTMLElement} */ ($(".view")), picture = /** @type {SVGElement} */ ($("svg", view)), week = /** @type {HTMLElement} */ ($(".week"));
/** Nothing stands there yet. */ const waits = () => section.classList.contains("waits");
/** What the page leaves free on either side of its words, hills and pits. */ const side = () => parseFloat(getComputedStyle(view).paddingRight), across = () => view.clientWidth - 2 * side();
/** What all lands were last drawn for. */ let width = 0;
/** Where the large pair stands. @type {import("/gain-loss/calendar.js").Spot} */ let large = { x: 0, y: 0, unit: 1 };
/** Where the ground lies: at one height for every day, so that it stands from the start and stays while days change. */
function ground() {
  const told = /** @type {HTMLElement} */ ($(".told")), h1 = $("h1"), size = /** @type {HTMLElement} */ ($(".size", view)), top = told.offsetTop - view.offsetTop, under = top + told.offsetHeight, beside = under > 0, left = beside ? told.offsetLeft + told.offsetWidth : 0;
  /** The note under the words takes nothing from the picture. */ const note = size.offsetLeft < left ? 0 : size.offsetHeight, high = view.clientHeight - note;
  /** Words beside the picture stand over the ground's line; on a screen too low for that, in the ground. */ const sunk = beside && under + 16 >= high * 0.6, y = Math.round(Math.max(high / 2, sunk ? 0 : under + 16));
  told.style.translate = sunk ? `0 ${y + 8 - top}px` : "";
  view.style.setProperty("--line", `${y}px`);
  return { y, high, note, /** What the words and their note take of the ground. */ below: sunk ? told.offsetHeight + size.offsetHeight + 9 : 0, /** What a sentence longer than its place takes of the sky. */ above: beside ? 0 : h1.scrollHeight - h1.clientHeight, /** Beside the words, or under them. */ left };
}
/** The day large: its hill, and its pit beside it, an ordinary day's drawn into both, all as wide together as the place allows; each amount at its own, with the usual one its dashed line stands for. @param {Day} day */
function drawView(day) {
  const [gain, loss] = SIDES.map((side) => { const p = /** @type {HTMLElement} */ ($(`p.${side}`, view)); p.innerHTML = `${dollars(day[side])} ${PAST[side]}<small>Usual: ${dollars((ordinary[side] / 100) * day.worth)}</small>`; return p; });
  const { y, high, note, below, above, left } = ground(), /** What follows stays 20 px from both ends of it. */ w = view.clientWidth - side() + 20, both = around(day, ordinary), [hill, pit] = reach(both, 1), [up, down] = rise(both, 1);
  view.style.minHeight = `${Math.max(above + gain.offsetHeight + loss.offsetHeight + note + 104, 2 * below)}px`;
  const unit = Math.max(1, Math.min((w - left - 44) / 2 / (hill + pit), (y - above - gain.offsetHeight) / up, (high - y - loss.offsetHeight) / down)), x = (left + w) / 2;
  picture.innerHTML = compared(day, ordinary, unit, x, y); large = { x, y, unit };
  const put = (/** @type {HTMLElement} */ p, /** @type {number} */ at, /** @type {number} */ top) => { const half = p.offsetWidth / 2; p.style.left = `${Math.min(w - 20 - half, Math.max(left + 20 + half, at))}px`; p.style.top = `${top}px`; };
  put(gain, x - pit * unit, y - up * unit - gain.offsetHeight); put(loss, x + hill * unit, y + down * unit);
}
/** @param {Day} d @param {string} name @param {number} [least] */
const plot = (d, name, least) => ({ amounts: d, name, least, attr: `data-day="${d.time}" aria-label="${date(d.time)}: ${dollars(d.gain)} gained, ${dollars(d.loss)} lost"` });
const dayOf = (/** @type {Day} */ d) => new Date(d.time).getUTCDate();
/** A day no wider than a finger still has a finger's width, the ordinary one its name's. */ const FINGER = 44, USUAL = 33, WEEK = 7, /** Small hills are steeper than the large one. */ STEEP = 1.5;
/** Where a small pair stands on the screen. @type {(tile: Element) => import("/gain-loss/calendar.js").Spot} */ let spot;
/** The last day in the row, as its place in `days`. */ let end = 0;
/** An ordinary day and a week in a row on the nearest ground: today and the six before it, or an older day and the six before that. Without the ordinary one, a bad day among worse ones looked like nothing. The scale is the row's own: with one for all, the days of a quiet week were specks. The one that stands large above is marked. */
function drawWeek() {
  const some = days.slice(Math.max(0, end + 1 - WEEK), end + 1), held = [...week.querySelectorAll("button")].indexOf(/** @type {HTMLButtonElement} */ (document.activeElement));
  /** The month once, and where a new one begins; never on two that stand side by side. */ const months = (/** @type {number} */ i) => dayOf(some[i]) === 1 || (!i && (!some[1] || dayOf(some[1]) !== 1));
  const { html, unit } = terraces([{ amounts: ordinary, outline: true, name: "Usual", least: USUAL }, ...some.map((d, i) => { const p = plot(d, d.block && fresh(d) ? "Today" : months(i) ? near(d.time) : String(dayOf(d)), FINGER); if (!i && months(i)) p.attr += " data-first"; return p; })], { width: across(), cols: [1 + WEEK], high: 60, still: true, steep: STEEP });
  week.innerHTML = html;
  spot = (tile) => { const svg = /** @type {SVGElement} */ ($("svg", tile)), r = svg.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + Number(svg.dataset.up), unit, steep: STEEP }; };
  week.querySelectorAll("button")[held]?.focus({ preventScroll: true });
}
/** Shows a day while its small pair grows into the large one; the one before fades. @param {number} i @param {import("/gain-loss/calendar.js").Spot} from where the small one stood */
function grow(i, from) {
  const gone = /** @type {SVGElement} */ (picture.cloneNode(true));
  if (i === at) return;
  /** Pressed again half way: what is on screen fades from where it is. */ gone.style.transform = getComputedStyle(picture).transform;
  for (const a of view.getAnimations({ subtree: true })) a.cancel();
  show(i); picture.before(gone);
  const moves = !reduced();
  gone.style.opacity = "0";
  gone.animate({ opacity: [1, 0] }, { duration: 140, easing: "ease" }).finished.then(() => gone.remove(), () => gone.remove());
  if (moves) {
    const v = view.getBoundingClientRect();
    picture.style.transformOrigin = `${large.x}px ${large.y}px`;
    picture.animate({ transform: [`translate(${from.x - v.left - large.x}px, ${from.y - v.top - large.y}px) scale(${from.unit / large.unit / (from.steep ?? 1)}, ${(from.unit / large.unit) * (from.steep ?? 1)})`, "none"] }, { duration: 400, easing: "cubic-bezier(0.32, 0.72, 0, 1)" });
  } else picture.animate({ opacity: [0, 1] }, { duration: 140, easing: "ease" });
  /** The words come once the pair is nearly there, so that nothing crosses them. */ for (const p of view.querySelectorAll("p")) p.animate({ opacity: [0, 1] }, { delay: moves ? 180 : 0, duration: 180, easing: "ease", fill: "backwards" });
}
/** After the first day picked the address follows once a slide or a held key rests: Safari refuses more than 100 changes in 10 s. */ let writing = 0;
/** The first day picked is a step of its own for the browser's Back, the ones after it take its place. */
function write() {
  if (!location.search && at < days.length - 1) step(at, scrollY); else history.replaceState(history.state, "", address(at));
}
const address = (/** @type {number} */ i) => `/gain-loss/${i === days.length - 1 ? "" : `?day=${iso(days[i].time)}`}`;
/** A step of its own for a day, its reader to stand at `top`; the one left keeps where the reader is. @param {number} i @param {number} top */
const step = (i, top) => /** @type {any} */ (window).entryPlace.start(address(i), top);
const running = () => title(days[days.length - 1]);
/** What it said last. */ let said = "";
/** @param {number} i @param {boolean} [picked] by hand, so the address follows */
function show(i, picked = true) {
  if (i < 0 || i >= days.length) return;
  const day = days[at = i], live = i === days.length - 1, held = /** @type {HTMLElement | null} */ (pick.querySelector(":focus"));
  said = running(); $(".when span", pick).textContent = live ? said : date(day.time);
  /** @type {HTMLButtonElement} */ ($(".before", pick)).disabled = i === 0;
  /** The steps from day to day come with the first day picked. */ for (const b of pick.querySelectorAll(".before, .after")) /** @type {HTMLElement} */ (b).hidden = live;
  /** Written when it changes: it is read out loud each time. */ const words = told(day); if ($("h1").textContent !== words) $("h1").textContent = words;
  drawView(day);
  clearTimeout(taking); if (picked) taking = setTimeout(rested, 300); else if (!building()) rested();
  /** The row stays as it is while it holds the day shown. */ if (live || i > end || i <= end - WEEK) { end = days.length - 1 - i < WEEK ? days.length - 1 : i; drawWeek(); }
  /** @type {HTMLElement} */ ($(".now", pick)).hidden = end === days.length - 1;
  /** The button just pressed may be gone: its focus goes to the day, not to the page's top. */ if (held?.hidden) /** @type {HTMLElement} */ ($(".when", pick)).focus({ preventScroll: true });

  markPicked();

  if (!picked) return;
  clearTimeout(writing);
  if (location.search) writing = setTimeout(write, 250); else if (!live) write();
}
const find = (/** @type {number} */ time) => days.findIndex((d) => d.time === time);
function fromAddress() {
  clearTimeout(writing);
  const asked = new URLSearchParams(location.search).get("day"), i = find(Date.parse(asked ?? ""));
  /** A day there is none of: today, at its own address. */ if (asked !== null && i < 0 && days.length) history.replaceState(history.state, "", location.pathname);
  show(i < 0 ? days.length - 1 : i, false);
}
const today = () => show(days.length - 1);
/** The day shown, wherever else it stands on the page. */
function markPicked() { for (const b of document.querySelectorAll("[data-day]")) b.ariaCurrent = String(Number(/** @type {HTMLElement} */ (b).dataset.day) === days[at].time && "date"); }

/* The parts below */

/** What the last four weeks come to, and when that is something: none ever lost, or gained, as much, or none in the past year. */
function lately() {
  const past = whole(), some = together(past.slice(-FOUR_WEEKS)), side = larger(some), other = side === "loss" ? "gain" : "loss", much = share(some, side);
  /** Back through every other stretch of 28 days, those that share days with this one too, to the end of the last one that was larger. */ let end = past.length - 1;
  while (end >= FOUR_WEEKS && share(together(past.slice(end - FOUR_WEEKS, end)), side) <= much) end--;
  const none = end < FOUR_WEEKS;
  return `The bitcoin that moved in these four weeks had ${PAST[side]} <b>${dollars(some[side])}</b> and ${PAST[other]} ${dollars(some[other])}.${none || past.length - end >= 365 ? ` For what all bitcoin was worth, <b>no ${none ? "other " : ""}four weeks${none ? "" : ` since ${monthYear(past[end - 1].time, true)}`}</b> have ${PAST[side]} as much.` : ""}`;
}
/** The year that stands there: the one of the day shown, until another is turned to. */ let turned = 0;
/** The day it was last turned for; the last 24 hours stay one day, whatever block they reach. */ let marked = "";
/** What follows a day once it has stood there a moment. */
function rested() { apart(); const day = days[at], of = day.block ? "now" : iso(day.time); if (of !== marked) { marked = of; turn(yearOf(day)); } }
/** @param {number} year */
function turn(year) {
  /** On January 1 no day of the new year is over. */ const newest = yearOf(days[days.length - 2]); year = Math.min(year, newest);
  const some = whole().filter((d) => yearOf(d) === year), last = yearOf(days[days.length - 1]), { gain, loss } = together(some);
  turned = year;
  $("#year .turn b").textContent = String(year);
  /** @type {HTMLButtonElement} */ ($("#year .before")).disabled = year === yearOf(days[0]); /** @type {HTMLButtonElement} */ ($("#year .after")).disabled = year === newest;
  place("year").rest.innerHTML = `<b>${dollars(gain)}</b> gained and <b>${dollars(loss)}</b> lost${year === last ? " so far" : ""}${year === newest ? ", the last four weeks in full color" : ""}.`;
  place("year").picture.innerHTML = theLand(some, across(), days[at], days[days.length - 1 - FOUR_WEEKS].time);
}
function drawWhole() {
  const years = [...Map.groupBy(whole(), yearOf)].map(([year, some]) => ({ year, ...together(some) })), worse = years.filter((y) => y.loss > y.gain).map((y) => (y.year === yearOf(days[days.length - 1]) ? `${y.year} so far` : String(y.year)));
  place("years").said.innerHTML = `<b>${worse.length} of ${years.length} years</b> lost more than they gained: ${list(worse)}.`;
  place("years").picture.innerHTML = terraces(years.map((y) => ({ amounts: y, name: String(y.year), attr: `data-year="${y.year}" aria-label="${y.year}: ${dollars(y.gain)} gained, ${dollars(y.loss)} lost"` })), { width: across(), cols: [6, 9, 17], least: 60, high: 130, steep: STEEP }).html;
}

/** The highest hills and, on a ground of their own, the deepest pits, once ranked by dollars and once by share, in the same place: the styles show the one picked, and nothing moves under the finger. */
function drawMost() { const both = [false, true].map(ranked); $(".lately").innerHTML = both.map((r) => `<span>${r.said}</span>`).join(""); $(".records").innerHTML = both.map((r) => r.html).join(""); }
/** @param {boolean} byShare */
function ranked(byShare) {
  const FIVE = 5, of = (/** @type {Day} */ d, /** @type {Side} */ side) => (byShare ? share(d, side) : d[side]);
  const [gains, losses] = SIDES.map((side) => whole().sort((a, b) => of(b, side) - of(a, side)).slice(0, FIVE)), told = (/** @type {Day} */ d, /** @type {Side} */ side) => `<b class="${side}">${byShare ? percent(share(d, side)) : billions(d[side])}</b>${near(d.time)}<br />${yearOf(d)}`;
  /** Drawn by what they are ranked by, one side of each. */ const alone = (/** @type {Day[]} */ some, /** @type {Side} */ side) => some.map((d) => ({ ...plot(d, ""), ...(byShare && { attr: `data-day="${d.time}" aria-label="${date(d.time)}: ${percent(share(d, side))} of what all bitcoin was worth, ${PAST[side]}"` }), amounts: { gain: 0, loss: 0, [side]: d[side], worth: byShare ? d.worth : 1 }, more: `<span>${told(d, side)}</span>` }));
  const { html } = terraces([...alone(gains, "gain"), ...alone(losses, "loss")], { width: across(), cols: [FIVE], least: 60, high: 150, sky: 48, heads: ["Most gained", "Most lost"].map((head) => (byShare ? head : `${head}, in billions`)) });
  const month = whole().slice(-FOUR_WEEKS), lately = losses.filter((d) => month.includes(d)).length, [from, to] = [Math.min(...losses.map(yearOf)), Math.max(...losses.map(yearOf))], most = byShare ? "the largest share" : "the most dollars";
  return { html, said: lately > 1 ? `${["Two", "Three", "Four", "All"][lately - 2]} of the five days that lost ${most} are from the last four weeks.` : `The five days that lost ${most} are all from ${from === to ? from : `${from} to ${to}`}.` };
}

const place = (/** @type {string} */ name) => ({ said: /** @type {HTMLElement} */ ($(`#${name} .said p`)), picture: /** @type {HTMLElement} */ ($(`#${name} .picture`)), /** What is told under the picture. */ rest: /** @type {HTMLElement} */ ($(`#${name} .rest`)) });
/** The day shown, taken apart; read when it has stood there a moment. */ const apart = theDay(place, () => days[at], across); let taking = 0;
const drawYours = yours($("#yours"), () => days, across);
function drawExample() {
  const { said, picture } = place("days"), now = days[days.length - 1], some = example(days), price = `<b>${dollars(now.price)}</b>`;
  said.innerHTML = some.length > 1 ? `Take two bitcoins, both moved now at ${price}. One is worth more than when it last moved: a gain, a hill. The other is worth less: a loss, a pit.` : `Take a bitcoin moved now at ${price}. It is worth more than when it last moved: a gain, a hill. If it were worth less, it would be a loss, a pit.`;
  picture.innerHTML = sentNow(some, now, across());
}
function draw() {
  width = across(); place("year").said.innerHTML = lately();
  end = days.length - 1; drawWeek(); if (turned) turn(turned); drawWhole(); drawMost(); drawAfter(whole(), place("year-later"), across()); drawExample(); drawYours(); drawFresh();
}
function drawFresh() {
  const { block, until } = days[days.length - 1];
  $(".fresh").innerHTML = `Counted by Bitview from the blockchain. Since 2015 the <a href="/oracle/">price</a> is read from it too, from payments of round dollar amounts; older prices are from exchanges. Up to block ${block?.toLocaleString("en-US")} of ${near(until ?? 0)} at ${clock(until ?? 0)}\u00a0UTC.`;
}

/* Hands */

// Safari on the iPhone keeps the first press after a scroll to itself (the touch arrives, the click doesn’t) unless the page listens for touches.
addEventListener("touchstart", () => {}, { passive: true });

section.addEventListener("click", (e) => {
  const name = /** @type {HTMLElement} */ (e.target).closest("button")?.className;
  if (name === "before") show(at - 1);
  if (name === "after") show(at + 1);
  if (name === "when") openCalendar();
  if (name === "now") today();
});
for (const b of again) b.addEventListener("click", start);
const finder = /** @type {HTMLDialogElement} */ ($("#calendar"));
/** Goes up to a day picked below, a step of its own, so that Back returns to where it was picked; one a finger picked in an opened month grows from there. @param {number} time @param {import("/gain-loss/calendar.js").Spot} [from] */
const go = (time, from) => { const i = find(time); if (scrollY) step(i, 0); scrollTo({ top: 0 }); if (from) grow(i, from); else show(i); };
const openCalendar = calendar(finder, () => scrollTo({ top: $("#years").getBoundingClientRect().top + scrollY - 12 }), () => days, () => days[at], (d) => SIDES.map((side) => `${dollars(d[side])} ${PAST[side]}`).join(", "), go);
$("main").addEventListener("click", (e) => {
  const tile = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest("[data-day], [data-month], [data-year]")), { day, month, year } = tile?.dataset ?? {};
  /** By a finger or the mouse it grows; a key shows it at once. */ if (tile && week.contains(tile)) return /** @type {MouseEvent} */ (e).detail ? grow(find(Number(day)), spot(/** @type {Element} */ (tile))) : show(find(Number(day)));
  if (month) openCalendar(Number(month));
  if (year) { turn(Number(year)); $("#year").scrollIntoView(); }
  if (day) go(Number(day));
});
$("#year .turn").addEventListener("click", (e) => { const name = /** @type {HTMLElement} */ (e.target).closest("button")?.className; if (name) turn(turned + (name === "before" ? -1 : 1)); });
addEventListener("keydown", (e) => {
  /** Alt or Command with an arrow is the browser's Back. */ if (finder.open || e.target instanceof HTMLInputElement || building() || e.altKey || e.ctrlKey || e.metaKey) return;
  if (e.key === "Escape") today(); if (e.key === "ArrowLeft") show(at - 1); if (e.key === "ArrowRight") show(at + 1);
});
/** `start` ends with the address as it is by then. */ addEventListener("popstate", () => building() || fromAddress());

/* Start, and stay live */

/** The last 24 hours first, from a few figures, then all days under them; an address that names a day or a part shows it once all are there. Nothing on the first screen can be pressed before that. */
async function start() {
  if ("card" in document.documentElement.dataset) { await (await import("/assets/home/share.js")).share("gain-loss"); document.documentElement.removeAttribute("data-drawing"); return; }
  const asked = location.pathname + location.search !== "/gain-loss/", live = newest(), says = (/** @type {string} */ words, failed = false) => { $(waits() ? "h1" : ".below p").textContent = words; for (const b of again) b.hidden = !failed; };
  document.documentElement.dataset.drawing = ""; pick.inert = week.inert = true; ground(); says("Reading every day since 2010…");
  try {
    if (!asked) { [ordinary, days] = await Promise.all([usual(), read(live, -1 - WEEK)]); section.classList.remove("waits"); show(days.length - 1, false); /** @type {any} */ (window).bitviewLaunch?.ready(); }
    [ordinary, days] = await Promise.all([asked ? usual() : ordinary, read(live)]);
  } catch (e) { says("The days can’t be read right now.", true); document.documentElement.dataset.drawing = `its days failed: ${e}`; console.error(e); return; }
  section.classList.remove("waits"); document.documentElement.removeAttribute("data-drawing"); pick.inert = week.inert = false;
  draw(); fromAddress();
}
// The one place that hears of a new size, a turned phone's or a window's: Safari's page zoom (aA) sends no `resize`.
new ResizeObserver(() => {
  if (waits()) return;
  if (building()) show(days.length - 1, false); else if (across() === width) drawView(days[at]); else { draw(); show(at, false); apart(true); }
}).observe(view);
/** Is there a new block? What stands there stays until one is read; a server a block behind the last one is no news. */
async function look() {
  if (document.hidden) return;
  /** What failed under the first screen is tried again. */ if (building()) { if (!waits() && !again[1].hidden) start(); return; }
  const now = await latest().catch(() => null), last = days[days.length - 1];
  if (!now?.block || now.block <= (last.block ?? 0)) {
    /** Hours without one: "Last 24 hours" and "Today" stop being true, wherever they stand. */ if (running() !== said) { said = running(); drawWeek(); if (at === days.length - 1) { $(".when span", pick).textContent = said; apart(true); } markPicked(); }
    return;
  }
  const next = now.time === last.time ? null : await Promise.all([read(Promise.resolve(now)), usual()]).catch(() => null), live = at === days.length - 1;
  if (now.time !== last.time && !next) return;
  if (next) { [days, ordinary] = next; draw(); } else { days = [...whole(), now]; drawWeek(); drawExample(); drawYours(); drawFresh(); }
  show(live ? days.length - 1 : at, false);
}
setInterval(look, 6e4);
document.addEventListener("visibilitychange", look);
start();
