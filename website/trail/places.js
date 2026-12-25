// @ts-check
// The land's hills by name: where they stand, how much stands there, and when most of it last moved.
import { asks } from "./choices.js";
import { AGES, coins, needCoins, prices, readPrices } from "./data.js";
import { now } from "./land.js";
import { capital, dayOf, month, monthOf, monthYear, range, rangeInFull, short, shortDollars, STEP, sum, whole, yearOf } from "./words.js";

/** @typedef {import("./data.js").Coins} Coins */
/** What hills are found in: a day's coins and those of the weeks before it. A frame is one. @typedef {{ choice: Choice, day: number, complete: boolean, row: { day: number, now: Coins }, past: { day: number, now: Coins }[] }} Stand */
/** @typedef {import("./choices.js").Choice} Choice */
/** A stretch of prices, in steps, from `lo` up to `hi`: its highest at `at`, how much is `held` there and its name. @typedef {{ at: number, lo: number, hi: number, held: number, name: string, figure: string }} Place */

export const amount = (/** @type {Pick<Choice, "data">} */ { data }, /** @type {number} */ value, inFull = false) => (data === "supply" ? `${inFull ? whole(value) : short(value)} BTC` : shortDollars(value));

// ── The hills ──

/** The summits of a line of amounts: each a step taller than its neighbours, with the steps beside it that hold at least half as much. What stands under the first step is none. */
function summits(/** @type {Float64Array} */ values) {
  const order = [...values.keys()].filter((k) => k > 0 && values[k] > 0).sort((a, b) => values[b] - values[a]), taken = new Set(), found = [];
  for (const at of order) {
    if (taken.has(at) || (at > 1 && values[at] < values[at - 1]) || values[at] < (values[at + 1] ?? 0)) continue;
    let lo = at, hi = at + 1;
    while (lo > 1 && values[lo - 1] >= values[at] / 2 && !taken.has(lo - 1)) lo--;
    while (hi < values.length && values[hi] >= values[at] / 2 && !taken.has(hi)) hi++;
    for (let step = lo - 1; step <= hi; step++) taken.add(step);
    found.push({ at, lo, hi });
  }
  return found;
}

let kept = { key: "", places: /** @type {Place[]} */ ([]) };
/** The day's hills, those that hold the most first, with what last moved under $1,000, off the land's left edge (at 0). Named once their ages are in; while a hand moves through the days, not at all. */
export function placesOf(/** @type {Stand} */ stand) {
  const { choice, row } = stand, dated = row.day === stand.day && agesOn(choice, row.day), key = [row.day, row.now.close, choice.data, choice.cohort, choice.weight, dated && stand.complete].join();
  if (kept.key === key) return kept.places;
  const values = row.now[choice.data], total = sum(values), all = asks(choice).cohort === "all";
  const places = [...summits(values), { at: 0, lo: 0, hi: 1 }].map(({ at, lo, hi }) => {
    const held = sum(values, lo, hi), standing = `${amount(choice, held)} moved ${hi === 1 ? "" : "at "}${range(lo, hi)}`;
    return { at, lo, hi, held, name: !all ? capital(rangeInFull(lo, hi)) : dated ? hillName(movedIn(lo, hi, stand)) : "", figure: all ? standing : amount(choice, held) };
  }).filter(({ held }) => held > total * 0.002).sort((a, b) => b.held - a.held);
  kept = { key, places };
  return places;
}

// ── When they last moved ──

/** Whether a day's coins of every age are here, with the prices: a name needs them all. */
export const agesOn = (/** @type {Choice} */ choice, /** @type {number} */ day) => asks(choice).cohort === "all" && prices !== undefined && AGES.every(([id]) => coins(id, choice.weight, day));
/** Reads them, once a day is stood on: for the hills under the land, and for the land's own where they have names. */
export function needAges(/** @type {Choice} */ choice, /** @type {number} */ day) {
  const named = asks(choice).cohort === "all" && choice.mode === "value" && choice.data !== "unrealized_pnl";
  return Promise.all([readPrices(), ...[...new Set(["none", named ? choice.weight : "none"])].flatMap((weight) => AGES.map(([id]) => needCoins(id, weight, day)))]);
}

/**
 * When what stands from step `lo` up to `hi` last moved: the shortest stretch of days holding six tenths of it. Each age's
 * coins are laid over the days of that age when the price stood there, by how much that ground grew each week less what has
 * worn away since (evenly, before 2018). Checked against the exact set (/api/utxo-set) on 40 summits of five days: both ends
 * within 6 days for half of them, within 14 for 29, over 60 days off for three.
 */
export function movedIn(/** @type {number} */ lo, /** @type {number} */ hi, /** @type {Stand} */ stand) {
  const { choice, day } = stand;
  if (!prices || !agesOn(choice, day)) return;
  const { low, high, close } = prices, mass = new Float64Array(day + 1), grew = growthOf(lo, hi, stand), known = stand.past[0]?.day ?? Infinity;
  for (const [id, , newest, oldest] of AGES) {
    const held = sum(/** @type {Coins} */ (coins(id, choice.weight, day)).supply, lo, hi);
    if (!held) continue;
    const first = Math.max(0, day - oldest), last = day - newest, stretch = Array.from({ length: last - first + 1 }, (_, i) => first + i);
    const there = stretch.filter((at) => (low[at] ?? close[at] ?? 0) < hi * STEP && (high[at] ?? 0) >= lo * STEP), days = there.length ? there : stretch;
    const weigh = (/** @type {number} */ at) => (first >= known ? (grew.get(at) ?? 0) + 1e-3 : 1), total = days.reduce((all, at) => all + weigh(at), 0);
    for (const at of days) mass[at] += (held * weigh(at)) / total;
  }
  const all = sum(mass);
  if (!all) return;
  let [from, to] = [0, day];
  for (let end = 0, start = 0, held = 0; end <= day; end++) {
    held += mass[end];
    while (held - mass[start] >= all * 0.6) held -= mass[start++];
    if (held >= all * 0.6 && end - start < to - from) [from, to] = [start, end];
  }
  while (!mass[from] && from < to) from++;
  const { name, first, last } = nameOf(from, to, day);
  return { name, share: sum(mass, first, last + 1) / all };
}
/** A stretch of days by name, and the first and last day the name covers. */
function nameOf(/** @type {number} */ from, /** @type {number} */ to, /** @type {number} */ day) {
  if (day === now.day && from >= day - 31) return from >= day - 8 ? { name: "The past week", first: day - 8, last: day } : { name: "The past month", first: day - 31, last: day };
  const [year, end] = [yearOf(from), yearOf(to)], [start, stop] = [monthOf(from), monthOf(to)];
  /** From the first of a month (0 to 11) to the last of another. */
  const months = (/** @type {string} */ name, a = 0, b = 11) => ({ name, first: dayOf(`${year}-${String(a + 1).padStart(2, "0")}-01`), last: (b === 11 ? dayOf(`${end + 1}-01-01`) : dayOf(`${end}-${String(b + 2).padStart(2, "0")}-01`)) - 1 });
  if (year < 2011) return { ...months(`Before ${end + 1}`), first: 0 };
  if (monthYear(from) === monthYear(to)) return months(monthYear(from), start, stop);
  if (to - from <= 100) return months(`${year === end ? month(from) : monthYear(from)}–${monthYear(to)}`, start, stop);
  if (year < end) return months(`${year}–${end}`);
  return stop < 6 ? months(`Early ${year}`, 0, 5) : start > 5 ? months(`Late ${year}`, 6, 11) : start > 2 && stop < 9 ? months(`Mid ${year}`, 3, 8) : months(`${year}`);
}
/** "Mostly 2026", "Mostly the past month". */
export const mostly = (/** @type {string} */ name) => `Mostly ${name.replace(/^(The|Before|Early|Mid|Late)/, (word) => word.toLowerCase())}`;
/** A hill's name: the days it last moved in, "mostly" where they hold less than nine tenths of it. */
const hillName = (/** @type {ReturnType<typeof movedIn>} */ moved) => (!moved ? "" : moved.share < 0.9 ? mostly(moved.name) : moved.name);

/** The bitcoin that stood from step `lo` up to `hi`, week by week up to the day drawn. */
export const lifeOf = (/** @type {number} */ lo, /** @type {number} */ hi, /** @type {Stand} */ { past, row }) => [...past, row].map(({ day, now: its }) => ({ day, held: sum(its.supply, lo, hi) }));
/** How much of it came on each day and is still there. @returns {Map<number, number>} */
function growthOf(/** @type {number} */ lo, /** @type {number} */ hi, /** @type {Stand} */ stand) {
  const life = lifeOf(lo, hi, stand), byDay = new Map();
  for (let i = life.length - 1, left = 1; i > 0; i--) {
    const [before, after] = [life[i - 1], life[i]], stayed = (Math.max(0, after.held - before.held) * left) / (after.day - before.day);
    for (let day = before.day + 1; day <= after.day; day++) byDay.set(day, stayed);
    if (after.held < before.held) left *= after.held / before.held;
  }
  return byDay;
}
