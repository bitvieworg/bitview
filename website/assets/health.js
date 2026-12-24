// @ts-check
// Whether Bitview works right now, in a sentence anyone can read: the one Logs and Support show, from /health.
import { answered } from "/assets/read.js";

/** @typedef {{ state: "ok" | "late" | "off", words: string, block?: { height: number, ago: string } }} Health */

const MINUTE = 60, HOUR = 3600;
/** (A number stays on its unit's line.) */
const count = (/** @type {number} */ n, /** @type {string} */ what) => `${n.toLocaleString("en-US")}\u00a0${what}${n === 1 ? "" : "s"}`;
const span = (/** @type {number} */ s) => {
  const hours = Math.floor(s / HOUR), minutes = Math.floor((s % HOUR) / MINUTE);
  return [hours && count(hours, "hour"), (minutes || !hours) && count(minutes, "minute")].filter(Boolean).join(" ");
};
/** (A block's time is its miner's clock's, which can run ahead: just found then.) */
const ago = (/** @type {number} */ s) => (s < MINUTE ? "a moment ago" : `${span(s)} ago`);

/** @returns {Promise<Health>} */
async function health() {
  let response, body;
  try {
    response = await answered("/health", { cache: "no-store", limit: 10_000 });
    body = await (response.ok ? response.json() : response.json().catch(() => null));
  } catch {
    return navigator.onLine
      ? { state: "off", words: "Bitview can't be reached from here right now. If other sites open, the fault is most likely Bitview's, not yours. This page keeps asking." }
      : { state: "off", words: "This device is offline, so it can't ask Bitview how it is." };
  }
  if (body?.error?.code === "state_updating") return { state: "off", words: "Bitview is starting up and can't answer yet. This page will say when it can." };
  if (!response.ok) return { state: "off", words: `Bitview isn't working right now: it answers with error ${response.status}. This page keeps asking.` };
  // (Every age by the server's own clock: a visitor's can be wrong.)
  const now = Date.parse(body.timestamp) / 1000, age = now - body.last_indexed_at_unix, behind = body.blocks_behind;
  const block = { height: body.indexed_height, ago: ago(age) };
  if (body.node_silent_since) return { state: "late", block, words: `Bitview is working, but its numbers may be late: the Bitcoin node it reads stopped answering ${ago(now - Date.parse(body.node_silent_since) / 1000)}.` };
  if (behind > 1) return { state: "late", block, words: `Bitview is working, but its numbers are ${count(behind, "bitcoin block")} late until it has caught up.` };
  // (How often: of the past year's blocks, 159 came after an hour or more; since 2015, four after two.)
  if (age >= 2 * HOUR) return { state: "late", block, words: `Bitview is working, but its numbers may be late: the last bitcoin block it has was found ${ago(age)}, and so long a wait comes less than once a year.` };
  if (behind) return { state: "ok", block, words: "Bitview is working, and adding a new bitcoin block to its numbers right now." };
  return { state: "ok", block, words: `Bitview is working and up to date: the last bitcoin block was found ${ago(age)}.${age >= HOUR ? " A wait of an hour or more is chance, not a fault: it comes every two or three days." : ""}` };
}

/**
 * Asks now, then every 10 seconds while the page is seen, and shows each answer.
 * @param {(health: Health) => void} show
 * @returns {() => void} asks at once, for a page that has just seen something change
 */
export function watch(show) {
  let next = 0, turn = 0;
  const ask = async () => {
    clearTimeout(next);
    if (document.hidden) return;
    const mine = ++turn, said = await health();
    // (Asked again meanwhile: that answer is the newer.)
    if (mine !== turn) return;
    show(said);
    next = setTimeout(ask, 10_000);
  };
  document.addEventListener("visibilitychange", ask);
  for (const change of ["online", "offline"]) addEventListener(change, ask);
  ask();
  return ask;
}
