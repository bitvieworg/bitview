// @ts-check
// What the page knows: every pool's blocks by month since 2009 and in the past week, and from both what the globe stands on:
// a frame a year, then now. Now is the past week everywhere: the month that isn't over counts in its year and nowhere else.
import { COUNTRIES, PLACES, POOLS } from "/assets/pools/places.js";
import { BitviewClientBase, BitviewError } from "/modules/bitview-client/core.js";

/** @typedef {{ label: string, total: number, blocks: Map<string, number>, nameless: number }} Frame  blocks: by pool, the named ones; nameless: the share that carries no pool's name */

const client = new BitviewClientBase({ baseUrl: location.origin, memCache: false, browserCache: false });
/** @param {string} path @returns {Promise<any>} */
async function get(path) {
  try {
    return await client.getJson(path);
  } catch (error) {
    // (The server's own words, which come with a code, else ours: a browser's are "Failed to fetch", and what stands before the server answers with a page of its own.)
    if (error instanceof BitviewError && error.code) throw error;
    throw new Error(error instanceof BitviewError ? `The server answered ${error.status}.` : "This server couldn’t be reached.", { cause: error });
  }
}
/** Some series, in one ask. @param {string[]} ids @param {string} range */
export const series = (ids, range) => get(`/api/series/bulk?series=${ids}&${range}`);

export const FIRST = 2009;
/** The countries the globe may name with a large figure: those with a pool of a real size in some year whose land comes well round. Czechia, Sweden and Australia are counted with the others. */
const NAMED = new Set(["US", "CN", "JP"]);
/** A country is named on the globe when one of its pools has this share of a frame's blocks. */
const LEAST = 0.03;
/** The most series one request may ask for. */
const ASK = 32;
/** Where a pool began, or says it is. */
const placeOf = (/** @type {string} */ slug, /** @type {"began" | "office"} */ which) => {
  const place = POOLS[slug]?.[which]?.place;
  return place && PLACES[place];
};
/** The country a pool began in, by its letters. */
export const codeOf = (/** @type {string} */ slug) => placeOf(slug, "began")?.country;
/** @returns {string | undefined} */
export const countryOf = (/** @type {string} */ slug, /** @type {"began" | "office"} */ which) => {
  const place = placeOf(slug, which);
  return place && COUNTRIES[place.country];
};
/** "in the United States", but "in China". */
export const inside = (/** @type {string} */ country) => (country === COUNTRIES.US ? `the ${country}` : country);

const names = /** @type {Map<string, string>} */ (new Map([["unknown", "No pool’s name"]]));
export const nameOf = (/** @type {string} */ slug) => names.get(slug) ?? slug;

/** Every pool's name: needed before anything is said. */
export async function readNames() {
  for (const { slug, name } of await get("/api/v1/mining/pools")) if (slug !== "unknown") names.set(slug, name);
}
/** Once the names are read. */
export async function readYears() {
  const slugs = [...names.keys()].filter((slug) => slug !== "unknown"), asked = ["block_count", "pool_unknown_block_count", ...slugs.map((slug) => `pool_${slug}_block_count`)];
  const [all, unnamed, ...pools] = (await Promise.all(Array.from({ length: Math.ceil(asked.length / ASK) }, (_, i) => series(asked.slice(i * ASK, (i + 1) * ASK), "index=month1&start=0")))).flat().map(({ data }) => /** @type {number[]} */ (data));
  const yearly = (/** @type {number[]} */ data) => Array.from({ length: Math.ceil(all.length / 12) }, (_, y) => data.slice(y * 12, y * 12 + 12).reduce((a, b) => a + (b ?? 0), 0));
  const totals = yearly(all), months = all.slice(0, -1), without = yearly(unnamed), byYear = pools.map(yearly);
  // (lately: the pools that found a block in the month that isn't over.)
  const frames = totals.map((total, y) => /** @type {Frame} */ ({ label: String(FIRST + y), total, nameless: without[y] / total, blocks: new Map(slugs.flatMap((slug, i) => (byYear[i][y] ? [[slug, byYear[i][y]]] : []))) }));
  const countries = /** @type {Record<string, number[]>} */ ({});
  slugs.forEach((slug, i) => {
    const country = countryOf(slug, "began");
    if (country) months.forEach((total, m) => ((countries[country] ??= months.map(() => 0))[m] += (pools[i][m] ?? 0) / total));
  });
  return { frames, countries, lately: new Set(slugs.filter((_, i) => pools[i][months.length])), pool: new Map(slugs.map((slug, i) => [slug, months.map((total, m) => (pools[i][m] ?? 0) / total)])) };
}
/** The past week. @returns {Promise<Frame>} */
export async function readNow() {
  const { blockCount: total, pools } = await get("/api/v1/mining/pools/1w"), blocks = new Map(pools.map((/** @type {any} */ { slug, blockCount }) => [slug, blockCount])), nameless = (blocks.get("unknown") ?? 0) / total;
  blocks.delete("unknown");
  return { label: "the past week", total, blocks: /** @type {Map<string, number>} */ (blocks), nameless };
}
/** Whether a pool is large enough in a frame to have its country named on the globe. */
const named = (/** @type {Frame} */ { blocks, total }, /** @type {string} */ slug) => (blocks.get(slug) ?? 0) / total >= LEAST && NAMED.has(codeOf(slug) ?? "");
/** What the globe doesn't show of a frame: what the countries named leave of 100, their figures as they're written, and the pools of all the others, the largest first. */
export function offGlobe(/** @type {Frame} */ frame) {
  const all = [...frame.blocks].sort((a, b) => b[1] - a[1]), shown = new Set(all.flatMap(([slug]) => (named(frame, slug) ? [countryOf(slug, "began") ?? ""] : [])));
  return { shown, hundredths: 100 - [...shown].reduce((sum, country) => sum + Math.round(shareOf(frame, country) * 100), 0), pools: all.filter(([slug]) => !shown.has(countryOf(slug, "began") ?? "")) };
}
/** The share of a frame's blocks from pools that began in a country. */
export const shareOf = (/** @type {Frame} */ { blocks, total }, /** @type {string} */ country) => [...blocks].reduce((all, [slug, n]) => all + (countryOf(slug, "began") === country ? n : 0), 0) / total;
/** The share of a frame's blocks from pools whose beginning isn't known, those without a pool's name among them. */
export const unknownIn = (/** @type {Frame} */ { blocks, total }) => 1 - [...blocks].reduce((all, [slug, n]) => all + (countryOf(slug, "began") ? n : 0), 0) / total;
/** @typedef {Awaited<ReturnType<typeof readYears>>} Years */
