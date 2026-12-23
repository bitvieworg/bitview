// @ts-check
// Every pool's name as the server gives it, for each page that names a pool at a block or on a day.

import { json } from "/assets/read.js";

/** @typedef {(slug: string, height?: number) => string} NameOf a pool's name when it mined the block at `height`; without one, today's */

/** @typedef {{ name: string, last_height: number, announced?: { date: string, source: string } }} FormerName */
/** @typedef {{ slug: string, name: string, former_names?: FormerName[] }} Named (an older server's has no `former_names`) */

/** @type {Promise<Map<string, Named>> | undefined} */
let read;
/** The pools by slug, read once; a failed read is tried again by the next that needs them. (The longer limit is Calendar's: see its `json`.) @returns {Promise<Map<string, Named>>} */
export const namedPools = () => (read ??= json("/api/v1/mining/pools", { limit: 60_000 }).then((/** @type {Named[]} */ pools) => new Map(pools.map((pool) => [pool.slug, pool]))).catch((/** @type {unknown} */ error) => ((read = undefined), Promise.reject(error))));

/** @returns {Promise<NameOf>} */
export const poolNames = () => namedPools().then((bySlug) => (slug, height = Infinity) => {
  const pool = bySlug.get(slug);
  return pool?.former_names?.find((former) => height <= former.last_height)?.name ?? pool?.name ?? slug;
});
