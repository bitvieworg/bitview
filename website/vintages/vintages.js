// @ts-check
// The page: the poster, the bands over time below it, a picked year's story, the rest in words. Scrolling only moves the page.
// Its whole state is a picked year (in the address) and a date, one for every picture: a finger on any of them moves them all.

import { failed } from "/assets/read.js";
import { reduced } from "/modules/bitview-motion/reduced.js";
import * as first from "./2009.js";
import { flow } from "./bands.js";
import { FACE, density } from "./canvas.js";
import { at, clock, read, time } from "./data.js";
import { finger } from "./finger.js";
import { bend, stamp } from "./letters.js";
import { lists } from "./lists.js";
import { LEAST, colour, hue, lines, turned } from "./poster.js";
import * as story from "./story.js";
/** @typedef {import("./data.js").Vintage} Vintage @typedef {import("./poster.js").Box} Box */

const $ = (/** @type {string} */ name) => /** @type {HTMLElement} */ (document.querySelector(name));
const launched = () => /** @type {any} */ (window).bitviewLaunch?.ready();
/** The figures. An answer that takes long says so (the client asks a failing server again for a minute); one that fails says why, with a Try again. @returns {ReturnType<typeof read>} */
async function figures() {
  const failure = $(".failure");
  for (;;) {
    const late = setTimeout(() => { failure.textContent = "Still reading the years…"; launched(); }, 4_000);
    let why;
    try {
      return await read();
    } catch (error) {
      why = error;
    } finally {
      clearTimeout(late);
      failure.replaceChildren();
    }
    launched();
    await new Promise((again) => failure.replaceChildren(...failed(why, () => again(undefined))));
    failure.replaceChildren();
  }
}

const { years, missing, priceAt, priced, now, days } = await figures(), { amount, date, dollars, whole } = story;
/** Whether this is the share picture (scripts/home.mjs sets data-card). */
const CARD = document.documentElement.hasAttribute("data-card"), EDGE = CARD ? 60 : 16;
const colours = years.map((y) => colour(y.change)), inks = colours.map((c) => `rgb(${c})`), running = years[years.length - 1], ended = years.slice(0, -1);
const FIRST = years[0].begins;
const picked = () => { const asked = Number(new URLSearchParams(location.search).get("year")); return years.find((y) => y.year === asked); };

// What moves by itself: a value set at once whose picture catches up. Zero once it has.
const soft = (/** @type {number} */ since, /** @type {number} */ ms, /** @type {number} */ frame) => (reduced() ? 0 : (1 - Math.min(1, Math.max(0, (frame - since) / ms))) ** 3);
const jump = { by: 0, since: 0 }, moved = { by: /** @type {Box[]} */ ([]), since: 0, broken: "" }, lit = { from: years.map(() => 1), to: years.map(() => 1), since: 0 };
let when = now, asked = false;
const ask = () => { if (!asked) { asked = true; requestAnimationFrame(draw); } };

/** A picture that fills a screen, over its two lines of words. @typedef {{ canvas: HTMLCanvasElement, c: CanvasRenderingContext2D, w: number, h: number, d: number, small: boolean, wide: boolean, air: number, sheet: Box }} Picture */
/** @param {string} name @returns {Picture} */
function measured(name) {
  const canvas = /** @type {HTMLCanvasElement} */ ($(`${name} canvas`)), w = canvas.clientWidth, h = canvas.clientHeight, d = density(), small = h <= 420, wide = !small && w > h * 1.15;
  // The same edges as everything under it, and the same split; the names stand inside their boxes' air, so the poster's boxes begin that much earlier
  const x = wide ? w * 0.34 : EDGE, long = w - x - EDGE, air = name === ".poster" ? Math.max(1, long * 0.005) : 0, top = CARD ? 100 : wide ? 64 : small ? 6 : name === ".poster" ? 112 : 56, foot = CARD ? 124 : wide ? 48 : $(`${name} .words`).offsetHeight + (small ? 14 : name === ".poster" ? 32 : 58);
  canvas.width = w * d; canvas.height = h * d;
  const c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")); c.scale(d, d);
  return { canvas, c, w, h, d, small, wide, air, sheet: { x: x - air, y: top, w: long + 2 * air, h: h - top - foot } };
}
/** @type {import("./canvas.js").Room & { first: Picture, second: Picture, bands: ReturnType<typeof flow> }} */ let room = /** @type {any} */ (undefined);
function measure() {
  const style = getComputedStyle(document.body), { backgroundColor: ground, color: ink } = style, quiet = (style.getPropertyValue("--quiet").match(/\d+/g) ?? []).map(Number), first = measured(".poster"), second = measured(".over-time");
  room = { first, second, bands: flow(years, FIRST, now, second.sheet), ground, ink, quiet, beside: getComputedStyle($(".compare")).display === "grid" ? innerHeight - 62 : 0 };
  still = null;
  if (told) letter($(".lettered"), `What became of ${told.year.year}`);
  document.querySelectorAll("main h2:not(.lettered, .unseen)").forEach((h2) => letter(/** @type {HTMLElement} */ (h2), h2.textContent ?? ""));
}

/** A year's colour, or on its way to the one grey all the others share while a year is picked: only the picked one has a colour then. Never see-through, the names cross. @param {number} i @param {number} light */
const tint = (i, light) => (light === 1 ? inks[i] : `rgb(${colours[i].map((v, k) => Math.round(room.quiet[k] + (v - room.quiet[k]) * light))})`);

/** The bands and their names, kept as two pictures: while a finger slides only the date moves, between them. @type {{ solid: HTMLCanvasElement, names: HTMLCanvasElement, of: string } | null} */ let still = null;
/** @param {number[]} light */
function bands(light) {
  const of = light.join(), { second: { w, h, d }, bands: { bands }, ground } = room;
  if (still?.of === of) return still;
  const [solid, names] = [still?.solid, still?.names].map((kept) => { const canvas = kept ?? document.createElement("canvas"); canvas.width = w * d; canvas.height = h * d; return canvas; });
  const [k, n] = [solid, names].map((canvas) => { const c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")); c.scale(d, d); return c; });
  k.strokeStyle = ground; k.lineWidth = 0.8;
  bands.forEach((b, i) => { k.fillStyle = tint(i, light[i]); k.fill(b.solid); k.stroke(b.solid); });
  bands.forEach((b, i) => { n.globalAlpha = b.seen; bend(n, String(years[i].year), b.place, { ink: ground, cut: tint(i, light[i]), pen: b.pen }); });
  still = { solid, names, of };
  return still;
}

/** The largest year carries its amount under its name, which says what size means. It fades in as that year leads the second by a tenth, so that nothing jumps while a finger slides. @param {number[]} there */
function largest(there) {
  const i = there.indexOf(Math.max(...there)), second = Math.max(0, ...there.filter((_, k) => k !== i)), { w, h } = boxes[i], room = Math.max(0, Math.min(1, (h - 80) / 20, (w - 150) / 20));
  return { i, text: `${(there[i] / 1e6).toFixed(1)} MILLION BITCOIN`, part: Math.min(1, (there[i] - second) / (there[i] * 0.1)) * room * 0.27 };
}

/** @type {Box[]} */ let boxes = [];
/** Where the names stand on the poster at a date. When the lines break elsewhere, every name glides from where it was seen. @param {number} t @param {number} frame */
function poster(t, frame) {
  const { sheet } = room.first, there = years.map((y) => at(y.supply, t, now)), n = Math.max(1, there.findLastIndex((v) => v > 0) + 1), set = lines(there.slice(0, n), sheet.w, sheet.h);
  const to = years.map((_, i) => (i < n ? { ...set.boxes[i], x: sheet.x + set.boxes[i].x, y: sheet.y + set.boxes[i].y } : { x: sheet.x + sheet.w, y: sheet.y + sheet.h, w: 0, h: 0 }));
  if (set.broken !== moved.broken) {
    if (moved.broken) { moved.by = to.map((b, i) => ({ x: boxes[i].x - b.x, y: boxes[i].y - b.y, w: boxes[i].w - b.w, h: boxes[i].h - b.h })); moved.since = frame; }
    moved.broken = set.broken;
  }
  const left = moved.by.length ? soft(moved.since, 280, frame) : 0;
  boxes = left ? to.map((b, i) => { const o = moved.by[i]; return { x: b.x + o.x * left, y: b.y + o.y * left, w: b.w + o.w * left, h: b.h + o.h * left }; }) : to;
  return left > 0;
}

/** @param {number} frame */
function draw(frame) {
  asked = false;
  const { first, second, ground, ink } = room, catching = soft(jump.since, 220, frame), t = when + jump.by * catching, changing = soft(lit.since, 200, frame), light = lit.to.map((v, i) => v + (lit.from[i] - v) * changing);
  // On the poster the others step back as the picked year appears, over its first three months: before it began nothing does
  const y = picked(), there = y ? Math.max(0, Math.min(1, (t - y.begins) / Math.min(3, now - y.begins))) : 1;
  const gliding = poster(t, frame), { air } = first;
  first.c.clearRect(0, 0, first.w, first.h);
  const most = largest(years.map((v) => at(v.supply, t, now)));
  boxes.forEach((b, i) => {
    const w = b.w - 2 * air, full = b.h - 2 * air, bright = 1 - (1 - light[i]) * there, part = i === most.i ? most.part * bright : 0, h = full * (1 - part), side = turned(b.w, b.h), pen = Math.max(0.9, side ? Math.min(w * 0.085, h * 0.026) : Math.min(h * 0.085, w * 0.026));
    stamp(first.c, String(years[i].year), { x: b.x + air, y: b.y + air, w, h }, { ink: tint(i, bright), cut: ground, pen }, side);
    const low = full * part - 2 * air - 2; if (low > 4) stamp(first.c, most.text, { x: b.x + air, y: b.y + air + full - low, w, h: low }, { ink: tint(i, bright), cut: ground, pen: low * 0.085 });
  });
  second.c.clearRect(0, 0, second.w, second.h);
  const { solid, names } = bands(light);
  second.c.drawImage(solid, 0, 0, second.w, second.h); cursor(t); second.c.drawImage(names, 0, 0, second.w, second.h);
  if (CARD) heading(first, ["VINTAGES"], 64, 84);
  heading(first, first.wide ? ["HOW MUCH", "BITCOIN", "LAST MOVED", "IN EACH YEAR"] : ["HOW MUCH BITCOIN", "LAST MOVED IN EACH YEAR"], CARD ? 178 : first.wide ? 64 : 46);
  heading(second, second.wide ? ["THE YEARS", "OVER TIME"] : ["THE YEARS OVER TIME"], second.wide ? 24 : 18);
  if (t < now) dates(first, t); dates(second, t); say(t); tell(t); under.draw(light, room); early?.draw(t, room);
  if (gliding || changing || (catching && jump.by)) ask();

  /** @param {Picture} on @param {string[]} rows @param {number} y @param {number} [tall] each line, else as its letters ask */
  function heading({ c, w, small, wide }, rows, y, tall) {
    if (small) return;
    // As wide as the picture under it, each line as tall as its letters then ask
    const long = wide ? w * 0.34 - 30 - EDGE : w - 2 * EDGE;
    for (const row of rows) { const line = tall ?? (wide ? long * 0.13 : Math.min(28, Math.max(21, (long / row.length) * 1.3))), full = wide ? Math.min(long, row.length * line * 1.2) : long; stamp(c, row, { x: EDGE, y, w: full, h: line }, { ink, cut: ground, pen: line * 0.09 }); y += line + (wide ? line * 0.2 : 4); }
  }
}

/** The years under the picture, and the date on them, which is where the finger goes. @param {Picture} on @param {number} t */
function dates({ c, sheet, small }, t) {
  if (small) return;
  const { ground, ink } = room, x = (/** @type {number} */ when) => sheet.x + ((when - FIRST) / (now - FIRST)) * sheet.w, y = sheet.y + sheet.h + 18, text = t >= now ? "Today" : new Date(time(t)).toLocaleDateString("en-GB", { month: "short", year: "numeric", timeZone: "UTC" });
  c.font = `600 13px ${FACE}`; c.textAlign = "center"; c.textBaseline = "middle";
  const long = c.measureText(text).width + 20, mid = Math.max(sheet.x + long / 2, Math.min(sheet.x + sheet.w - long / 2, x(t)));
  c.fillStyle = ink;
  years.forEach((v, i) => {
    const px = x(Math.max(FIRST, v.begins)); c.globalAlpha = 0.45; c.fillRect(px - 0.5, y - 14, 1, 5); c.globalAlpha = 0.7;
    const at = px + 17; if (i % 4 === 0 && at < sheet.x + sheet.w - 16 && Math.abs(at - mid) > long / 2 + 20) c.fillText(String(v.year), at, y + 1);
  });
  c.globalAlpha = 1; c.beginPath(); c.roundRect(mid - long / 2, y - 12, long, 24, 12); c.fill(); c.fillStyle = ground; c.fillText(text, mid, y + 0.5);
}

/** The date across the bands, thick where the picked year's bitcoin is. @param {number} t */
function cursor(t) {
  const { bands: { x, edge }, second: { c, sheet }, ink, ground } = room, y = picked(), px = Math.min(x(t), sheet.x + sheet.w - 1);
  c.fillStyle = ink; c.fillRect(px - 0.6, edge(years.length, t), 1.2, sheet.y + sheet.h - edge(years.length, t));
  if (y) { const i = years.indexOf(y), top = edge(i + 1, t), high = edge(i, t) - top; if (high > 0.5) { c.fillStyle = ground; c.fillRect(px - 3.5, top - 1.5, 7, high + 3); c.fillStyle = ink; c.fillRect(px - 2, top, 4, high); } }
}

/** Writes only what changed. @param {string} name @param {string} text */
const put = (name, text) => document.querySelectorAll(name).forEach((el) => { if (el.textContent !== text) el.textContent = text; });
const worth = (/** @type {number | null} */ v) => (v ? `One bitcoin was ${dollars(v)}.` : "Bitcoin had no price yet.");
/** How much of a year went by before bitcoin had a price, 0 to 1. The server counts what moved then as $0, so such a year has no average price, and no "times as high". @param {Vintage} y */
const unpriced = (y) => Math.max(0, Math.min(1, (clock(priced) - y.begins) / 12));
/** @param {Vintage} y */
const noPrice = (y) => { const part = unpriced(y); return part === 1 ? "no price yet" : `no price for ${part > 0.5 ? "most" : "part"} of ${y.year}`; };
/** Today's price against the average one when a year's bitcoin last moved: "1% lower", "187 times as high", or nothing when there is no telling. @param {Vintage} y */
const doing = (y) => { const { change, cost } = y; if (!y.left || change === null || !cost || unpriced(y)) return ""; const off = Math.round(Math.abs(change) * 100), times = change + 1; return !off ? "about the same" : change < 1 ? `${off}% ${change < 0 ? "lower" : "higher"}` : `${times < 10 ? times.toFixed(1) : amount(times)} times as high`; };
/** Blue or warm words, as the year itself. @param {Vintage} y */
const side = (y) => (!doing(y) || !y.change ? "" : y.change < 0 ? "under" : "over");
/** Of every 100, how many: never all or none of them while that isn't so. @param {number} part */
const percent = (part) => (part > 0 && part < 1 ? Math.max(1, Math.min(99, Math.round(part * 100))) : part * 100);
/** Two lines under each picture: the poster's say how much, the chart's what a band is, or how large it was on the finger's date. @param {number} t */
function say(t) {
  const y = picked(), today = t >= now, there = y ? at(y.supply, t, now) : 0, cost = priceAt(t);
  document.querySelectorAll(".today").forEach((b) => b.toggleAttribute("hidden", when >= now));
  if (today) {
    put(".over-time .left", ""); put(".over-time .of", "Slide sideways to go back in time.");
    const gone = years.filter((v) => !v.left).map((v) => v.year), sheet = years.reduce((s, v) => s + v.left, 0), thin = years.filter((v) => v.left && v.left < LEAST * sheet).map((v) => v.year), absent = `${missing.length ? `We can’t read ${missing.join(", ")} right now, so it isn’t here. ` : ""}${gone.length ? `All the bitcoin of ${gone.join(", ")} has moved on. ` : ""}${thin.length ? `${thin.join(", ")} would be too small to read, so we drew ${thin.length > 1 ? "them" : "it"} bigger.` : ""}`;
    put(".poster .left", !y ? `${matchMedia("(hover: hover)").matches ? "Click" : "Tap"} the year yours last moved.` : y.left ? `${whole(y.left)} bitcoin last moved in ${y.year}` : `All the bitcoin of ${y.year} has moved on`);
    // The picked year says what its colour means
    put(".poster .of", !y ? absent || "Got it in 2021 and moved it to a new wallet in 2024? Pick 2024." : !y.left ? "" : y.change === null ? "We can’t read its price right now." : unpriced(y) ? `It’s ${hue(y.change)} because bitcoin had ${noPrice(y)}.` : `It’s ${hue(y.change)} because then the price was ${Math.abs(y.change) < 0.005 ? "about the same" : `${Math.abs(y.change) < 0.05 ? "a little " : ""}${y.change < 0 ? "higher" : "lower"}`}: ${dollars(Number(y.cost))} on average, ${dollars(Number(y.cost) * (1 + y.change))} now.`);
    return;
  }
  const all = years.map((v) => at(v.supply, t, now)), big = all.indexOf(Math.max(...all));
  put(".poster .left", !y ? `${amount(all.reduce((s, v) => s + v, 0))} bitcoin existed` : there ? `${amount(there)} bitcoin last moved in ${y.year}` : `${y.year} hadn’t begun yet`);
  put(".poster .of", worth(cost));
  put(".over-time .left", !y ? `${years[big].year} was the widest band` : !there ? `${y.year} hadn’t begun yet` : t < y.ends ? `${y.year} was still filling` : `${percent(there / y.was)}% of ${y.year} was still there`);
  put(".over-time .of", !y ? `${percent(all[big] / all.reduce((s, v) => s + v, 0))}% of all bitcoin was in it.` : there && t >= y.ends ? `It ended with ${amount(y.was)}.` : "");
}

// The picked year's story, day by day. Until one is picked, the year that was the biggest of all when it ended stands as the example.
const example = ended.reduce((a, b) => (b.was > a.was ? b : a)), curve = /** @type {HTMLCanvasElement} */ ($(".curve"));
/** @type {{ year: Vintage, days: import("./data.js").Day[] } | null} */ let told = null;
/** The strong lines: how much of it is still there and what the price did since, or both on the finger's date. @param {number} t */
function tell(t) {
  if (!told) return;
  const { year, days } = told, { ground, ink } = room, day = story.draw(curve, year, days, t >= now ? Infinity : time(t), { colour: inks[years.indexOf(year)], ground, ink }), how = doing(year), then = $(".then");
  const run = year === running, tone = day ? "" : side(year);
  put(".much", `${whole(day ? day.left : year.left)}${run ? " bitcoin so far" : ` of ${amount(year.was)} ${day ? "hadn’t" : "haven’t"} moved`}`);
  put(".then", day ? `on ${date(day.time)}${day.price ? `, at ${dollars(day.price)}` : ""}` : unpriced(year) ? `Bitcoin had ${noPrice(year)}` : how && `Bitcoin’s price is ${how}${/(same|high)$/.test(how) ? " as" : " than"} when that bitcoin last moved`);
  then.classList.toggle("over", tone === "over"); then.classList.toggle("under", tone === "under");
}
/** A heading in the poster's letters, as large as the poster's own: on two lines where one would squeeze them. @param {HTMLElement} h2 @param {string} text */
function letter(h2, text) {
  if (h2.textContent !== text || !h2.querySelector("canvas")) { h2.textContent = text; h2.append(document.createElement("canvas")); }
  const canvas = /** @type {HTMLCanvasElement} */ (h2.querySelector("canvas")), w = h2.clientWidth, d = density(), high = 22, gap = 4;
  const half = text.lastIndexOf(" ", text.length / 2 + 2), rows = w < text.length * high * 0.7 && half > 0 ? [text.slice(0, half), text.slice(half + 1)] : [text], tall = rows.length * (high + gap) - gap;
  canvas.width = w * d; canvas.height = tall * d; canvas.style.height = `${tall}px`;
  const c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")); c.scale(d, d);
  rows.forEach((row, i) => stamp(c, row.toUpperCase(), { x: 0, y: i * (high + gap), w: Math.min(w, row.length * high * 1.3), h: high }, { ink: room.ink, cut: room.ground, pen: high * 0.09 }));
}
async function open() {
  const year = picked() ?? example;
  document.querySelectorAll(".years a").forEach((a) => (a.ariaCurrent = a.textContent === String(picked()?.year) ? "true" : null));
  if (told?.year !== year) {
    const { days: got } = await days(year.year, year === running);
    if (year !== (picked() ?? example)) return; // another was picked meanwhile
    told = { year, days: got };
    letter($(".lettered"), `What became of ${year.year}`);
  }
  put(".about", year === running ? `Every bitcoin that moves now is counted in ${year.year}, and no longer in the year it was in before.` : picked() ? "" : `No year ended with more bitcoin than ${year.year}.`);
  ask();
}

/** Lights the picked year and lets the others step back; done once its story is told, or why it can't be. */
function light() {
  const y = picked(), frame = performance.now(), left = soft(lit.since, 200, frame);
  lit.from = lit.to.map((v, i) => v + (lit.from[i] - v) * left); lit.to = years.map((v) => (!y || v === y ? 1 : 0)); lit.since = frame;
  $(".all").toggleAttribute("hidden", !y);
  ask();
  return open().catch((error) => { if (y === picked()) $(".about").replaceChildren(...failed(error, light)); });
}
/** A year is opened, and the same again closes it; the address remembers it. Only the first one opened is a step in history, so that one Back closes whichever is open. @param {Vintage | undefined} y */
function pick(y) {
  if (!y) return;
  if (y === picked()) return close();
  const to = new URL(location.href);
  to.searchParams.set("year", String(y.year));
  if (picked()) history.replaceState(history.state, "", to); else /** @type {any} */ (window).entryPlace.start(to.href, scrollY, { state: { opened: true } });
  light();
}
let leaving = false; // a second press before Back has happened would leave the page
function close() {
  if (!picked() || leaving) return;
  if (history.state?.opened) { leaving = true; history.back(); return; }
  const to = new URL(location.href); // the address came with its year: there's no step to go back
  to.searchParams.delete("year"); history.replaceState(history.state, "", to); light();
}
/** Every picture goes to a date. The first touch may land years away: the pictures catch up in a moment, then stay under the finger. @param {number} t @param {boolean} first */
function go(t, first) {
  const to = t > now - 0.5 ? now : Math.max(FIRST, t), frame = performance.now();
  if (first) { jump.by = when + jump.by * soft(jump.since, 220, frame) - to; jump.since = frame; }
  when = to; ask();
}

/** @param {Picture["canvas"]} canvas @param {(x: number, y: number) => number} hit which year is there @param {(y: number) => boolean} [axis] whether a tap there is on the dates */
const touched = (canvas, hit, axis = () => false) => {
  const slide = (/** @type {number} */ x, /** @type {boolean} */ first) => { const { sheet } = room.first; go(x > sheet.x + sheet.w - 14 ? now : FIRST + ((x - sheet.x) / sheet.w) * (now - FIRST), first); }; // today is easy to come back to
  finger(canvas, { slide, tap: (x, y) => (axis(y) ? slide(x, true) : pick(years[hit(x, y)])) });
};
/** @type {ReturnType<typeof first.early> | undefined} */ let early;
const under = lists({ years, ended, now, tint, inks, percent, amount, picked, unpriced, ask, pick });
measure();
touched(room.first.canvas, (x, y) => boxes.findIndex((b) => x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h));
touched(room.second.canvas, (x, y) => room.bands.hit(x, y), (y) => { const down = y - room.second.sheet.y - room.second.sheet.h; return down > 0 && down < 40; });
const along = (/** @type {number} */ x, /** @type {boolean} */ first) => told && go(Math.max(told.year === running ? told.year.begins : told.year.ends, clock(story.scale(curve, told.days).time(x))), first);
finger(curve, { slide: along, tap: (x) => along(x, true) });
document.querySelectorAll(".today").forEach((b) => b.addEventListener("click", () => go(now, true)));
addEventListener("touchstart", () => {}, { passive: true }); // Safari takes a button that appears under a slide (Today) for a hover and swallows the next tap, but not on a page that hears touches

// The same years as links, for the keyboard and screen readers
$(".years").innerHTML = years.map((y) => `<a href="?year=${y.year}">${y.year}</a>`).join("");
$(".years").onclick = (e) => { const i = [...$(".years").children].indexOf(/** @type {HTMLElement} */ (/** @type {HTMLElement} */ (e.target).closest("a"))); if (i >= 0) { e.preventDefault(); pick(years[i]); } };
// A step opens or closes a year and leaves one where one is: the place block in the head puts back where its entry was read, in the frame this one follows
onpopstate = () => {
  const top = scrollY;
  leaving = false; light();
  requestAnimationFrame(() => scrollTo({ top, behavior: "instant" }));
};
$(".all").onclick = close;
addEventListener("keydown", (e) => { if (e.key === "Escape") { if (when < now) go(now, true); else close(); } });
const millions = (/** @type {number} */ v) => (v < 1e9 ? `$${whole(v / 1e6)} million` : `$${(v / 1e9).toFixed(1)} billion`);
new ResizeObserver(() => { measure(); ask(); }).observe(room.first.canvas);
matchMedia("(prefers-color-scheme: dark)").onchange = () => { measure(); ask(); };
const opened = light(); lit.from = lit.to; draw(performance.now()); launched();
try { early = first.early(await first.read(days), { colour: inks[0], millions, now, go }); early.draw(when, room); }
catch (e) { document.querySelectorAll(".inside, .week").forEach((el) => el.setAttribute("hidden", "")); console.error("2009's own pictures could not be read:", e); }
await opened;
document.documentElement.removeAttribute("data-drawing");
