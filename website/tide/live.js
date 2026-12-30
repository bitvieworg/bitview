// @ts-check
// The payments waiting at the server, live, for a page that draws them: who waits in which order, what changed, what a block took. The asking and comparing is a worker's (pool.js), so that no answer costs the picture a frame.
import { landing } from "./land.js";
/** @import { Coming, Figures, Named, News, Told } from "./pool.js" */
/** The worker the page's head started, and what it said since; and how it starts one. @type {{ queue?: { worker: Promise<Worker>, early: (MessageEvent | ErrorEvent)[] }, startWorker: (file: string) => Promise<Worker> }} */ const head = /** @type {any} */ (globalThis);

const NONE = new Int32Array(0);
/** A block takes so much, in vB. */
const BLOCK = 1e6, DAY = 86_400;

class Pool {
  /** "loading" until the first answer; "silent" when none came for a quarter of a minute: all below stays as it was, and grows old. @type {"loading" | "live" | "silent"} */
  state = "loading";
  /** When all was last heard, in ms; 0: never. */
  heard = 0;
  /** Whether the server answers, but its Bitcoin node doesn't. */
  node = false;
  /** By number: the amount, what of it goes back to its sender (NaN: not told), the fee, all in sats, and the size in vB. Each look brings new arrays: read them off the pool. */
  value = new Float64Array(0);
  returned = new Float64Array(0);
  fee = new Float64Array(0);
  vsize = new Float64Array(0);

  /** @type {Uint8Array} */ #ids = new Uint8Array(0);
  /** Those known one by one, the nearest first, and where each group ends among them. */
  order = NONE;
  /** @type {number[]} */ ends = [];
  /** The server's words on every group, the last one, who aren't known one by one, included. @type {Coming[]} */ coming = [];
  /** @type {Figures} */ figures = {};
  /** @type {Named} */ named = {};

  /** Everybody who waits. */
  get count() { return this.coming.reduce((sum, { nTx }) => sum + nTx, 0); }
  /** The ID of a payment. @param {number} n */
  idOf(n) { return this.#ids.subarray(32 * n, 32 * n + 32).toHex(); }

  /** @param {Told} told @returns {News} */
  hear({ silent, heard, node = false, look }) {
    this.state = silent ? "silent" : "live";
    this.node = node;
    this.heard = heard;
    if (!look) return { first: false, missed: false, came: NONE, rose: NONE, left: NONE, sunk: NONE, blocks: [], undone: [] };
    const { news, columns: { ids, ...columns }, ...rest } = look;
    this.#ids = ids;
    Object.assign(this, columns, rest);
    return news;
  }
  /** A number of its own, out of its ID: what it is drawn as, here and at the next visit. @param {number} n */
  seed(n) { const at = 32 * n; return this.#ids[at] | this.#ids[at + 1] << 8 | this.#ids[at + 2] << 16; }
  /** How much stands before one of those known one by one, in vB; null when it isn't among them. @param {number} n */
  aheadOf(n) {
    const at = this.order.indexOf(n);
    return at === -1 ? null : this.order.subarray(0, at).reduce((sum, before) => sum + this.vsize[before], 0);
  }

  /**
   * What a rate (sat/vB) would get somebody who comes now: `ahead` how much pays as much or more, in vB; `group` the block that would be; `share(seconds)` how often one like it is in within a time, `within(share)` the seconds in which so many are.
   * Null before the figures are heard. @param {number} rate @param {number} [place] where it stands already, in vB
   */
  quote(rate, place) {
    const { rates, past } = this.figures;
    if (!rates || !past || past.length < 2) return null;
    let ahead = place ?? 0;
    if (place === undefined) for (const [from, size] of rates) { if (from < rate) break; ahead += size; }
    const last = past[past.length - 1].time, day = past.filter(({ time, tenth }) => time > last - DAY && tenth < Infinity);
    return { ahead, group: Math.floor(ahead / BLOCK), ...landing(ahead / BLOCK, (last - past[0].time) / (past.length - 1), day.length ? day.filter(({ tenth }) => tenth <= rate).length / day.length : 1) };
  }
}

/**
 * Follows the queue for as long as the page lives; nothing is asked while nobody looks.
 * @param {(news: News, pool: Pool) => void} told called after each look, once `pool` has it. Between two calls nothing in `pool` moves.
 * @param {() => void} [figured] called once `pool.figures` has the first price and fees, before anybody who waits is known
 */
export function follow(told, figured) {
  const pool = new Pool();
  /** @type {Worker | undefined} */ let worker; // (none until its script is here)
  /** @type {Map<number, { done: (answer: any) => void, failed: (error: Error) => void }>} */ const asked = new Map();
  let ticket = 0;
  const hear = (/** @type {MessageEvent} */ { data }) => {
    if ("found" in data) {
      const ask = asked.get(data.found);
      asked.delete(data.found);
      if (data.error) ask?.failed(new Error(data.error)); else ask?.done(data.answer);
    } else if ("figures" in data) {
      pool.figures = data.figures;
      if (!pool.heard) pool.state = "loading";
      figured?.();
    } else told(pool.hear(data), pool);
  };
  /** @param {"find" | "since" | "open"} ask @param {string | number} of @returns {Promise<any>} */ const question = (ask, of) => new Promise((done, failed) => { asked.set(++ticket, { done, failed }); worker?.postMessage({ ask, of, ticket }); });
  const seen = () => worker?.postMessage({ hidden: document.hidden });
  document.addEventListener("visibilitychange", seen);
  const start = async () => {
    const { queue } = head;
    delete head.queue;
    const it = (worker = await (queue?.worker ?? head.startWorker("tide/pool.js")));
    it.onmessage = hear;
    it.onerror = (event) => {
      // (One that never said a word didn't load: another is tried, and the page may say so meanwhile.)
      if (!pool.heard) { it.terminate(); setTimeout(start, 2000); told(pool.hear({ silent: true, heard: 0 }), pool); }
      throw new Error(`The worker that asks the server failed: ${event.message ?? "it didn't load"}`);
    };
    // (Once whoever follows has the pool.)
    for (const event of queue?.early ?? []) queueMicrotask(() => (event.type === "message" ? hear(/** @type {MessageEvent} */ (event)) : it.onerror?.(/** @type {ErrorEvent} */ (event))));
    seen();
  };
  start();
  return Object.assign(pool, {
    /** Where a payment is, asked of the server now; fails when it doesn't answer. @param {string} id @returns {ReturnType<typeof import("./pool.js")["find"]>} */
    async find(id) {
      const answer = await question("find", id);
      // (A server from before /api/tx/{id}/progress says only what it pays.)
      if (answer.state === "waiting" && answer.rate !== undefined) answer.ahead ??= pool.aheadOf(answer.n) ?? pool.quote(answer.rate)?.ahead;
      return answer;
    },
    /** Since when a payment waits, in ms; undefined when the server doesn't know. @param {number} n @returns {Promise<number | undefined>} */
    since: (n) => question("since", n),
    /** A payment whole, as the server has it. @param {string} id @returns {Promise<Parameters<typeof import("/assets/moved.js")["opened"]>[0]>} */
    open: (id) => question("open", id),
  });
}
