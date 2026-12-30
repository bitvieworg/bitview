// @ts-check
// How a page reads Bitview's server: a limit on the server's silence, never on the whole answer, a failure in words a visitor reads, a Try again.

/** What the page's head asked for already, by address, each taken once. (A preload link's answer isn't used by Safari 27: it asks again.) @type {Record<string, Promise<Response>>} */
const asked = /** @type {any} */ (globalThis).asked ?? {};
/** Whether the page's head asked for it, and nobody has taken the answer. @param {string} url */
export const isAsked = (url) => url in asked;

/**
 * fetch, given up once nothing has arrived for `limit`: the wait starts again at each piece of the body, so a slow link's
 * answer is never cut off and a stalled one still ends. A caller's signal ends either part. `pieces()` gives the body as it
 * comes, for a page that can show its beginning.
 * @param {string} url @param {RequestInit & { limit?: number }} [init]
 */
export async function answered(url, { signal, limit = 30_000, ...init } = {}) {
  const late = new AbortController(), joined = signal ? AbortSignal.any([signal, late.signal]) : late.signal;
  // (The signal ends a fetch of its own; what the head asked for has none, and would wait for good.)
  const ended = /** @type {Promise<never>} */ (new Promise((_, no) => joined.addEventListener("abort", () => no(joined.reason), { once: true })));
  ended.catch(() => {});
  // (Named without its query: a list of series is one long word, wider than a phone.)
  const [path] = url.split("?");
  /** @template T @param {Promise<T>} next */
  const within = async (next) => {
    const timer = setTimeout(() => late.abort(), limit);
    try {
      return await Promise.race([next, ended]);
    } catch (error) {
      // Told by the signal: browsers name an aborted fetch differently. A fetch that never reached a server, or lost it, fails
      // as its own TypeError, in the browser's words ("Failed to fetch", "Load failed").
      if (late.signal.aborted) throw Object.assign(new Error(`This server didn't answer in time: ${path}`), { silent: true });
      throw error instanceof TypeError ? Object.assign(new Error(`This server couldn't be reached: ${path}`), { again: true }) : error;
    } finally {
      clearTimeout(timer);
    }
  };
  const early = asked[url];
  delete asked[url];
  const response = await within(early ?? fetch(url, { ...init, signal: joined }));
  const pieces = async function* () {
    const body = response.body?.getReader();
    for (let piece; body && !(piece = await within(body.read())).done; ) yield /** @type {Uint8Array<ArrayBuffer>} */ (piece.value);
  };
  // (The browser's own Response, its readers waiting piece by piece: wrapped in a new one, Chromium would put "Failed to
  // fetch" in place of these words.)
  for (const kind of /** @type {const} */ (["json", "text", "arrayBuffer", "blob"])) response[kind] = async () => new Response(new Blob(await Array.fromAsync(pieces())), { headers: response.headers })[kind]();
  return Object.assign(response, { pieces });
}

/**
 * The answer's JSON; one not ok fails in the server's own words where it gave some. A server that couldn't be reached, or
 * answered from 502 up (it's starting, or the way to it is broken), is asked twice more first, after 1 s and 2 s or a little over.
 * @param {string} url @param {RequestInit & { limit?: number }} [init]
 */
export async function json(url, init) {
  for (const wait of [1000, 2000, 0]) try {
    const response = await answered(url, init);
    if (response.ok) return await response.json();
    const { message = `The server answered ${response.status}.`, code } = (await response.json().catch(() => null))?.error ?? {};
    throw Object.assign(new Error(message), { again: response.status >= 502, code });
  } catch (error) {
    if (!wait || !(/** @type {any} */ (error).again)) throw error;
    // (Not on the second: pages that met one outage come back apart.)
    await new Promise((done) => setTimeout(done, wait * (1 + Math.random() / 2)));
  }
}

/** For the catch of a read of what to pay now: null while the server can't tell, its Bitcoin node silent for five minutes or its mempool not read yet. Any other failure stays one. @param {any} error */
export const untold = (error) => { if (error?.code === "state_updating") return null; throw error; };

/**
 * A failed read said in the page's words, and a Try again that calls `again`.
 * @param {unknown} error @param {() => void} again @param {string} [className] the button's
 */
export const failed = (error, again, className = "") => [
  Object.assign(document.createElement("p"), { textContent: error instanceof Error ? error.message : String(error) }),
  Object.assign(document.createElement("button"), { type: "button", className, textContent: "Try again", onclick: again }),
];
