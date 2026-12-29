// @ts-check
// What the Miners pages read: each function asks Bitview's API and hands back plain values a page can draw. Nothing
// here touches the document.

import { json as get, untold } from "/assets/read.js";
export { get, untold };

/** `audited`: its blocks set against the one Bitview's node expected; `match`: how much of those they held on average, in percent; `gap`: the share of their fees they missed.
 * @typedef {{ slug: string, name: string, link: string, blocks: number, share: number, empty: number, audited: number, match: number, gap: number | null }} Pool */
/** @typedef {{ key: string, label: string, said: string, total: number, pools: Pool[] }} Frame */

const FRAMES = /** @type {const} */ ([
  ["24h", "Day", "the last day"],
  ["1w", "Week", "the last week"],
  ["1m", "Month", "the last month"],
  ["1y", "Year", "the last year"],
  ["all", "All", "all time"],
]);

const DAY0 = Date.UTC(2009, 0, 1);
/** A `day1` index as a date. */
export const dayDate = (/** @type {number} */ day) => new Date(DAY0 + day * 864e5);

/**
 * Several series at one index, as `{ start, data }` each, in the order asked.
 * @param {string[]} ids @param {string} index @param {string} [range]
 * @returns {Promise<{ start: number, end: number, data: any[] }[]>}
 */
export const bulk = (ids, index, range = "") => get(`/api/series/bulk?series=${ids.join()}&index=${index}${range}`);

/** Every time frame's pools. */
export async function frames() {
  const lists = await Promise.all(FRAMES.map(([key]) => get(`/api/v1/mining/pools/${key}`)));
  return FRAMES.map(([key, label, said], i) => {
    const total = lists[i].blockCount;
    /** @type {Pool[]} */
    const pools = lists[i].pools.map((/** @type {any} */ p) => ({ slug: p.slug, name: p.slug === "unknown" ? "No known pool" : p.name, link: p.link, blocks: p.blockCount, share: p.blockCount / total, empty: p.emptyBlocks, audited: p.auditedBlocks, match: p.avgMatchRate, gap: p.auditedExpectedFees ? 1 - p.auditedFees / p.auditedExpectedFees : null }));
    return /** @type {Frame} */ ({ key, label, said, total, pools });
  });
}

/** Fifteen full blocks from `height` down (the tip's when none), newest first. @param {number} [height] */
export const blocks = (height) => get(`/api/v1/blocks${height === undefined ? "" : `/${height}`}`);

/**
 * The readable part of a coinbase's text: its longest run of printable characters, without the few stray bytes that
 * happen to be printable just outside a tag's own delimiters ("e/Foundry USA Pool/@" is "/Foundry USA Pool/").
 */
export const tagText = (/** @type {string} */ raw) =>
  ((raw.match(/[\x20-\x7e]{3,}/g) ?? []).sort((a, b) => b.length - a.length)[0] ?? "").replace(/^[^/<[(]{1,3}(?=[/<[(])/, "").replace(/(?<=[/>\])])[^/>\])]{1,3}$/, "").trim();

/** The last two weeks' blocks, oldest first: the pool and the time of each. (A block landing between the two lists is left for the next read.) */
export async function lately() {
  const [pool, time] = await bulk(["block_pool", "timestamp"], "height", "&start=-2800"), end = Math.min(pool.end, time.end);
  return Array.from({ length: end - pool.start }, (_, i) => ({ height: pool.start + i, slug: /** @type {string} */ (pool.data[i]), time: /** @type {number} */ (time.data[pool.start + i - time.start]) }));
}

/** What a running count grew by at each step. */
export const steps = (/** @type {(number | null)[]} */ counts) => counts.map((v, i) => (v ?? 0) - (i ? (counts[i - 1] ?? 0) : 0));

/**
 * Every month since January 2009: how many blocks it had, and how many each pool found. (Five asks, some 11 kB: the server would
 * serve each month's largest pools in one.)
 */
export async function months(/** @type {string[]} */ slugs) {
  const ASK = 32, parts = Array.from({ length: Math.ceil(slugs.length / ASK) }, (_, i) => slugs.slice(i * ASK, (i + 1) * ASK));
  const [[all, group], ...lists] = await Promise.all([bulk(["block_count_cumulative", "pool_antpool_group_block_count_cumulative"], "month1"), ...parts.map((part) => bulk(part.map((slug) => `pool_${slug}_block_count_cumulative`), "month1"))]);
  // (Asked in turn, a block may land between two answers: the last month can differ by that one.)
  return { total: steps(all.data), group: steps(group.data), pools: new Map(lists.flat().map((s, i) => [slugs[i], steps(s.data)])) };
}
/** The same without its last month, still being counted: a few blocks of one say nothing of who finds them. */
export const finished = (/** @type {Awaited<ReturnType<typeof months>>} */ { total, group, pools }) => ({ total: total.slice(0, -1), group: group.slice(0, -1), pools: new Map([...pools].map(([slug, found]) => [slug, found.slice(0, -1)])) });
/** A month of `months` as a date. */
export const monthDate = (/** @type {number} */ month) => new Date(Date.UTC(2009, month, 1));

/** What miners were paid, in dollars at each block's price: the past year, with how many payments it had, and the share from fees in each halving era. */
export async function paid() {
  const [[fees, coins, payments], [eraFees, eraAll]] = await Promise.all([bulk(["fees_sum_1y_usd", "subsidy_sum_1y_usd", "payment_count_sum_1y"], "height", "&start=-1"), bulk(["fees_cumulative_usd", "coinbase_cumulative_usd"], "halving_epoch")]);
  const all = steps(eraAll.data);
  return { fees: fees.data[0], coins: coins.data[0], payments: payments.data[0], eras: steps(eraFees.data).map((v, i) => v / all[i]) };
}

/**
 * One series' values at each height from `from` to `to` (excluded), asked in runs short enough for the server to answer.
 * @param {string} id @param {number} from @param {number} to @returns {Promise<any[]>}
 */
export async function byHeight(id, from, to) {
  const CAP = 300_000, parts = [];
  for (let start = from; start < to; start += CAP) parts.push(get(`/api/series/${id}/height?start=${start}&end=${Math.min(start + CAP, to)}`));
  return (await Promise.all(parts)).flatMap((part) => part.data);
}

/** One pool: what the server says of it, its last hundred blocks, and its daily series from its first block, null where a day has no value. */
export async function pool(/** @type {string} */ slug) {
  const ids = ["block_share_1m", "block_count_cumulative", "coinbase_sum_1m", "coinbase_cumulative", "fees_cumulative", "hashrate_1m", "empty_block_count_cumulative", "bip54_coinbase_locktime_block_count_sum_1m", "block_count_sum_1m", "block_count"].map((id) => `pool_${slug}_${id}`);
  // (Three asks: the bulk route's cap per ask is about three of a pool's series over the whole chain.)
  const [about, found, ...parts] = await Promise.all([get(`/api/v1/mining/pool/${slug}`), get(`/api/v1/mining/pool/${slug}/blocks`), ...[0, 3, 6, 9].map((i) => bulk(ids.slice(i, i + 3), "day1"))]);
  const all = parts.flat();
  const [share, count, coinbaseMonth, coinbase, fees, hashrate, empty, bip54, month, day] = all.map((s) => /** @type {(number | null)[]} */ (s.data));
  const first = count.findIndex((c) => c !== null && c > 0);
  if (first < 0) throw new Error(`${slug}: no day in its block count has a block`);
  const cut = (/** @type {(number | null)[]} */ v) => v.slice(first), months = cut(month), daily = cut(day);
  return {
    about, found, start: all[0].start + first,
    share: cut(share).map((v) => (v === null ? null : v / 100)), count: cut(count), daily, coinbaseMonth: cut(coinbaseMonth), coinbase: cut(coinbase), fees: cut(fees), hashrate: cut(hashrate), empty: cut(empty),
    // A month without one of its blocks has no share of them that did.
    bip54: cut(bip54).map((v, i) => (v === null || !months[i] ? null : v / /** @type {number} */ (months[i]))),
  };
}

/** A pool's runs in the last year's blocks: its longest streak, its longest wait, and the blocks since its last. */
export async function runs(/** @type {string} */ slug) {
  const year = await get("/api/series/block_pool/height?start=-52560");
  let streak = 0, run = 0, wait = 0, gap = 0, streakEnd = 0;
  /** @type {string[]} */ (year.data).forEach((s, i) => {
    if (s === slug) run++, (gap = 0), run > streak && ((streak = run), (streakEnd = year.start + i));
    else gap++, (run = 0), gap > wait && (wait = gap);
  });
  return { streak, streakEnd, wait, since: gap };
}
