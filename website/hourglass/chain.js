// @ts-check
// What Bitview says of the chain, for every number on the page. Read again twice a minute, so a new block shows.
import { json } from "/assets/read.js";
import { bitcoinBy, learn } from "./schedule.js";

/** The latest block, and what there was at it. `all`: what will exist one day, in whole bitcoin. It's rounded here, once, and what's left is the rest of it, so every number on the page adds up. */
async function read() {
  /** @type {{ start: number, data: number[] }[]} */ const [left, exist, time] = await json("/api/series/bulk?index=height&start=-1&series=unmined_supply,circulating_supply,timestamp");
  const all = Math.round(left.data[0] + exist.data[0]);
  return { all, exist: Math.floor(exist.data[0]), height: left.start, time: time.data[0] };
}
/** What the chain last said, and why it says nothing. @type {{ chain?: Awaited<ReturnType<typeof read>>, trouble?: unknown }} */
export const known = {};
/** @type {Set<() => void>} */ const waiting = new Set();
/** Calls back when a block has come, or the reason why nothing does. @param {() => void} then */
export const onNews = (then) => { waiting.add(then); };
let asking = false;
/** Reads the chain again; an answer missed later leaves what shows, true at the block it names. */
export async function look() {
  if (asking) return;
  asking = true;
  const was = known.chain?.height;
  try {
    known.chain = await read(), known.trouble = undefined;
  } catch (error) {
    known.trouble = error;
  }
  asking = false;
  if (!known.chain || known.chain.height !== was) for (const then of waiting) then();
}
/** The first answer, or its failure. */
export const first = look();
json("/api/series/circulating_supply/month1?start=0").then((months) => learn(months.data), () => {}); // (for the film: without it the years go by the halvings alone)
setInterval(() => { if (!document.hidden) look(); }, 30_000);
/** When the numbers can be said: at that answer, or without it after a while (then the date stands in, until the chain answers). */
export const ready = Promise.race([first, new Promise((late) => setTimeout(late, 2500))]);

export const whole = (/** @type {number} */ n) => Math.floor(n).toLocaleString("en-US");
/** What will exist one day; without an answer, December 2026's, which moves by thousandths. */
export const all = () => known.chain?.all ?? 20_999_770;
/** What exists; without an answer, by the calendar. */
export const exist = () => known.chain?.exist ?? bitcoinBy(Date.now() / 86_400_000);
