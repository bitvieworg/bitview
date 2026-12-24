// @ts-check
// Every payment whose fee was 1 bitcoin or more and larger than what it sent, found in Bitview's own series. scripts/home.mjs
// makes slips.json with it at each release, and the page reads the blocks since then.

/** One payment: day, block, fee, sent and the usual fee of its block in bitcoin, the day's price, id, and 1 when all of it went to LOOP.
 * @typedef {[day: string, height: number, fee: number, sent: number, usual: number, price: number, id: string, loop: 0 | 1]} Row */
/** Counted up to block `to`, of that day. @typedef {{ to: number, day: string, rows: Row[] }} Fees */

const COIN = 1e8, MOST_ROWS = 40_000; // the server's limit for one answer
/** The address that paid itself 87 times in September 2013. */
const LOOP = "1CfsAiYaVfk12dnZpZALcRSP9jjWDk26FX";
const isoDay = (/** @type {number} */ seconds) => new Date(seconds * 1000).toISOString().slice(0, 10);

/** @param {number} from the first block to look at @param {(path: string) => Promise<any>} read a path's JSON @returns {Promise<Fees>} */
export async function feesSince(from, read) {
  const series = (/** @type {string} */ name, /** @type {number | string} */ start, limit = 1) => read(`/api/series/${name}?start=${start}&limit=${limit}`);
  /** @type {number[]} */
  const blocks = [];
  let to = from - 1;
  for (let more = true; more; ) {
    const { data, start, end } = await series("tx_fee_max/height", to + 1, MOST_ROWS);
    data.forEach((/** @type {number | null} */ most, /** @type {number} */ i) => { if (most && most >= COIN) blocks.push(start + i); });
    to = end - 1;
    more = data.length === MOST_ROWS;
  }
  /** @type {Row[]} */
  const rows = [];
  for (const height of blocks) {
    const [first, next] = (await series("first_tx_index/height", height, 2)).data;
    /** @type {{ data: (number | null)[] }} */
    const { data: fees } = await read(`/api/series/tx_fee/tx_index?start=${first}${next ? `&end=${next}` : ""}`);
    for (const [i, fee] of fees.entries()) {
      if (!fee || fee < COIN) continue;
      const id = (await series("txid/tx_index", first + i)).data[0], { vout, status } = await read(`/api/tx/${id}`);
      const sent = vout.reduce((/** @type {number} */ all, /** @type {{ value: number }} */ out) => all + out.value, 0);
      if (fee <= sent) continue;
      const day = isoDay(status.block_time), [usual, price] = await Promise.all([series("tx_fee_median/height", height), series("price_close/day1", day)]);
      const loop = vout.every((/** @type {{ scriptpubkey_address?: string }} */ out) => out.scriptpubkey_address === LOOP) ? 1 : 0;
      rows.push([day, height, fee / COIN, sent / COIN, usual.data[0] / COIN, price.data[0], id, loop]);
    }
  }
  return { to, day: isoDay((await series("timestamp/height", to)).data[0]), rows };
}
