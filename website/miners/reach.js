// @ts-check
// How few pools have half of the blocks: the Miners page's sentence, and Home's line about it.

/** The fewest pools that together have half of `total`, the largest ones; none when all the named ones together don't. */
export function reach(/** @type {{ slug: string, blocks: number }[]} */ pools, /** @type {number} */ total) {
  const named = pools.filter((p) => p.slug !== "unknown").sort((a, b) => b.blocks - a.blocks);
  for (let n = 1, sum = 0; n <= named.length; n++) if ((sum += named[n - 1].blocks) * 2 >= total) return { count: n, sum };
}
