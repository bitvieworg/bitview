// @ts-check
// The Midlines study, computed from the server's daily series: every line that is a middle or a model in its own right
// (the shared rule's, assets/lines), held to the price's daily close on the days the method was registered on. No DOM:
// the page's worker runs it, at a release (scripts/home.mjs), which stores what it makes with the page.

import { linesOf, bareName, fullName, inSentence, dayOf, dateOf, dated, SPAN, FROM, WHOLE } from "../assets/lines/lines.js";

export { NAMED, fullName, inSentence, bareName, PRICE, FROM, WEEK, weekOf, dateOf, dated, WHOLE } from "../assets/lines/lines.js";
/** The first day the chart shows: the first judged day, so the chart shows what the page judges. */
export const SHOWN = FROM;

/** @typedef {import("../assets/lines/lines.js").Made} Made */
/**
 * Every line Midlines holds to the price, from the names the server serves: the shared rule's lines that are a line in
 * their own right, of every span, with no rung of a ladder (a rarity level, a percentile, a Bedrock floor, the
 * Rainbow's band), since the best rung of any ladder lands on the middle by construction, and no trailing low. The
 * ranking takes the candidates among them (`candidate`); the others are measured for what the page says of them. A line the server serves twice (the
 * by-dollar median as the median capitalized price) is taken under its one name by the rule. Every line is named here:
 * one the rule can't name throws, never left out. @returns {Made[]}
 */
export function midLines(/** @type {Set<string>} */ served) {
  const made = linesOf(served).filter((m) => m.kind === "line" && m.role !== "low");
  return made.forEach(fullName), made;
}
/** The age from which coins are long-term holders', in days. */
const LONG = 150;
/**
 * Whether a line is a candidate for the ranking, by what it is (its role), never by how it fits: the cost basis of the
 * whole supply, of a class of holders by behaviour (long-term, awake, mobile) or of coins of one age past the short
 * term, a model, a power law's centre, or an average of the price over a year or longer. Not a short-term holders'
 * line, nor younger coins'.
 */
export const candidate = (/** @type {Made} */ m) => m.role === "holders" || m.role === "model" || m.role === "centre" || (m.role === "age" && /** @type {number} */ (m.days) >= LONG) || (m.role === "average" && /** @type {number} */ (m.days) >= SPAN.y);
/** The lines often quoted, which the page finds for its reader wherever they rank. */
export const KNOWN = ["true_market_mean", "realized_price", "price_sma_200w", "active_price"];
/**
 * The line the page explains with twenty blocks of money, the median of what the coins in use cost, and the prices each
 * 5% of that money was paid under but the tenth's, which is the line. A ranking with another line first goes without it.
 */
export const HALVED = "awake_median_capitalized_price", TWENTIETHS = Array.from({ length: 19 }, (_, k) => 5 * (k + 1)).filter((p) => p !== 50).map((p) => `awake_cost_basis_by_dollar_p${p}`);

// ── The days, and the method's constants, as set down ──

/** The last day judged: the method's run's, so the page shows the numbers that run was checked on. A new run moves it. */
export const TO = dayOf("2026-11-27");
const N = TO - FROM + 1, yearOf = (/** @type {number} */ day) => dateOf(day).getUTCFullYear();
/** The periods the page reads a line over, each its first and last day. @type {[string, number, number][]} */
const PERIODS = [["from 2017 to 2020", FROM, dayOf("2020-12-31")], ["from 2021 to 2024", dayOf("2021-01-01"), dayOf("2024-12-31")], ["since 2025", dayOf("2025-01-01"), TO]];
/** The calendar years judged, each its first and last day. @type {[string, number, number][]} */
const YEARS = Array.from({ length: yearOf(TO) - yearOf(FROM) + 1 }, (_, k) => { const y = yearOf(FROM) + k; return [String(y), dayOf(`${y}-01-01`), Math.min(dayOf(`${y}-12-31`), TO)]; });
/** The days in a row the price must hold a line's other side before it counts as having crossed it (a wick across isn't a crossing). */
export const HOLD = 7;
/** The days over which a line's moves are set against the price's, for how much it follows the price (its beta). */
export const FOLLOW = 30;
/** The first day read: the evening before the first judged day, and `FOLLOW` days before that for the moves. */
export const EVE = FROM - 1 - FOLLOW;
/**
 * How a line's distance from the closest is told from chance: the days redrawn in circular blocks of `BLOCK` days, about
 * the length over which the days' gaps still depend on each other (Politis and White's estimate on these days: 192 to
 * 198), the last block cut short; a line is within chance of the closest while the closest's lead over it, one-sided,
 * has a chance over `CHANCE`. Set down 2026-11-29, after a balance gate and a naming test were tried and dropped (the
 * page's method says why).
 */
const BLOCK = 200, CHANCE = 0.05;
/** From this many times a line, a gap is written as times it: in percent it's a row of digits (+999900%). */
const TIMES = 10;
/** The method's numbers the page's own words say (`data-n` there), so none is typed twice. */
export const NUMBERS = { from: String(yearOf(FROM)), long: String(LONG) };

// ── Each line, held to the price ──

/**
 * A line's numbers over the judged days, each close held against the line as it stood the evening before (a line's value
 * for a day is known only once the day is over). `score`: the mean |ln(close ÷ line)|, the ranking's; `gap`: the median
 * |close ÷ line − 1|, in percent; `above`: the share of days above it, in percent; `crossings`: the times a year the
 * price changed side of it, held `HOLD` days; `beta`: the slope of its `FOLLOW`-day log moves on the price's. A
 * candidate's alone: `periods` and `years`, the score over each; `sides`, the share of days above it in each period;
 * and but the closest's, `t`, how far the closest's lead over it is from chance (the mean of their daily |gap|
 * differences over its block-bootstrap standard error).
 * @typedef {{ score: number, gap: number, above: number, crossings: number, beta: number, periods?: number[], years?: number[], sides?: number[], t?: number }} Measured
 */
/** @typedef {Made & Measured} Row */
/** @typedef {Made & Required<Omit<Measured, "t">> & { t?: number }} Candidate a candidate's row, with everything */
/** @typedef {{ day: number, rows: Row[], unranked: Made[] }} Board the page's numbers: the last day judged, each line's, and the lines with no value on some day they read */

const median = (/** @type {ArrayLike<number>} */ a) => { const s = Float64Array.from(a).sort(), h = s.length >> 1; return s.length % 2 ? s[h] : (s[h - 1] + s[h]) / 2; };
/** A line's numbers and its daily log gaps, or null when it had no value on a day they read: every line is held to every day. */
function measure(/** @type {Float64Array} */ close, /** @type {Float64Array} */ line) {
  const g = new Float64Array(N);
  let crossed = 0, side = 0, pending = 0, up = 0, x = 0, y = 0, xx = 0, xy = 0;
  for (let j = 0; j < N; j++) {
    const d = FROM + j, eve = line[d - 1], was = line[d - 1 - FOLLOW];
    if (!(eve > 0 && was > 0)) return null;
    const now = (g[j] = Math.log(close[d] / eve)) > 0 ? 1 : -1, moved = Math.log(close[d] / close[d - FOLLOW]), followed = Math.log(eve / was);
    if (!side || now === side) (side = now), (pending = 0);
    else if (++pending === HOLD) crossed++, (side = now), (pending = 0);
    (up += +(now > 0)), (x += moved), (y += followed), (xx += moved * moved), (xy += moved * followed);
  }
  const mean = (/** @type {number} */ a, /** @type {number} */ b) => { let s = 0; for (let d = a; d <= b; d++) s += Math.abs(g[d - FROM]); return s / (b - a + 1); };
  const over = (/** @type {number} */ a, /** @type {number} */ b) => { let n = 0; for (let d = a; d <= b; d++) n += g[d - FROM] > 0 ? 1 : 0; return (100 * n) / (b - a + 1); };
  return {
    said: /** @type {Required<Omit<Measured, "t">>} */ ({
      score: mean(FROM, TO), gap: 100 * median(Array.from(g, (v) => Math.abs(Math.expm1(v)))), above: (100 * up) / N, crossings: (365.25 * crossed) / N, beta: (xy - (x * y) / N) / (xx - (x * x) / N),
      periods: PERIODS.map(([, a, b]) => mean(a, b)), years: YEARS.map(([, a, b]) => mean(a, b)), sides: PERIODS.map(([, a, b]) => over(a, b)),
    }),
    g,
  };
}
/** Lines by the score, the lowest first, two equal by id. */
const byScore = (/** @type {Row} */ a, /** @type {Row} */ b) => a.score - b.score || a.id.localeCompare(b.id);
/**
 * Each candidate's `t` against the closest: the mean of the closest's daily |gap| less its own over that mean's
 * standard error across every redraw of the days in circular blocks of `BLOCK` days, exact rather than drawn (each
 * block's sum over every start: its mean and variance, all blocks but the last full, the last cut short), negated: above
 * 0, the closest sits closer. Run at a release (scripts/home.mjs).
 */
function leads(/** @type {Candidate[]} */ them, /** @type {Float64Array[]} */ gaps) {
  const top = them.toSorted(byScore)[0], X = gaps[them.indexOf(top)], sums = new Float64Array(2 * N + 1);
  /** The mean and variance of the sums of `len` days in a row, over every start, round the days. */
  const blocks = (/** @type {number} */ len) => {
    let s = 0, ss = 0;
    for (let i = 0; i < N; i++) { const v = sums[i + len] - sums[i]; (s += v), (ss += v * v); }
    return [s / N, ss / N - (s / N) ** 2];
  };
  them.forEach((row, i) => {
    if (row === top) return;
    for (let k = 0; k < 2 * N; k++) sums[k + 1] = sums[k] + (Math.abs(X[k % N]) - Math.abs(gaps[i][k % N]));
    const m = sums[N] / N, full = Math.ceil(N / BLOCK) - 1, [m1, v1] = blocks(BLOCK), [m2, v2] = blocks(N - full * BLOCK);
    row.t = -m / (Math.sqrt(full * v1 + v2 + (full * m1 + m2 - N * m) ** 2) / N);
  });
}
/** The page's numbers, from the price and the lines, each on the server's days (NaN where it had no value). @returns {Board} */
export function board(/** @type {Float64Array} */ close, /** @type {Made[]} */ made, /** @type {(id: string) => Float64Array} */ lineOf) {
  for (let d = FROM - FOLLOW; d <= TO; d++) if (!(close[d] > 0)) throw new Error(`the price has no close on day ${d}`);
  const rows = /** @type {Row[]} */ ([]), unranked = /** @type {Made[]} */ ([]), them = /** @type {Candidate[]} */ ([]), gaps = /** @type {Float64Array[]} */ ([]);
  for (const m of made) {
    const t = measure(close, lineOf(m.id));
    if (!t) unranked.push(m);
    // (What only the candidates are shown with, the periods, years and sides, is kept for them alone.)
    else if (candidate(m)) { const row = /** @type {Candidate} */ ({ ...m, ...t.said }); rows.push(row), them.push(row), gaps.push(t.g); }
    else { const { periods, years, sides, ...shown } = t.said; rows.push({ ...m, ...shown }); }
  }
  leads(them, gaps);
  return { day: TO, rows, unranked };
}

// ── The order, and what every line is shown with ──

/** A share as every place shows it: to one decimal. */
export const percent = (/** @type {number} */ v) => `${v.toFixed(1)}%`;
/**
 * A gap as every place writes it, from `v`, the percent apart: that percent; from `TIMES` the line, how many times it
 * (38×), which the price over a line, the score and the typical gap reach.
 */
export const apart = (/** @type {number} */ v) => { const times = 1 + v / 100; return times < TIMES ? percent(v) : `${WHOLE.format(times)}×`; };
/**
 * The numbers every line is shown with, each an order for the list: what it's called, what it is, which end comes first
 * and which when turned round (`ways`), how it's written, the order (`by`, smallest first) and how long its rule is drawn
 * (`size`: a gap's square root, so the closest lines can still be told apart).
 * @type {{ name: string, what: string, ways: [string, string], said: (r: Row) => string, by: (r: Row) => number, size: (r: Row) => number }[]}
 */
export const COLUMNS = [
  // (The score is the mean log gap, said as the gap it comes to: e^x − 1, in percent.)
  { name: "Average gap", what: "How far Bitcoin stayed from the line on average.", ways: ["Closest first, as the strings hang.", "Furthest first."], said: (r) => apart(100 * Math.expm1(r.score)), by: (r) => r.score, size: (r) => Math.sqrt(r.score) },
  { name: "Typical gap", what: "Bitcoin was nearer than this on half the days and further on the other half.", ways: ["Smallest first.", "Largest first."], said: (r) => apart(r.gap), by: (r) => r.gap, size: (r) => Math.sqrt(Math.log1p(r.gap / 100)) },
  { name: "Days above", what: "The share of days Bitcoin closed above the line.", ways: ["Nearest to half first.", "Furthest from half first."], said: (r) => percent(r.above), by: (r) => Math.abs(r.above - 50), size: (r) => r.above },
  { name: "Crossings", what: `How many times a year Bitcoin crossed the line and stayed across for ${HOLD} days.`, ways: ["Most first.", "Fewest first."], said: (r) => r.crossings.toFixed(1), by: (r) => -r.crossings, size: (r) => r.crossings },
  { name: "Follows", what: `How far the line moves when Bitcoin moves 1% over ${FOLLOW} days.`, ways: ["Most first.", "Least first."], said: (r) => `${r.beta.toFixed(2).replace("-", "−")}%`, by: (r) => -r.beta, size: (r) => Math.max(0, r.beta) },
];
/** The score, as it's written everywhere. */
export const [SCORE] = COLUMNS;
/** @typedef {{ row: Row, rank: number }} Placed a line in the order */
/** Whether a row on the board is a candidate's: the board keeps the periods, years and sides for theirs alone. @param {Row} row @returns {row is Candidate} */
const ranks = (row) => row.periods !== undefined;
/** The ranking: every candidate by the score, the closest first. @returns {Placed[]} */
export const ranking = (/** @type {Row[]} */ rows) => rows.filter(ranks).sort(byScore).map((row, i) => ({ row, rank: i + 1 }));
/** The one-sided chance of a standard normal over `z` (Abramowitz and Stegun 26.2.17, within 7.5e-8). */
const beyond = (/** @type {number} */ z) => { const t = 1 / (1 + 0.2316419 * Math.abs(z)), q = (Math.exp((-z * z) / 2) / Math.sqrt(2 * Math.PI)) * t * (0.31938153 + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429)))); return z >= 0 ? q : 1 - q; };
/** Whether a lead of `t` over a line could be chance: not beyond `CHANCE`, one test on its own. */
const within = (/** @type {number | undefined} */ t) => t !== undefined && beyond(t) > CHANCE;
/** Whether a candidate is within chance of the closest, at `BLOCK`. */
export const rival = (/** @type {Row} */ row) => within(row.t);
/** What's wrong with the page's description: "" when it names the first year judged and the candidates' age. */
export const described = (/** @type {string} */ html) => {
  const said = html.match(/<meta name="description" content="([^"]*)"/)?.[1] ?? "";
  return [`since ${yearOf(FROM)}`, `${LONG} days`].filter((part) => !said.includes(part)).map((part) => `the page's description doesn't say "${part}"`).join("; ");
};
const SMALL = ["", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine"];
/**
 * What the page says of the closest line and of the method, every number from the board and only the wording fixed: its
 * place in each year alone, what its lead leaves out and how the order is made, each note a heading and its words. A note
 * the board doesn't bear out isn't said.
 */
export function words(/** @type {Omit<Board, "day">} */ { rows, unranked }) {
  const them = ranking(rows).map((p) => /** @type {Candidate} */ (p.row)), line = them[0], near = them.filter(rival).length;
  const years = YEARS.map(([year], k) => ({ year, place: 1 + them.filter((r) => r.years[k] < line.years[k]).length })), led = years.filter((y) => y.place === 1).length;
  const others = PERIODS.map(([when], k) => ({ when, top: them.reduce((a, b) => (b.periods[k] < a.periods[k] ? b : a)) })).filter((p) => p.top !== line);
  const least = PERIODS.map(([when], k) => ({ when, above: line.sides[k] })).reduce((a, b) => (Math.abs(b.above - 50) > Math.abs(a.above - 50) ? b : a));
  // (The price's own average that moves with it about as much as the line does.)
  const matched = rows.filter((r) => r.role === "average").reduce((a, b) => (Math.abs(b.beta - line.beta) < Math.abs(a.beta - line.beta) ? b : a));
  const closer = rows.filter((r) => !ranks(r) && r.score < line.score).length, first = (/** @type {string} */ said) => said[0].toUpperCase() + said.slice(1);
  /** @type {[string, string][]} */ const limits = [], from = NUMBERS.from;
  if (near) limits.push([near === 1 ? "One line is too close to call." : `${SMALL[near] ?? near} lines are too close to call.`, `When the days are shuffled, in stretches of ${BLOCK}, luck alone gives the first line as big a lead over them more than one time in ${WHOLE.format(1 / CHANCE)}. How far the two lines swing apart matters too, so a line can be too close to call while one above it isn't. The list marks them.`]);
  if (others.length) limits.push(["Other lines led for years.", others.map(({ when, top }) => `${first(when)} the closest was ${inSentence(top)}.`).join(" ")]);
  if (matched.score < line.score) limits.push(["Part of its lead comes from following the price.", `A line that moves with the price stays near it. Bitcoin's own ${bareName(matched)} moves with it about as much and stayed closer still: ${SCORE.said(matched)} away on average, against ${SCORE.said(line)}.`]);
  limits.push(["The price doesn't split evenly around it.", `${first(least.when)} Bitcoin closed above it on ${percent(least.above)} of days.`]);
  return {
    years, limits,
    title: `Closest over ${years.length} years, first in ${led || "none"} of them`,
    lede: `Take each year alone and ${led ? "another line often" : "another line always"} stayed closer. This is the orange line's place among the ${them.length} lines compared here, year by year.`,
    note: `${years.at(-1)?.year} is counted to ${dated(TO)}.`,
    method: /** @type {[string, string][]} */ ([
      ["The distance.", `Each day since ${from}, Bitcoin's closing price is set against where the line stood the evening before. A price at half the line counts as being as far away as one at twice the line. The line with the smallest average distance comes first.`],
      ["The days.", `The order is counted to ${dated(TO)}. Prices, and how far Bitcoin is from them, are today's.`],
      ["Which lines are ranked.", `What all coins cost, or those of holders grouped by how they behave, or coins ${LONG} days old or more; published models of the price; and averages of the price over a year or longer.`],
      ["The lines left out.", `Shorter averages and younger coins follow the price so quickly that they always sit near it: ${closer} of them stayed closer than the first line here. A model's upper and lower bands are out too${unranked.length ? `, and ${unranked.length} lines of very old coins with days missing` : ""}.`],
      ["When the rules were set.", "They were set after the results had been seen. Some of the published models were fitted by their authors on these same years."],
      ["What it doesn't say.", "The order describes the past. It says nothing about where the price goes next, and none of it is advice to buy or sell."],
    ]),
  };
}
/** What a reader sees of a board, to tell two apart: the ranking's places and numbers as printed, the lines too close to call, the words, and the lines left out. */
export const told = (/** @type {Omit<Board, "day">} */ b) => JSON.stringify([ranking(b.rows).map(({ row, rank }) => [row.id, rank, rival(row), ...COLUMNS.map((c) => c.said(row))]), words(b), b.unranked.map((m) => m.id)]);
