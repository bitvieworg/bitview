// @ts-check
// The land: how much stands at each price on each day, how high that is drawn, and where it falls on the screen.
import { COMPARED, asks, togetherOf } from "./choices.js";
import { arrivals, coins, prices } from "./data.js";
import { STEP, clamp, dayOf } from "./words.js";

/** @typedef {import("./choices.js").Choice} Choice */
/** @typedef {import("./data.js").Coins} Coins */
/**
 * A day's row of the land, a bin a step of $1,000 from $1,000 up: `amounts` in the measure (a change's: less what stood there
 * before), `heights` as drawn, `tints` its colours' heights, the day's most at 1.
 * @typedef {{ day: number, now: Coins, before: Coins | undefined, data: string, amounts: Float64Array, most: number, heights: Float32Array, tints: Float32Array, drawnFor: string }} Row
 */
/**
 * Where the land stands on the screen, in CSS px: bin 0 of the last day at `left`, `base`; a bin further `binX`, `binY`; a day
 * later `dayX`, `dayY`; the day's most `tall` high. `floor` is the foot of the screen's land, lower than `base` for a change seen
 * flat, as what left hangs under it. `fine` is what a hairline of the drawing is worth, `posts` what the board stands on behind the land.
 * @typedef {{ flat: boolean, left: number, base: number, floor: number, binX: number, binY: number, dayX: number, dayY: number, tall: number, bins: number, last: number, fine: number, posts: import("./lettering.js").Box[] }} Layout
 */
/**
 * What is drawn: the day it stands on, its row, all coins' row that day when it is drawn for some, the ages shown together, and
 * the days before it, oldest first, as far back as they are read (`complete`: to 2018), over so many `bins`, the day's own ending
 * at `reach`.
 * @typedef {{ choice: Choice, day: number, price: number, row: Row, all: Row | undefined, together: { age: number, coins: Coins }[] | undefined, past: Row[], from: number, complete: boolean, most: number, bins: number, reach: number, layout: Layout }} Frame
 */
/** The room the lettering leaves the land. @typedef {{ width: number, height: number, top: number, right: number, bottom: number, left: number, alignX: number, alignY: number, fine: number, posts?: import("./lettering.js").Box[] }} Room */

/** The first day drawn. */
export const FIRST = dayOf("2018-01-01");
const WEEK = 7;
/** The last day there is, and the price then: this second's. */
export const now = { day: 0, price: 0 };
/** The days drawn behind the one shown: one a week. */
export const weeks = () => Array.from({ length: Math.ceil((now.day - FIRST) / WEEK) }, (_, i) => FIRST + i * WEEK);
export const priceOn = (/** @type {Pick<Coins, "day" | "close">} */ { day, close }) => (day === now.day && now.price ? now.price : close);

/** What each day of a choice takes from the server: its coins, all coins for the scale, and both a while before for a change. @returns {[cohort: string, weight: string, day: number][]} */
export function needs(/** @type {Choice} */ choice, /** @type {number} */ day) {
  const { cohort, weight } = asks(choice), since = COMPARED[choice.mode];
  return (cohort === "all" ? ["all"] : [cohort, "all"]).flatMap((which) => (since ? [day, day - since] : [day]).map((at) => /** @type {[string, string, number]} */ ([which, weight, at])));
}
export const ready = (/** @type {Choice} */ choice, /** @type {number} */ day) => needs(choice, day).every((need) => coins(...need));

/** A share of the most as a height: compressed, so small amounts stay in sight. */
export const rise = (/** @type {number} */ share) => Math.log1p(24 * share) / Math.log1p(24);
/** The share a height stands for. */
export const fall = (/** @type {number} */ height) => Math.expm1(height * Math.log1p(24)) / 24;

// ── The rows ──

/** @type {Map<string, Row>} */
const rows = new Map();
/** @returns {Row | undefined} */
function rowOf(/** @type {string} */ cohort, /** @type {Choice} */ { data, mode, weight }, /** @type {number} */ day) {
  const since = COMPARED[mode], here = coins(cohort, weight, day), before = since ? coins(cohort, weight, day - since) : undefined;
  if (!here || (since && !before)) return;
  const key = `${cohort}:${day}`, kept = rows.get(key);
  if (kept?.now === here && kept.before === before && kept.data === data) return kept;
  const from = here[data], less = before?.[data], amounts = new Float64Array(Math.max(from.length, less?.length ?? 0, 2) - 1);
  let most = 0;
  for (let bin = 0; bin < amounts.length; bin++) {
    const amount = less ? (from[bin + 1] ?? 0) - (less[bin + 1] ?? 0) : Math.abs(from[bin + 1] ?? 0);
    amounts[bin] = amount;
    most = Math.max(most, Math.abs(amount));
  }
  const row = { day, now: here, before, data, amounts, most, heights: new Float32Array(0), tints: new Float32Array(0), drawnFor: "" };
  rows.set(key, row);
  return row;
}
/** Gives a row its heights, under the land's most, and its tints, under its own day's. */
function dress(/** @type {Row} */ row, /** @type {number} */ most, /** @type {number} */ ofDay, /** @type {number} */ bins) {
  const key = `${most}:${ofDay}:${bins}`;
  if (row.drawnFor === key) return row;
  row.drawnFor = key;
  row.heights = new Float32Array(bins);
  row.tints = new Float32Array(bins);
  for (let bin = 0; bin < Math.min(bins, row.amounts.length); bin++) {
    const amount = row.amounts[bin], size = Math.abs(amount);
    if (!size) continue;
    row.heights[bin] = Math.sign(amount) * rise(size / most);
    row.tints[bin] = rise(Math.min(1, size / ofDay));
  }
  return row;
}

/** The land's whole extent under a choice, whatever the day shown: its frame stands still as the days move. */
let extent = { key: "", most: 1, bins: 1, past: /** @type {(Row | undefined)[]} */ ([]), reach: /** @type {number[]} */ ([]) };
function measure(/** @type {Choice} */ choice) {
  const key = [arrivals, now.day, Math.ceil(now.price / STEP), choice.data, choice.mode, choice.weight, choice.cohort].join();
  if (extent.key === key) return extent;
  const { cohort } = asks(choice), days = weeks(), alls = [...days, now.day].map((day) => rowOf("all", choice, day));
  /** @type {number[]} */
  const reach = [];
  let most = 0, highest = 1;
  for (const row of alls) {
    if (row) (most = Math.max(most, row.most)), (highest = Math.max(highest, reachOf(row.now)));
    reach.push(highest);
  }
  most ||= 1;
  const past = days.map((day, i) => {
    const row = rowOf(cohort, choice, day), all = alls[i];
    return row && all && dress(row, most, all.most, highest);
  });
  return (extent = { key, most, bins: highest, past, reach });
}
/** How many bins a day's coins and price reach. */
const reachOf = (/** @type {Coins} */ day) => Math.max(day.reach, Math.ceil(priceOn(day) / STEP));

/** What to draw for a day; while its coins aren't here, as a hand moves through the days, on the nearest week's. @returns {Omit<Frame, "layout"> | undefined} */
export function standing(/** @type {Choice} */ choice, /** @type {number} */ day) {
  const { most, bins, past, reach } = measure(choice), { cohort, weight } = asks(choice), count = clamp(Math.ceil((day - FIRST) / WEEK), 0, past.length);
  const near = ready(choice, day) ? day : past.reduce((best, row) => (row && Math.abs(row.day - day) < Math.abs(best - day) ? row.day : best), Infinity);
  const row = Number.isFinite(near) ? rowOf(cohort, choice, near) : undefined, all = row && rowOf("all", choice, near);
  if (!row || !all) return;
  const own = reachOf(all.now), upTo = choice.dimension === "2d" ? Math.min(bins, Math.max(own, reach[count - 1] ?? 1)) : bins;
  dress(row, most, all.most, bins);
  dress(all, most, all.most, bins);
  let from = count;
  while (from > 0 && past[from - 1]) from--;
  const parts = togetherOf(choice)?.map(({ cohort: which, age }) => ({ age, coins: coins(which, weight, near) }));
  return {
    choice: { ...choice }, day, price: near === day ? priceOn(all.now) : (prices?.close[day] ?? all.now.close), row, all: cohort === "all" ? undefined : all,
    together: parts?.every((part) => part.coins) ? /** @type {any} */ (parts) : undefined,
    past: /** @type {Row[]} */ (past.slice(from, count)), from, complete: from === 0, most, bins: upTo,
    // (The day's own prices end at a round one.)
    reach: clamp(Math.ceil((own + 1) / 10) * 10 - 1, 9, upTo),
  };
}

let crested = { key: "", crest: new Float32Array(0) };
/** The highest of what is drawn at each price: the day's land and, unless they are put away, the years behind. */
export function crestOf(/** @type {Omit<Frame, "layout">} */ { choice, past, row, bins }) {
  const key = [choice.past, row.day, row.drawnFor, row.now.close, row.data, past.length, past[0]?.day, bins].join();
  if (crested.key === key) return crested.crest;
  const crest = row.heights.slice(0, bins);
  if (choice.past === "on") for (const { heights } of past) for (let bin = 0; bin < bins; bin++) if (heights[bin] > crest[bin]) crest[bin] = heights[bin];
  crested = { key, crest };
  return crest;
}

// ── Where it stands ──

/** How deep the years run, of the land's whole width. */
const YEARS = 0.37;
/** The land's own proportions, fitted to the room there is. @returns {Layout} */
export function layoutOf(/** @type {{ choice: Choice, bins: number }} */ { choice: { dimension, mode }, bins }, /** @type {Room} */ room) {
  const signed = mode !== "value", width = room.width - room.left - room.right, height = room.height - room.top - room.bottom, common = { bins, last: now.day, fine: room.fine, posts: room.posts ?? [] };
  if (dimension === "2d") {
    const tall = Math.max(55, height) * (signed ? 0.5 : 1), floor = room.height - room.bottom;
    return { ...common, flat: true, left: room.left, base: floor - (signed ? tall : 0), floor, binX: width / bins, binY: 0, dayX: 0, dayY: 0, tall };
  }
  // (Where the room is taller than the land seen from the side, it is seen from higher up. Corners, for a land one wide: the
  // first day and the last at the cheapest price and the dearest, and the first day's height.)
  const slope = clamp(height / width, 1 / Math.sqrt(3), 1.4), peak = (signed ? 0.108 : 0.217) * slope * Math.sqrt(3), prices = 1 - YEARS;
  const xs = [-YEARS, prices - YEARS, 0, prices], ys = [-YEARS * slope, -slope, 0, -prices * slope, -YEARS * slope - peak];
  const left = Math.min(...xs), top = Math.min(...ys), wide = Math.max(...xs) - left, high = Math.max(...ys) - top, size = Math.max(55, Math.min(width / wide, height / high));
  const base = room.top + (height - high * size) * room.alignY - top * size, days = Math.max(1, now.day - FIRST);
  return { ...common, flat: false, left: room.left + (width - wide * size) * room.alignX - left * size, base, floor: base, binX: (size * prices) / bins, binY: (-size * prices * slope) / bins, dayX: (size * YEARS) / days, dayY: (size * YEARS * slope) / days, tall: size * peak };
}
/** Where a height at a bin (or between two) stands on a day. */
export const place = (/** @type {Layout} */ at, /** @type {number} */ day, /** @type {number} */ bin, height = 0) => ({ x: at.left + bin * at.binX + (day - at.last) * at.dayX, y: at.base + bin * at.binY + (day - at.last) * at.dayY - height * at.tall });
/** The bin a price falls at, whole ones at its lower edge. */
export const binOf = (/** @type {number} */ price) => price / STEP - 1;

/** The amounts to mark up the side of the land, the largest first, no two nearer than `gap` px. */
export function marks(/** @type {Frame} */ { most, layout: { tall } }, /** @type {number} */ gap) {
  const found = [], least = gap / tall;
  for (let power = Math.floor(Math.log10(most)), above = Infinity; power > Math.log10(most) - 12; power--) {
    for (const digit of [5, 2, 1]) {
      const amount = digit * 10 ** power, height = rise(amount / most);
      if (amount > most || height > 0.92 || height < Math.max(0.1, least) || above - height < Math.max(0.2, least)) continue;
      found.push({ amount, height: (above = height) });
    }
  }
  return found;
}
