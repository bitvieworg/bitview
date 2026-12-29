// @ts-check
// The few sentences the page fills from the day's read at the latest block: the sentence to quote, what pay to key holds, and
// why articles differ.
import { dated } from "/modules/bitview-charts/dates.js";
import { millions } from "./data.js";

/** @typedef {Awaited<ReturnType<typeof import("./data.js").year>>} Year */

/** The kind's exposed BTC at the latest block. @param {Year} y @param {import("./data.js").Kind} k */
const held = (y, k) => /** @type {number} */ (y.exposed[k].at(-1));

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));

/** The page's address, as a quote names it. */
const ADDRESS = "https://bitview.space/exposed/";

/** The sentence to quote, and its Copy button. @param {Year} y */
export function cite(y) {
  const says = quoteSays(/** @type {number} */ (y.total.at(-1)), /** @type {number} */ (y.share.at(-1)), y.block.time), quote = `${says} Source: Bitview, ${ADDRESS}`;
  $("copyline").textContent = quote;
  const copy = /** @type {HTMLButtonElement} */ ($("copy")), said = (/** @type {string} */ what) => ((copy.textContent = what), setTimeout(() => (copy.textContent = "Copy"), 2000));
  // (Two forms: pasted where text has links, Bitview is the link; pasted as plain text, the address is there in full. Over
  // plain http, as from a server of one's own, a browser has no clipboard to give: that fails too.)
  copy.onclick = () => Promise.try(() => navigator.clipboard.write([new ClipboardItem({ "text/plain": quote, "text/html": `${says} Source: <a href="${ADDRESS}">Bitview</a>` })])).then(() => said("Copied"), () => said("Copy failed"));
  copy.disabled = false;
}

/** Freeze or let them be taken: what pay to key holds. @param {Year} y */
export const unmoved = (y) => ($("p2pkleft").textContent = leftSays(held(y, "p2pk")));

/** An amount in millions, in words: "5.43 million". @param {number} v */
export const million = (v) => `${(v / 1e6).toFixed(2)} million`;

/** The sentence to quote, whole by itself: the day, the number, what it is and why. @param {number} exposed @param {number} share its part of all bitcoin @param {number} time */
const quoteSays = (exposed, share, time) =>
  `On ${dated(time, true)}, ${million(exposed)} bitcoin (${Math.round(share * 100)}% of all) were exposed to a future quantum computer, because their public key or spending script is already on the blockchain.`;

/** Why articles differ: the count by definition, then by date.
 * @param {{ total: Float64Array }} days the total each day, today so far the last @param {Year} y */
export function numbers({ total }, y) {
  const L = total.length - 1, p2pk = held(y, "p2pk"), p2tr = held(y, "p2tr");
  $("stairs").innerHTML = stairsSays(p2pk, p2tr, total[L]);
  $("lately").textContent = latelySays(total[L - 30], total[L - 7], total[L]);
}
/** The count by definition, each a step on the last. @param {number} p2pk @param {number} p2tr @param {number} all */
const stairsSays = (p2pk, p2tr, all) =>
  /** @type {[string, number][]} */ ([["Pay to key alone", p2pk], ["Add Taproot", p2pk + p2tr], ["Add bare multisig and every coin at an address that has spent", all]])
    .map(([name, v]) => `<div class="hk"><span class="n">${name}</span><span class="v">${millions(v)}</span><span class="split"><i class="x" style="width:${((v / all) * 100).toFixed(2)}%"></i></span></div>`).join("");
/** @param {number} month @param {number} week @param {number} now */
const latelySays = (month, week, now) => `It was ${millions(month)} BTC a month ago, ${millions(week)} a week ago and ${millions(now)} now: an article's number depends on the day it was written.`;

/** Freeze or let them be taken: what pay to key holds. @param {number} p2pk */
const leftSays = (p2pk) => `${millions(p2pk)} BTC`;

/** The room of each sentence here that fills in, at its widest, each digit a 0: none needs data, so the page keeps them
 * from its first paint. */
export function rooms() {
  const n = 9999999.99999999;
  /** @type {Record<string, string>} */
  const says = { copyline: `${quoteSays(n, 1, Date.UTC(2026, 8, 30))} Source: Bitview, ${ADDRESS}`, stairs: stairsSays(n, n, n * 3), lately: latelySays(n, n, n), p2pkleft: leftSays(n) };
  return Object.entries(says).map(([id, text]) => /** @type {const} */ ([id, [text.replace(/\d/g, "0")]]));
}
