// @ts-check
// What an open page follows, one way for every page: the newest block, and the live price (chain and mempool,
// `GET /api/oracle/price`).

/**
 * Looks at once, then `every` ms after each look ends, never two at once: only while the page can be seen, unless
 * `whileHidden` says otherwise, and at once when it's shown again.
 *
 * `silent` is called once `patience` ms have passed since a look began and none has called `heard`: well before a look on
 * a dead connection is given up, as when a phone wakes, and not for one that fails between two good ones. The time
 * nobody looks doesn't count.
 * @param {number} every
 * @param {(stopped: AbortSignal, heard: () => void) => Promise<number | void>} look one look, which calls `heard` once the page has the newest; a number is the wait after it in place of `every`
 * @param {number} patience
 * @param {() => void} silent
 * @param {() => boolean} [whileHidden]
 * @returns {() => void} stops
 */
function follow(every, look, patience, silent, whileHidden = () => false) {
  const stop = new AbortController(), stopped = stop.signal;
  let timer = 0, quiet = 0, looking = false;
  const heard = () => {
    clearTimeout(quiet);
    quiet = 0;
  };
  const next = async () => {
    if (stopped.aborted) return;
    if (document.hidden && !whileHidden()) return heard();
    quiet ||= setTimeout(silent, patience);
    if (looking) return;
    clearTimeout(timer);
    looking = true;
    let wait;
    try {
      wait = await look(stopped, heard);
    } finally {
      looking = false;
      timer = setTimeout(next, wait ?? every);
    }
  };
  document.addEventListener("visibilitychange", next, { signal: stopped });
  next();
  return () => {
    stop.abort();
    heard();
  };
}

/** Ends a question that's stopped, or not answered within 10 s: a stalled connection never answers or fails by itself. */
const inTime = (/** @type {AbortSignal} */ stopped) => {
  const signal = AbortSignal.any([stopped, AbortSignal.timeout(10_000)]);
  // https://bugs.webkit.org/show_bug.cgi?id=329251: remove once Safari ships 325360@main.
  signal.addEventListener("abort", () => {});
  return signal;
};

/**
 * Tells a page of each new block, by hash, so one replaced at the same height is told too; at first, of the one that
 * stands. It asks which is the newest each second, the same question for every page, so a CDN answers it for all.
 *
 * `told` reads what the page shows of it, by reads of the page's own, which end by themselves: nothing is asked
 * meanwhile. A block it's done with isn't told again. `false` says that what it read is from before the block (a CDN
 * keeps each answer a second): told again in a second. One that throws is told again in 3 s, so a page whose reads fail
 * doesn't ask for them each second, and one failure alone is mended before `looked` tells of it.
 * @param {(hash: string) => unknown} told
 * @param {object} [options]
 * @param {() => boolean} [options.whileHidden] whether to go on in a tab nobody sees, asked at each look
 * @param {(ok: boolean) => void} [options.looked] true, after each look: the page has the newest block; false, once: it
 *   hasn't for 5 s, whatever fails or never answers, so what it shows may be old. For a page to say so
 * @returns {() => void} stops watching
 */
export function watchTip(told, { whileHidden, looked = () => {} } = {}) {
  let last = "";
  return follow(1000, async (stopped, heard) => {
    let hash = last;
    try {
      const answer = await fetch("/api/blocks/tip/hash", { signal: inTime(stopped) });
      if (!answer.ok) throw new Error(`the newest block: the server answered ${answer.status}`);
      hash = await answer.text();
      if (hash !== last && (await told(hash)) === false) return;
    } catch (error) {
      if (stopped.aborted) return;
      console.warn(error);
      return hash === last ? undefined : 3000;
    }
    last = hash;
    if (stopped.aborted) return;
    heard();
    looked(true);
  }, 5000, () => looked(false), whileHidden);
}

/**
 * @typedef {object} Reading
 * @property {number | null} price dollars per bitcoin; null until the first answer
 * @property {number} readAt when the price was last read (ms since the epoch), 0 before the first
 * @property {number} missedSince when asking began to fail, or an answer to take longer than two and a half rounds of asking (ms since the epoch), 0 while it answers
 */

/**
 * Asks `client.getLivePrice` every `every` ms. `told` hears every change of price or of reach. Within its 10 s an ask
 * has get() ask a failing server again (doubling, jittered, after Retry-After), so a page shows the price missed within
 * seconds rather than after get()'s minute of retries. The browser's HTTP cache revalidates each ask (the server sends
 * max-age=1 and an ETag), so an unchanged price costs a 304.
 * @param {{ getLivePrice(options?: { signal?: AbortSignal, memCache?: boolean }): Promise<unknown> }} client
 * @param {number} every ms between asks: 1000 for a page about the price, longer where it's a detail
 * @param {(reading: Reading) => void} told
 * @returns {() => void} stops watching
 */
export function watchLivePrice(client, every, told) {
  /** @type {Reading} */
  const reading = { price: null, readAt: 0, missedSince: 0 };
  const missed = () => {
    if (reading.missedSince) return;
    reading.missedSince = Date.now();
    told({ ...reading });
  };
  return follow(every, async (stopped, heard) => {
    try {
      const price = await client.getLivePrice({ signal: inTime(stopped), memCache: false });
      if (typeof price !== "number" || !Number.isFinite(price)) throw new Error(`live price: not a number (${price})`);
      heard();
      reading.readAt = Date.now();
      if (price !== reading.price || reading.missedSince) {
        reading.price = price;
        reading.missedSince = 0;
        told({ ...reading });
      }
    } catch (error) {
      if (stopped.aborted) return;
      missed();
      console.warn(error);
    }
  }, 2.5 * every, () => reading.price !== null && missed());
}
