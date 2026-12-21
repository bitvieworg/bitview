// @ts-check
// How a page reads Bitview's server: a limit on the answer beginning, a failure in words a visitor reads, a Try again.

/**
 * fetch, limited only until the answer begins, so a slow link's body is never cut off. A caller's signal ends either part.
 * @param {string} url @param {RequestInit & { limit?: number }} [init]
 */
export async function answered(url, { signal, limit = 30_000, ...init } = {}) {
  const late = new AbortController(), timer = setTimeout(() => late.abort(), limit);
  const joined = signal ? AbortSignal.any([signal, late.signal]) : late.signal;
  // https://bugs.webkit.org/show_bug.cgi?id=329251: remove once Safari ships 325360@main.
  joined.addEventListener("abort", () => {});
  try {
    return await fetch(url, { ...init, signal: joined });
  } catch (error) {
    // Told by the signal: browsers name an aborted fetch differently. A fetch that never reached a server fails as its own
    // TypeError, in the browser's words ("Failed to fetch", "Load failed").
    if (late.signal.aborted) throw new Error("This server didn't answer in time.");
    throw error instanceof TypeError ? new Error("This server couldn't be reached.") : error;
  } finally {
    clearTimeout(timer);
  }
}

/** The answer's JSON; one not ok fails in the server's own words where it gave some. @param {string} url @param {RequestInit & { limit?: number }} [init] */
export async function json(url, init) {
  const response = await answered(url, init);
  if (!response.ok) throw new Error((await response.json().catch(() => null))?.error?.message ?? `The server answered ${response.status}.`);
  return response.json();
}

/**
 * A failed read said in the page's words, and a Try again that calls `again`.
 * @param {unknown} error @param {() => void} again @param {string} [className] the button's
 */
export const failed = (error, again, className = "") => [
  Object.assign(document.createElement("p"), { textContent: error instanceof Error ? error.message : String(error) }),
  Object.assign(document.createElement("button"), { type: "button", className, textContent: "Try again", onclick: again }),
];
