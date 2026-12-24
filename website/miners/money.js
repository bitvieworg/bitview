// @ts-check
// The money: who pays the miners, the coins made with each block or the people who send payments; and what some miners never claimed.
import { poolNames } from "/assets/pools/names.js";
import * as data from "./data.js";
import { dated } from "/modules/bitview-charts/dates.js";
import { el, grouped, pct, plural, poolHref, reading, reads } from "./kit.js";

const cents = (/** @type {number} */ v) => (v < 1 ? `${Math.round(v * 100)} cents` : `$${v.toFixed(v < 10 ? 2 : 0)}`);
/** The year each halving era began. */
const ERAS = [2009, 2012, 2016, 2020, 2024, 2028];

/** Who pays the miners, over the past year and in each halving era. */
export async function pays() {
  const { fees, coins, payments, eras } = await data.paid();
  const row = (/** @type {string} */ label, /** @type {number} */ share, cls = "") => el("li", { className: cls }, el("span", {}, label), el("span", { className: "fill", role: "img", ariaLabel: `${pct(share, 1)} from fees` }, el("i", { style: { "--share": share } })), el("strong", {}, pct(share, 1)));
  return [el("h2", {}, `Miners get about ${cents(fees / payments)} in fees for each payment, and about ${cents(coins / payments)} in new coins.`),
    el("div", { className: "panel edge" }, el("p", { className: "reading one" }, el("span", { className: "key fees" }, "paid by fees"), el("span", { className: "key coins" }, "paid in new coins")),
      el("ol", { className: "eras" }, eras.map((share, i) => row(i === eras.length - 1 ? `${ERAS[i]} to now` : `${ERAS[i]} to ${ERAS[i + 1]}`, share)), row("Past year", fees / (fees + coins), "now"))),
    el("p", { className: "sub" }, `On average over the past year, for an estimated ${grouped(Math.round(payments / 1e6))} million payments. Fees and new coins are both counted in dollars, at the price when each block was found. Every four years or so the new coins halve; each row but the last is one of those eras.`)];
}

/** Every block whose miner claimed less than it was owed: a dot by its day and its sum, read by touch, and the five largest. */
export async function unclaimed() {
  const [nameOf, lostOn, lost, counts] = await Promise.all([poolNames(), data.get("/api/series/unclaimed_rewards/day1"), data.get("/api/series/unclaimed_rewards_cumulative/height/latest"), data.get("/api/series/block_count_cumulative/day1")]), heights = /** @type {number[]} */ (counts.data), tip = /** @type {number} */ (heights.at(-1));
  const dayStart = (/** @type {number} */ d) => (d <= counts.start ? 0 : (heights[d - 1 - counts.start] ?? tip));
  // (Only the days with a reward left unclaimed are read block by block; days less than a difficulty period apart are read together.)
  /** @type {[number, number][]} */
  const ranges = [];
  // (Only the days before genesis have no total: a gap after the first total is an error, not a zero.)
  let begun = false;
  /** @type {(number | null)[]} */ (lostOn.data).forEach((dayLost, i) => {
    if (dayLost == null && begun) throw new Error(`miners: unclaimed_rewards/day1 has no total at day ${lostOn.start + i}`);
    begun ||= dayLost != null;
    if (!dayLost) return;
    const from = dayStart(lostOn.start + i), to = dayStart(lostOn.start + i + 1), last = ranges.at(-1);
    if (last && from - last[1] <= 2016) last[1] = to;
    else ranges.push([from, to]);
  });
  const lefts = await Promise.all(ranges.map(([from, to]) => data.byHeight("unclaimed_rewards", from, to)));
  const blocks = lefts.flatMap((left, r) => /** @type {number[]} */ (left).flatMap((btc, i) => (btc ? [{ height: ranges[r][0] + i, btc }] : [])));
  /** @type {Map<number, Promise<string>>} */
  const finders = new Map();
  const finder = (/** @type {number} */ height) => finders.get(height) ?? /** @type {Promise<string>} */ (finders.set(height, data.get(`/api/series/block_pool/height?start=${height}&end=${height + 1}`).then((r) => r.data[0])).get(height));
  const by = (/** @type {string} */ slug, /** @type {number} */ height) => (slug === "unknown" ? "no known pool" : el("a", { href: poolHref(slug) }, nameOf(slug, height)));
  const dayOf = (/** @type {number} */ height) => {
    let low = 0, high = heights.length - 1;
    while (low < high) {
      const middle = (low + high) >> 1;
      if (heights[middle] > height) high = middle;
      else low = middle + 1;
    }
    return counts.start + low;
  };
  const days = counts.start + heights.length, HIGH = 9.5, spots = blocks.map((b) => ({ ...b, day: dayOf(b.height), x: dayOf(b.height) / days, y: 1 - Math.log10(Math.max(1, Math.round(b.btc * 1e8))) / HIGH }));
  const canvas = el("canvas", {}), ring = el("i", { className: "ring", hidden: true }), plot = el("div", { className: "dots" }, [[1e9, "10 BTC"], [1e6, "0.01 BTC"], [1e3, "1,000 sats"], [1, "1 sat"]].map(([sats, label]) => el("span", { style: { top: `${(1 - Math.log10(Number(sats)) / HIGH) * 100}%` } }, String(label))), canvas, ring), line = reading();
  let wide = 0;
  const paint = () => {
    const d = devicePixelRatio || 1, g = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), tall = plot.clientHeight;
    wide = plot.clientWidth;
    (canvas.width = wide * d), (canvas.height = tall * d), g.scale(d, d), (g.fillStyle = getComputedStyle(plot).color), (g.globalAlpha = 0.6);
    for (const s of spots) g.beginPath(), g.arc(s.x * wide, s.y * tall, 2.5, 0, 7), g.fill();
  };
  new ResizeObserver(() => plot.clientWidth !== wide && paint()).observe(plot);
  const rest = () => line.replaceChildren(el("span", {}, "Each dot is a block, the higher the more it left. Touch one to read it."));
  rest();
  reads(plot, { label: "Blocks that left coins unclaimed, by date", count: () => spots.length, start: () => spots.length - 1,
    at: (x, y) => spots.reduce((best, s, i) => { const far = (s.x * wide - x) ** 2 + (s.y * plot.clientHeight - y) ** 2; return far < best.far ? { far, i } : best; }, { far: Infinity, i: -1 }).i,
    async show(i) {
      ring.hidden = i < 0;
      if (i < 0) return rest();
      const s = spots[i], words = (/** @type {Node | string} */ who) => line.replaceChildren(el("a", { className: "go", href: `/explorer/block/${s.height}` }, grouped(s.height)), ` left ${s.btc.toFixed(8)} BTC, ${dated(data.dayDate(s.day))}`, who ? ", " : "", who);
      (ring.style.left = `${s.x * 100}%`), (ring.style.top = `${s.y * 100}%`), (plot.dataset.on = String(i)), words("");
      const slug = await finder(s.height).catch(() => "");
      if (slug && plot.dataset.on === String(i) && !ring.hidden) words(by(slug, s.height));
    } });
  const top = [...spots].sort((a, b) => b.btc - a.btc || b.height - a.height).slice(0, 5), found = await Promise.all(top.map((s) => finder(s.height)));
  return [el("h2", {}, `${lost.toFixed(2)} BTC was never claimed.`),
    el("div", { className: "panel edge" }, line, plot, el("div", { className: "years", ariaHidden: "true" }, [2010, 2014, 2018, 2022, 2026].map((y) => el("i", { style: { "--at": `${((Date.UTC(y, 0, 1) - Date.UTC(2009, 0, 1)) / 864e5 / days) * 100}%` } }, String(y))))),
    el("p", { className: "sub" }, `A miner may claim less than it's owed, and what's left is gone for good. ${plural(blocks.length, "block")} did.`),
    el("h3", {}, "The five largest"), el("ol", { className: "rows" }, top.map((s, i) => el("li", {}, el("a", { href: `/explorer/block/${s.height}` }, el("b", {}, el("span", { className: "go" }, grouped(s.height)), el("small", {}, `${dated(data.dayDate(s.day))}, ${found[i] === "unknown" ? "no known pool" : nameOf(found[i], s.height)}`)), el("strong", {}, `${s.btc.toFixed(s.btc < 0.01 ? 8 : 2)} BTC`)))))];
}
