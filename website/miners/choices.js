// @ts-check
// What a pool decides about the blocks it makes, one question at a time: a bar a pool, largest pools first.
import { poolNames } from "/assets/pools/names.js";
import * as data from "./data.js";
import { monthYear } from "/modules/bitview-charts/dates.js";
import { el, frameSwitch, grouped, logo, pct, poolHref, tint } from "./kit.js";

const RECENT = 2016;
/** Version bit 4 meant nothing before BIP 110 was given it. */
const BIP110_FROM = Math.round((Date.UTC(2025, 11, 3) - Date.UTC(2009, 0, 1)) / 864e5);
/** What is read block by block. `steps`: the series is a running count; `count`: the running count its first block is found in. */
const READ = {
  bip54: { id: "bip54_coinbase_locktime_block_count_cumulative", count: "bip54_coinbase_locktime_block_count_cumulative", steps: true, from: 0 },
  bip110: { id: "version_bit_4_block_count_cumulative", count: "version_bit_4_block_count_cumulative", steps: true, from: BIP110_FROM },
  anchors: { id: "p2a_input_count", count: "p2a_input_count_cumulative", steps: false, from: 0 },
};
const WHEN = "Its share of the blocks each pool found among the last 2,016, about two weeks.";
/** @type {{ key: string, label: string, ask: string, told: string, first?: string, digits: number, wide?: number }[]} */
const QUESTIONS = [
  { key: "fees", label: "Fees missed", ask: "How far short on fees do each pool's blocks fall?", told: "How much less each pool's blocks held in fees than the ones Bitview's node expected when they were found, all its blocks of the past month added up. Some of it is only a delay of a few seconds, so read one pool against the others.", digits: 1 },
  { key: "empty", label: "Empty blocks", ask: "Who finds blocks with no payment in them?", told: "The share of each pool's blocks over the past year. A pool that starts on a new block before it has chosen its payments can find it empty.", digits: 1 },
  { key: "bip54", label: "BIP 54", ask: "Who already follows BIP 54?", told: `${WHEN} BIP 54 is a proposal to close four old weak spots in Bitcoin's rules. A pool can follow one of its rules ahead of time.`, first: "First to do it", digits: 0, wide: 1 },
  { key: "bip110", label: "BIP 110", ask: "Who signals for BIP 110?", told: `${WHEN} BIP 110 is a proposal to limit, for a time, how much data a payment can carry. A pool signals for it in the blocks it finds.`, first: "First to signal", digits: 0, wide: 1 },
  { key: "anchors", label: "Anchors", ask: "Who takes payments that raise their fee by an anchor?", told: `${WHEN} An anchor is a tiny output left on a payment so that anyone can raise its fee later.`, first: "First to take one", digits: 0, wide: 1 },
];

/** @param {import("./data.js").Frame} month @param {import("./data.js").Frame} year */
export async function choices(month, year) {
  const keys = /** @type {(keyof typeof READ)[]} */ (Object.keys(READ)), [pool, ...columns] = await data.bulk(["block_pool", ...keys.map((k) => READ[k].id)], "height", `&start=-${RECENT + 1}`);
  /** @type {Map<string, { blocks: number, did: Record<string, number> }>} */
  const tally = new Map();
  for (let i = 1; i < pool.data.length; i++) {
    const row = tally.get(pool.data[i]) ?? { blocks: 0, did: Object.fromEntries(keys.map((k) => [k, 0])) };
    tally.set(pool.data[i], row), row.blocks++;
    keys.forEach((k, c) => (READ[k].steps ? columns[c].data[i] - columns[c].data[i - 1] : columns[c].data[i]) > 0 && row.did[k]++);
  }
  // (Pools with 30 blocks at least in the past month: fewer say more of luck than of a choice.)
  const shown = month.pools.filter((p) => p.slug !== "unknown" && p.blocks >= 30);
  const valueOf = (/** @type {string} */ key, /** @type {import("./data.js").Pool} */ p) => {
    if (key === "fees") return p.gap;
    if (key === "empty") return ((of) => (of ? of.empty / of.blocks : null))(year.pools.find((x) => x.slug === p.slug));
    const row = tally.get(p.slug);
    return row ? row.did[key] / row.blocks : null;
  };
  // (All five questions' words lie in one place, the asked one's shown: the room is the longest's, and nothing under them moves.)
  const words = (/** @type {"h3" | "p"} */ tag, /** @type {"ask" | "told"} */ key, cls = "") => el("div", { className: "swap" }, QUESTIONS.map((q) => el(tag, { className: cls, "data-key": q.key }, q[key])));
  const ask = words("h3", "ask"), told = words("p", "told", "sub"), rows = el("ol", { className: "bars" }), first = el("p", { className: "first-to" });
  let now = QUESTIONS[0];
  /** @type {Map<string, Promise<Node[]>>} */
  const firsts = new Map();
  /** The first block to do a thing, and the pool that found it. */
  async function firstOf(/** @type {keyof typeof READ} */ key) {
    const { id, count, steps, from: day } = READ[key], [nameOf, counts, heights] = await Promise.all([poolNames(), data.get(`/api/series/${count}/day1`), data.get("/api/series/block_count_cumulative/day1")]), start = Math.max(0, day - counts.start), before = start ? counts.data[start - 1] : 0;
    const at = counts.data.findIndex((/** @type {number} */ v, /** @type {number} */ i) => i >= start && v > before);
    if (at < 0) return [el("span", {}, "No block has yet.")];
    const [low, high] = [heights.data[counts.start + at - heights.start - 1] ?? 1, heights.data[counts.start + at - heights.start]], [pools, series] = await data.bulk(["block_pool", id], "height", `&start=${low - 1}&end=${high}`);
    const i = series.data.findIndex((v, j) => j > 0 && (steps ? v - series.data[j - 1] : v) > 0), slug = pools.data[i], height = low - 1 + i;
    return [slug === "unknown" ? el("span", {}, "a miner with no known pool") : el("a", { href: poolHref(slug) }, nameOf(slug, height)), ", block ", el("a", { className: "go", href: `/explorer/block/${height}` }, grouped(height)), `, ${monthYear(data.dayDate(counts.start + at))}`];
  }
  async function draw() {
    const { key, digits, wide } = now, list = shown.map((p) => ({ p, v: valueOf(key, p) })), most = wide ?? Math.max(...list.map((x) => x.v ?? 0));
    for (const node of [...ask.children, ...told.children]) node.classList.toggle("now", /** @type {HTMLElement} */ (node).dataset.key === key);
    rows.replaceChildren(...list.map(({ p, v }) => el("li", { className: tint(p.slug) }, el("a", { href: poolHref(p.slug) }, logo(p.slug, p.name, "dark"), el("b", {}, p.name), el("span", { className: "track" }, v ? el("i", { style: { "--share": v / most } }) : null), el("strong", {}, v == null ? "not known" : v ? pct(v, digits) : "none")))));
    // (The two ends in words where nothing had to be first; for a question whose answer is a yes, the first to do it.)
    const known = list.filter((x) => x.v != null).sort((a, b) => /** @type {number} */ (a.v) - /** @type {number} */ (b.v)), [least, last] = [known[0], known.at(-1)];
    first.replaceChildren(...(!now.first && last?.v !== least?.v ? [`Least: ${least.p.name}. Most: ${last?.p.name}.`] : []));
    if (now.first) {
      const asked = now, words = await (firsts.get(key) ?? /** @type {Promise<Node[]>} */ (firsts.set(key, /** @type {any} */ (firstOf(/** @type {keyof typeof READ} */ (key)))).get(key))).catch((error) => (firsts.delete(key), console.error(error), null));
      if (words && asked === now) first.replaceChildren(`${now.first}: `, ...words);
    }
  }
  draw();
  const pick = frameSwitch(QUESTIONS, now, (q) => ((now = q), draw()));
  pick.ariaLabel = "Question", pick.classList.add("wraps");
  return [pick, el("div", { className: "panel" }, ask, rows, first), told];
}
