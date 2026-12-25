// @ts-check
// The ways to cut it, a section each (index.html has their order): which bands each shows, in which colors, and which of them have a name.
import { YEARS } from "./data.js";

/** `end`: the band a piece reaches up to. @typedef {{ end: number, color: string }} Band */
/** `when`: what is said of it, before "ago" or before a price. @typedef {Band & { name: string, ink: string, when?: string }} Part */
/** `table`: whose figures (data.js). `lowest`: how many of the lowest pieces the headline adds up. `form`: a picture of its own (forms.js) instead of the
 * history. `shares`: always as shares of the day's whole. `stays`: the measures it isn't known in, so that it stays with bitcoin. `priced`: there is none of it before the first price. `grouped`: a line shows which bands share a name. `lines`: the edges of all its table's bands are drawn over it.
 * @typedef {{ id: string, table: string, name: string, bands: Band[], parts: Part[], lowest?: number, worst?: boolean, form?: string, shares?: boolean, stays?: string[], lines?: boolean, priced?: boolean, grouped?: boolean, rows?: Rows }} Cut */
/** What the two sides of the rows are, left and right, and what each row `says` of its left side, in `ink` on it or in `rest` beside it. @typedef {{ on: string, off: string, left: string, right: string, says: string, ink: string, rest?: string }} Rows */

/** Even steps from one color to another. @param {string} a @param {string} b @param {number} n */
const steps = (a, b, n) => Array.from({ length: n }, (_, i) => `color-mix(in oklab, ${b} ${(i / (n - 1) * 100).toFixed(1)}%, ${a})`);
const bands = (/** @type {string[]} */ colors, from = 0) => colors.map((color, i) => ({ end: from + i, color }));

// Blue is how long, the deeper the longer; the pale ones are the short term. Green is ahead, red at a loss, the deeper the further.
const OLD = ["light-dark(#0d1a6b, #182a8c)", "light-dark(#3d66f5, #4f70ff)"], NEW = ["light-dark(#86aaff, #93b2ff)", "light-dark(#d9e4ff, #dfe8ff)"];
const LOSS = ["light-dark(#a01512, #ab1f1a)", "light-dark(#db3a33, #e34a42)"], GAIN = ["light-dark(#43bd79, #52cf88)", "light-dark(#249554, #2a9f5c)"];
const RED = "light-dark(#d5342d, #df463e)", GREEN = "light-dark(#2fa866, #3bb571)";
const LIGHT = "#fff", DARK = "#0a0a0b", REST = "light-dark(#a3a3aa, #4b4b52)", ON_REST = "light-dark(#0a0a0b, #fff)", NOW = YEARS[YEARS.length - 1];
/** The years' blues, from the deepest to a pale one that leans to water. @param {number} t 0 to 1 */
const yearly = (t) => { const [a, b, at] = t < .45 ? ["light-dark(#0b1c5e, #15307f)", "light-dark(#1f66d6, #2f7bea)", t / .45] : ["light-dark(#1f66d6, #2f7bea)", "light-dark(#c4ecf7, #d3f3fb)", (t - .45) / .55]; return `color-mix(in oklab, ${b} ${(at * 100).toFixed(1)}%, ${a})`; };

/** The page's one set of ages, the longest still lowest: where each ends among the bands of a table by age. */
const AGES = /** @type {[string, number][]} */ ([["Over 10 years", 2], ["5 to 10 years", 6], ["2 to 5 years", 9], ["1 to 2 years", 11], ["5 to 12 months", 14], ["1 to 5 months", 18], ["Under 1 month", 22]]);
/** Each age in a color of its own, the `dark` lowest ones with light words. @param {string[]} colors @param {number} dark */
const aged = (colors, dark) => AGES.map(([name, end], k) => ({ end, name, when: `${name[0].toLowerCase()}${name.slice(1)}`, color: colors[k], ink: k < dark ? LIGHT : DARK }));
const AGED = aged(Array(7).fill("var(--quiet)"), 0).map((age, k) => ({ ...age, end: k, ink: "var(--ink)" })); // (As rows.)
const SHOWS = { on: "light-dark(#ea7a12, #f58a22)", off: "light-dark(#d9d9de, #3a3a40)", left: "Shown", right: "Hidden", says: "shown", ink: DARK };
/** Bedrock's seventeen levels, the deepest first. */
const BEDROCK = ["#1b0b3b", "#2d1160", "#43178a", "#5a24b4", "#4040c8", "#2f62d9", "#2585dd", "#1aa5c9", "#1fbda0", "#3fcb72", "#7ed957", "#b9e04a", "#efe04a", "#fbc13a", "#fb9a34", "#f26a2e", "#d93a2b"];
/** Pieces that are each one band. */
const both = (/** @type {Part[]} */ parts) => ({ bands: parts, parts });

/** @type {Cut[]} */
export const CUTS = [
  // Uncut it has no color, as colors tell pieces apart: only the lines between its ages, for what is to come.
  { id: "all", table: "age", name: "All of it", lines: true, bands: [{ end: 22, color: "var(--whole)" }], parts: [{ end: 22, name: "All of it", color: "var(--whole)", ink: "var(--on-whole)" }] },
  { id: "term", table: "age", name: "Long or short term", bands: [...bands(steps(OLD[0], OLD[1], 15)), ...bands(steps(NEW[0], NEW[1], 8), 15)],
    parts: [{ end: 14, name: "Long term", when: "150 days or more", color: OLD[1], ink: LIGHT }, { end: 22, name: "Short term", when: "under 150 days", color: NEW[0], ink: DARK }] },
  { id: "profit", table: "gain", name: "Ahead or at a loss", worst: true, bands: [...bands(steps(LOSS[0], LOSS[1], 6)), ...bands(steps(GAIN[0], GAIN[1], 6), 6)],
    parts: [{ end: 5, name: "At a loss", when: "above", color: LOSS[1], ink: LIGHT }, { end: 11, name: "Ahead", when: "below", color: GAIN[0], ink: DARK }] },
  // The layers of the ground, the darkest the longest still: the blues stand right above.
  { id: "age", table: "age", name: "Age", ...both(aged(["light-dark(#2a1206, #4a2410)", "light-dark(#5a2a0c, #6b3512)", "light-dark(#8a4616, #96501c)", "light-dark(#b56a24, #c07a30)", "light-dark(#d79a4c, #dca45c)", "light-dark(#ebc487, #eccb95)", "light-dark(#f6e4c4, #f5e6cb)"], 3)) },
  // Violet is how much an address holds, the deeper the more.
  { id: "size", table: "size", name: "Size of address", lowest: 2, ...both([
    { end: 1, name: "Over 10,000", when: "over 10,000", color: "light-dark(#3f0f5c, #4d1670)", ink: LIGHT }, { end: 2, name: "1,000–10,000", when: "1,000 to 10,000", color: "light-dark(#6d23a0, #7a2cb0)", ink: LIGHT },
    { end: 3, name: "100–1,000", when: "100 to 1,000", color: "light-dark(#9747cf, #a052da)", ink: LIGHT }, { end: 4, name: "10–100", when: "10 to 100", color: "light-dark(#bb7fe6, #c088ea)", ink: DARK },
    { end: 5, name: "1–10", when: "1 to 10", color: "light-dark(#d9b3f4, #dab6f4)", ink: DARK }, { end: 6, name: "Under 1 bitcoin", when: "under 1", color: "light-dark(#efdffb, #f0e2fb)", ink: DARK },
  ]) },
  // The blues of the ages again, for the part of each that is awake.
  { id: "awake", table: "awake", name: "In use or at rest", lowest: 7, ...both([...aged(["light-dark(#0d1a6b, #1b2f9c)", "light-dark(#1a31a8, #2844c9)", "light-dark(#2145e6, #3b60ff)", "light-dark(#4169f0, #5174f7)", "light-dark(#7a9cfb, #829ffc)", "light-dark(#a9c3ff, #afc6ff)", "light-dark(#d3e0ff, #dbe5ff)"], 4), { end: 23, name: "At rest", color: REST, ink: ON_REST }]) },
  // The kinds of address, the newest lowest, the older the paler. Gray is none.
  { id: "kind", table: "kind", name: "Kind of address", lowest: 2, ...both([
    { end: 1, name: "bc1q… address", when: "At addresses starting with bc1q, in use since 2017", color: "light-dark(#07555b, #0c6a70)", ink: LIGHT }, { end: 3, name: "bc1p… address", when: "At addresses starting with bc1p, in use since 2021", color: "light-dark(#023136, #033d42)", ink: LIGHT },
    { end: 4, name: "3… address", when: "At addresses starting with 3, in use since 2012", color: "light-dark(#1c9aa0, #22a4a9)", ink: DARK }, { end: 5, name: "1… address", when: "At addresses starting with 1, the first kind there was", color: "light-dark(#8ed6d6, #93dbda)", ink: DARK },
    { end: 6, name: "No address", when: "Paid straight to a key, without an address, as the first bitcoin was", color: REST, ink: ON_REST },
  ]) },
  // How much each address holds once more, counted in addresses: gold, as its neighbours are violet.
  { id: "few", table: "few", name: "Big and small addresses", form: "tiles", stays: ["cost", "worth"], ...both([
    { end: 0, name: "Under 0.001", when: "less than 0.001 bitcoin", color: "light-dark(#fff1bf, #fff0b8)", ink: DARK }, { end: 1, name: "0.001–0.01", when: "0.001 to 0.01 bitcoin", color: "light-dark(#f7d45c, #f6d566)", ink: DARK },
    { end: 2, name: "0.01–0.1", when: "0.01 to 0.1 bitcoin", color: "light-dark(#dba81a, #e0b02a)", ink: DARK }, { end: 3, name: "0.1–1", when: "0.1 to 1 bitcoin", color: "light-dark(#a37508, #ad7e12)", ink: LIGHT },
    { end: 4, name: "1 or more", when: "1 bitcoin or more", color: "light-dark(#5c3f00, #6b4a04)", ink: LIGHT },
  ]) },
  { id: "satoshi", table: "satoshi", name: "Satoshi’s coins", shares: true, stays: ["cost"], ...both([
    { end: 0, name: "Satoshi’s", when: "Likely mined by Satoshi in Bitcoin’s first year, and never moved", color: "light-dark(#ea7a12, #f58a22)", ink: DARK }, { end: 1, name: "Everyone else’s", when: "Mined by everyone else", color: REST, ink: ON_REST },
  ]) },
  // The new bitcoin of every four years, the oldest lowest, and what is still to be made.
  { id: "come", table: "come", name: "Still to come", form: "halves", stays: ["cost", "worth"], ...both([
    ...steps("light-dark(#2145e6, #3b60ff)", "light-dark(#b9cdff, #c6d6ff)", 5).map((color, k) => ({ end: k, name: ["2009–2012", "2012–2016", "2016–2020", "2020–2024", "2024–2028"][k], when: "", color, ink: k < 2 ? LIGHT : DARK })),
    { end: 5, name: "Still to come", when: "", color: "var(--quiet)", ink: "var(--ink)" },
  ]) },
  { id: "losing", table: "losing", name: "Who is at a loss", form: "rows", priced: true, rows: { on: RED, off: GREEN, left: "At a loss", right: "Ahead", says: "at a loss", ink: LIGHT, rest: DARK }, ...both(AGED) },
  // All of it by what it cost, the cheapest lowest: a tenth, up to a quarter, a half, three quarters, all.
  { id: "prices", table: "prices", name: "Price it last moved at", form: "costs", priced: true, stays: ["cost", "worth"], ...both([.1, .25, .5, .75, 1].map((end) => ({ end, name: "$66,900–88,900", when: "", color: "var(--quiet)", ink: "var(--ink)" }))) },
  // A layer a year, the deeper the older; the last three years by themselves.
  { id: "year", table: "year", name: "Year it last moved", bands: YEARS.map((_, i) => ({ end: i, color: yearly(i / (YEARS.length - 1)) })),
    parts: [[2009, 2009], [2010, 2012], [2013, 2016], [2017, 2020], [2021, NOW - 3], [NOW - 2, NOW - 2], [NOW - 1, NOW - 1], [NOW, NOW]].map(([from, to]) => ({ end: to - 2009, name: from === to ? String(to) : `${from}–${to}`, when: from === to ? `in ${to}` : `from ${from} to ${to}`, color: yearly(((from + to) / 2 - 2009) / (YEARS.length - 1)), ink: to < 2021 ? LIGHT : DARK })) },
  { id: "piece", table: "piece", name: "Size of each piece", form: "flows", ...both([
    { end: 0, name: "Under 0.00001", when: "under 0.00001 bitcoin", color: "light-dark(#efdffb, #f0e2fb)", ink: DARK }, { end: 1, name: "0.00001–0.01", when: "0.00001 to 0.01 bitcoin", color: "light-dark(#d9b3f4, #dab6f4)", ink: DARK },
    { end: 2, name: "0.01–1", when: "0.01 to 1 bitcoin", color: "light-dark(#bb7fe6, #c088ea)", ink: DARK }, { end: 3, name: "1–100", when: "1 to 100 bitcoin", color: "light-dark(#8f3fc8, #9a4ad6)", ink: LIGHT }, { end: 4, name: "Over 100", when: "over 100 bitcoin", color: "light-dark(#3f0f5c, #5a1b84)", ink: LIGHT },
  ]) },
  { id: "key", table: "key", name: "Key in the open", lowest: 2, shares: true, stays: ["cost"], ...both([
    { end: 0, name: "Always shown", when: "Kept in a way that shows the public key from the start", color: "light-dark(#a8470a, #b9520f)", ink: LIGHT }, { end: 1, name: "Shown once", when: "At addresses that have paid before, which showed their public key", color: "light-dark(#ea7a12, #f58a22)", ink: DARK },
    { end: 2, name: "Still hidden", when: "At addresses that haven’t shown their public key", color: REST, ink: ON_REST },
  ]) },
  // The same estimate, seen age by age.
  { id: "stirs", table: "stirs", name: "Each age in use", form: "rows", rows: { on: "light-dark(#3d66f5, #4f70ff)", off: "light-dark(#d3dcf7, #20284a)", left: "In use", right: "At rest", says: "in use", ink: LIGHT }, ...both(AGED) },
  // Rose, the deeper the longer it has sat still. The gray would sit still.
  { id: "mobile", table: "mobile", name: "What would move again", lowest: 7, form: "squares", ...both([...aged(["light-dark(#3d0522, #560a31)", "light-dark(#6b0d3c, #86164d)", "light-dark(#9c1656, #b01f64)", "light-dark(#d42c78, #dc3c84)", "light-dark(#ec6ba2, #ee78aa)", "light-dark(#f6a5c6, #f5adca)", "light-dark(#fcd9e7, #fadfea)"], 4), { end: 23, name: "Would sit still", color: REST, ink: ON_REST }]) },
  { id: "entry", table: "entry", name: "Cheap or expensive when it moved", priced: true, ...both([
    { end: 0, name: "Cheap", when: "at or under the average price paid for bitcoin up to that day", color: "light-dark(#f2b90c, #f6c526)", ink: DARK }, { end: 1, name: "Expensive", when: "above the average price paid for bitcoin up to that day", color: "light-dark(#3a2c6e, #54439a)", ink: LIGHT }, { end: 2, name: "Before prices", when: "before bitcoin had a price", color: REST, ink: ON_REST },
  ]) },
  // Ten steps of loss, fifteen of gain, the deeper the further. (What is said of a piece is its price then against the price now: up 100% since is half of it.)
  { id: "steps", table: "steps", name: "How far ahead or at a loss", form: "bars", priced: true, bands: [...bands(steps(LOSS[0], LOSS[1], 10)), ...bands(steps(GAIN[0], GAIN[1], 15), 10)],
    parts: [[4, "Down over 50%", "at more than twice"], [7, "Down 20–50%", "25% to 100% above"], [9, "Down to 20%", "up to 25% above"], [11, "Up to 20%", "up to 17% below"], [19, "Up 20–100%", "17% to 50% below"], [21, "Up 100–300%", "at 25% to 50% of"], [23, "Up 300–1,000%", "at 9% to 25% of"], [24, "Up over 1,000%", "at less than 9% of"]].map(([end, name, when], k) => { const down = k < 3; return { end: Number(end), name: String(name), when: String(when), color: down ? steps(LOSS[0], LOSS[1], 3)[k] : steps(GAIN[0], GAIN[1], 5)[k - 3], ink: down ? LIGHT : DARK }; }) },
  { id: "both", table: "both", name: "Long and short term, ahead or at a loss", form: "square", priced: true, ...both([
    { end: 0, name: "Long: at a loss", when: "Long term and at a loss", color: LOSS[0], ink: LIGHT }, { end: 1, name: "Long: ahead", when: "Long term and ahead", color: GAIN[1], ink: DARK }, { end: 2, name: "Short: at a loss", when: "Short term and at a loss", color: "light-dark(#ee6a62, #f07a72)", ink: DARK }, { end: 3, name: "Short: ahead", when: "Short term and ahead", color: "light-dark(#7fdba6, #8ae3b0)", ink: DARK },
  ]) },
  // Every level its own color, as the ground is colored on a map of the deep: violet and blue under the floor, then green, yellow and red the higher the price stood.
  { id: "bedrock", table: "bedrock", name: "How low the price stood", lowest: 2, grouped: true, bands: [...bands(BEDROCK), { end: 17, color: REST }],
    parts: [[4, "Deep bedrock", "on a day with more bitcoin at a loss than on 99 of every 100 days before it", LIGHT], [6, "Bedrock", "on a day with more bitcoin at a loss than on 95 of every 100 days before it", LIGHT], [8, "Very low", "when under 20% of what was bought above bedrock was ahead", DARK], [10, "Low", "when 20% to 40% of what was bought above bedrock was ahead", DARK], [12, "Middle", "when 40% to 60% of what was bought above bedrock was ahead", DARK], [14, "High", "when 60% to 80% of what was bought above bedrock was ahead", DARK], [16, "Very high", "when over 80% of what was bought above bedrock was ahead", LIGHT], [17, "Before 2013", "before there were enough days to tell", ON_REST]].map(([end, name, when, ink], k) => ({ end: Number(end), name: String(name), when: String(when), color: k < 7 ? BEDROCK[Number(end) - 1] : REST, ink: String(ink) })) },
  { id: "again", table: "again", name: "At addresses used again", lowest: 2, stays: ["cost"], ...both([
    { end: 0, name: "Spent from again", when: "At addresses that were paid and have paid more than once", color: "light-dark(#8f1238, #a51a45)", ink: LIGHT }, { end: 1, name: "Paid again", when: "At addresses that were paid more than once", color: "light-dark(#f4617f, #f77590)", ink: DARK }, { end: 2, name: "Used once", when: "At addresses paid only once", color: REST, ink: ON_REST },
  ]) },
  { id: "keykind", table: "keykind", name: "Which kinds show their key", form: "rows", stays: ["cost"], rows: SHOWS, ...both(["bc1q… address", "bc1p… address", "3… address", "1… address", "No address"].map((name, k) => ({ end: k, name, when: k < 4 ? `at addresses starting with ${name.split("…")[0]}` : "paid straight to a key", color: "var(--quiet)", ink: "var(--ink)" }))) },
  { id: "keysize", table: "keysize", name: "Do big addresses show their key", form: "rows", stays: ["cost"], rows: SHOWS, ...both([["Over 10,000", "over 10,000"], ["1,000–10,000", "1,000 to 10,000"], ["100–1,000", "100 to 1,000"], ["10–100", "10 to 100"], ["1–10", "1 to 10"], ["Under 1 bitcoin", "under 1"]].map(([name, when], k) => ({ end: k, name, when: `at addresses that hold ${when} bitcoin`, color: "var(--quiet)", ink: "var(--ink)" }))) },
  // Names, so colors far apart. In the order of how much each has made.
  { id: "pools", table: "pools", name: "Which pool made it", shares: true, stays: ["cost", "worth"], ...both([["F2Pool", "#2f6df6", LIGHT], ["AntPool", "#17a673", DARK], ["BTC Guild", "#f0b429", DARK], ["Braiins", "#d6336c", LIGHT], ["Other pools", "light-dark(#d9d2c5, #cfc7b8)", DARK], ["Not known", REST, ON_REST]].map(([name, color, ink], end) => ({ end, name, when: "", color, ink }))) },
];
