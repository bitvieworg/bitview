// @ts-check
// The fee rate the pages recommend and what they say of it, a projected block's cheapest rate, and how a rate is
// written: one rule and one wording for every page that says it.

/** @typedef {{ blockVSize: number, feeRange: number[] }} Projected A block from `/api/v1/fees/mempool-blocks`. */
/** @typedef {{ fee_histogram: [number, number][] }} Mempool `/api/mempool`. */

/** What paying `fastestFee` of `/api/v1/fees/precise` is said to do: likely, never promised. Many miners skip the
 * cheapest transactions, so a projected block's cheapest rate doesn't get one in: of blocks 980,014 to 981,157, a fixed
 * 0.2 sat/vB would have entered 31%, 1.5 sat/vB 84% (empty blocks counted as misses). */
export const LIKELY = "likely in 1–2 blocks";
/** Said after the rate. */
export const RATE_SAYS = `sat/vB, ${LIKELY}`;

const written = [0, 1, 2, 3].map((digits) => new Intl.NumberFormat("en-US", { maximumFractionDigits: digits }));
export const rateNum = (/** @type {number} */ r) => written[r < 1 ? 3 : r < 10 ? 2 : r < 100 ? 1 : 0].format(r);

/** Up to the digits `rateNum` shows: a rate to pay is never rounded down. */
export const ceilRate = (/** @type {number} */ r) => {
  const k = r < 1 ? 1000 : r < 10 ? 100 : r < 100 ? 10 : 1;
  return Math.ceil(r * k - 1e-9) / k;
};

/** The lowest rate waiting in the mempool, else the relay floor. */
const floorRate = (/** @type {Mempool} */ mempool) => {
  const rates = mempool.fee_histogram.map(([r]) => r).filter((r) => r > 0);
  return rates.length ? Math.min(...rates) : 0.1;
};

/** A projected block's cheapest, if it's full, else the mempool's lowest: what's in it, not what gets in. */
export const cheapestRate = (/** @type {Projected | undefined} */ block, /** @type {Mempool} */ mempool) => {
  const floor = floorRate(mempool);
  return block && block.blockVSize >= 995000 ? Math.max(block.feeRange[0], floor) : floor;
};
