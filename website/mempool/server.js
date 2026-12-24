// @ts-check
// What the page hears from its server: the queue group by group, payment by payment, and the few figures around it. Asked again and again while the page is in view.
import { BitviewClientBase, BitviewError } from "/modules/bitview-client/core.js";

/** `fee` in sats, `v` in vB, `value` in sats: what it sends, at most. `change`: what comes back to its sender is still in `value`. `self`: all of it comes back.
 * @typedef {{ id: string, fee: number, v: number, value: number, change: boolean, self: boolean }} Payment */
/** The groups the page reads payment by payment, their sizes in vB, and all who stand behind them.
 * @typedef {{ lists: Payment[][], sizes: number[], rest: null | { count: number, v: number, high: number } }} Look */
/** @typedef {{ nTx: number, blockVSize: number, feeRange: number[] }} Coming one of the next blocks, as the server expects it */

/** The groups read payment by payment, those of them on the first screen, and the seconds between two questions. */
const GROUPS = 7, NEAR = 2, EVERY = 4;
/** So long the server may take, in ms. */
const PATIENCE = 12_000;

/** Asked every eighth time. */
const LIVE = {
  coming: "/api/v1/fees/mempool-blocks",
  queue: "/api/mempool",
  prices: "/api/v1/prices",
  fees: "/api/v1/fees/precise",
};
/** Changes only when a block arrives. */
const PER_BLOCK = {
  size: "/api/series/compute?formula=median(tx_vsize_median)&index=height&start=-1008",
  pace: "/api/v1/difficulty-adjustment",
  day: "/api/v1/mining/blocks/fee-rates/24h/precise",
};
/** Without these there is nothing to show. */
const NEEDED = /** @type {const} */ (["coming", "queue", "size"]);

/** The last good answer to each question.
 * @type {{ coming: Coming[], queue: { count: number, vsize: number, feeHistogram: [number, number][] }, size: { value: number }, prices?: { USD: number },
 *   fees?: { minimumFee: number }, pace?: { timeAvg: number }, day?: { timestamp: number, avgFee_10: number }[] }} */
export const heard = /** @type {any} */ ({});

// (One client for the page: it stays with the server that answered first, so a group and what changed in it come from one queue.)
const client = new BitviewClientBase({ baseUrl: location.origin, memCache: false, browserCache: false });

/** @param {string} path @returns {Promise<any>} the answer, or null when the server doesn't have it */
export async function ask(path) {
  try {
    return await client.getJson(path, { signal: AbortSignal.timeout(PATIENCE) });
  } catch (error) {
    if (error instanceof BitviewError && (error.status === 404 || error.status === 400)) return null; // (400: an address with a letter wrong)
    throw error;
  }
}
/** Asks a set of questions; one that fails keeps its last answer. @param {Record<string, string>} questions @returns {Promise<Record<string, string>>} those that failed */
async function refresh(questions) {
  /** @type {Record<string, string>} */ const open = {};
  await Promise.all(Object.entries(questions).map(async ([name, path]) => {
    try {
      const answer = await ask(path);
      if (answer !== null) /** @type {any} */ (heard)[name] = answer;
    } catch (error) {
      console.warn(`No answer for ${name}`, error);
      open[name] = path;
    }
  }));
  return open;
}

/**
 * What became of a payment, or of the newest one that replaced it. Whether it still waits is asked first and the rest only after a no: asked at once, a block found in between would
 * read as "gone". `rate`: what it pays, with those that pay for it.
 * @param {string} id @param {boolean} seen the server has known it before @returns {Promise<{ id: string, state: "waiting" | "arrived" | "gone" | "unknown", rate?: number }>}
 */
export async function fateOf(id, seen) {
  const rate = (await ask(`/api/v1/cpfp/${id}`))?.effectiveFeePerVsize;
  if (rate !== undefined) return { id, state: "waiting", rate };
  const [status, history] = await Promise.all([ask(`/api/tx/${id}/status`), ask(`/api/v1/tx/${id}/rbf`)]), newest = history?.replacements?.tx.txid ?? id;
  if (status?.confirmed) return { id, state: "arrived" };
  return newest === id ? { id, state: seen ? "gone" : "unknown" } : fateOf(newest, true);
}

/** The one place that says what a payment sends. All it puts out is `value`; what of that goes back to an address it was spent from is `valueReturned`, missing while the
 * server doesn't know it. Change that goes to a new address can't be told apart, so what is left is the most that was sent.
 * @param {{ txid: string, fee: number, vsize: number, value: number, valueReturned?: number }} said @returns {Payment} */
function payment({ txid, fee, vsize, value, valueReturned }) {
  const back = valueReturned ?? 0;
  return { id: txid, fee, v: vsize, value: value - back, change: valueReturned === undefined, self: back > 0 && back === value };
}

/** The groups as last read; `hash` names the copy, so that the server can say what changed since. @type {{ hash: string, list: Payment[] }[]} */
const groups = [];
/** @param {number} k */
async function readGroup(k) {
  const path = `/api/mempool-blocks/${k}`, was = groups[k];
  const news = await ask(was ? `${path}/diff/${was.hash}` : path);
  if (!news) delete groups[k];
  // What changed is told in the new order: a stretch of our copy that stays together, or a payment that is new there.
  else if (was) groups[k] = { hash: news.hash, list: news.order.flatMap((/** @type {any} */ step) => (Array.isArray(step) ? was.list.slice(step[0], step[0] + step[1]) : payment(step))) };
  else groups[k] = { hash: news.hash, list: news.transactions.map(payment) };
}
const count = () => Math.min(GROUPS, heard.coming.length);
/** @param {number} from @param {number} to */
const readGroups = (from, to) => Promise.all(Array.from({ length: Math.max(0, to - from) }, (_, i) => readGroup(from + i)));

/** @returns {Look} */
function look() {
  const ahead = heard.coming.slice(0, GROUPS), behind = heard.coming[GROUPS];
  return {
    lists: Array.from({ length: Math.max(1, ahead.length) }, (_, k) => groups[k]?.list ?? []),
    sizes: ahead.map((block) => block.blockVSize),
    rest: behind ? { count: behind.nTx, v: behind.blockVSize, high: behind.feeRange[behind.feeRange.length - 1] } : null,
  };
}

/** Everything that went into a block. @param {number} height @returns {Promise<Set<string>>} */
async function mined(height) {
  const hash = await client.getText(`/api/block-height/${height}`, { signal: AbortSignal.timeout(PATIENCE) });
  return new Set(await ask(`/api/block/${hash.trim()}/txids`));
}

/**
 * Follows the queue, forever. `look`: whenever it was read; after a block with `ids`, all that went into it, or null when several were found (the page was left alone). A block is told
 * only with the queue it left behind, so nothing begins that can't end. `silent`: when the server doesn't answer, with the ms since it last did, or null when it never has.
 * @param {{ look: (look: Look, ids?: Set<string> | null) => void, silent: (since: number | null) => void }} on
 */
export async function follow(on) {
  const ALL = { ...LIVE, ...PER_BLOCK };
  let tip = 0, turn = 0, /** @type {number | null} */ since = null;
  /** What went into a block that isn't told yet. @type {Set<string> | null | undefined} */ let ids;
  // What failed is asked again the next time, not when it's next due: the questions still without an answer, and whether the groups further back were read.
  let /** @type {Record<string, string>} */ open = {}, whole = false;
  const readFar = () => readGroups(NEAR, count()).then(() => true, (error) => { console.warn(error); return false; });
  for (;;) {
    try {
      const asked = ask("/api/blocks/tip/height");
      if (!tip) {
        [, open] = await Promise.all([asked, refresh(ALL), readGroups(0, NEAR)]);
        const missing = NEEDED.filter((name) => !heard[name]);
        if (missing.length) throw new Error(`Nothing to show without ${missing}`);
        on.look(look());
        since = Date.now();
        tip = await asked;
        whole = await readFar(); // at once, before anybody scrolls down to them
      } else {
        const now = await asked;
        if (now > tip) {
          ids = now === tip + 1 && ids === undefined ? await mined(now) : null;
          tip = now;
          open = ALL;
          whole = false;
        } else if (++turn % 8 === 0) {
          open = { ...open, ...LIVE };
          whole = false;
        }
        open = await refresh(open);
        [, whole] = await Promise.all([readGroups(0, Math.min(NEAR, count())), whole || readFar()]);
      }
      on.look(look(), ids);
      ids = undefined;
      if (NEEDED.some((name) => name in open)) on.silent(since); // (the groups are new, what the price comes from isn't)
      else since = Date.now();
    } catch (error) {
      console.warn(error);
      on.silent(since);
    }
    do await new Promise((done) => setTimeout(done, EVERY * 1000)); while (document.hidden);
  }
}
