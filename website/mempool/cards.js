// @ts-check
// One payment in words: its amount, why it stands where it does, and its card. Every look of the page below the first screen says a payment through these.
import { paint } from "./colours.js";
import { LONG, ordinary } from "./fees.js";
import { open } from "./levels.js";
import { ask } from "./server.js";
import { capital, fee, many, money, number, short, span } from "./words.js";
/** @import { Payment } from "./server.js" */

/** `usd`: its amount; `tone`: that amount's step (colours.js). @typedef {Payment & { usd: number, tone: number }} Shown */
/** One group, made ready to draw. `high` and `low` are the rates it takes; `you` when yours stands in it, `part` of the way through; its own `time` only when that isn't the group's.
 * @typedef {{ k: number, name: string, list: Shown[], time: string, high: number, low: number, you: null | { part: number, says: string, time: string } }} Group */

/** What an amount means, for all of them: said once on the page. @param {Payment[][]} lists */
export const amountsMean = (lists) =>
  lists.every((list) => list.every((p) => p.change))
    ? "Amounts include what comes back to the sender, like change in a shop."
    : "An amount is the most that was sent: change that went to a new address can’t be told apart.";
/** What is still in this one's amount. @param {Payment} p */
export const withChange = (p) => (p.change ? ", change included" : "");

/** Under a dollar in cents, as fees are. Never rounded up, or one "under $100" would say $100.00. @param {Shown} p */
function amount(p) {
  if (p.value && p.usd < 1) return fee(p.value);
  if (p.usd >= 1 && p.usd < 1000) return `$${(Math.floor(p.usd * 100) / 100).toFixed(2)}`;
  return money(p.value).replace(".0 ", " ");
}
/** On a bead. @param {Shown} p */
export const face = (p) => (p.self ? "to self" : short(p.usd));
/** In a sentence. @param {Shown} p */
export const named = (p) => (p.self ? "sent to self" : `${amount(p)}${withChange(p)}`);

/** Why a payment stands where its fee alone wouldn't put it; nothing when the fee explains it. @param {Shown} p @param {Group} group */
export function why(p, { k, high, low }) {
  const rate = p.fee / p.v, times = p.v / ordinary();
  if (rate > 1.5 * high) return "it spends bitcoin from other payments that are still waiting, so it can’t go before they do";
  if (rate < low / 1.5) return "a later payment that spends it pays for both";
  if (!k || times < 1.5) return "";
  return `it takes up as much space as ${times < 3 ? times.toFixed(1).replace(".0", "") : number(Math.round(times))} ordinary payments, so its ${fee(p.fee)} counts like ${fee(rate * ordinary())}`;
}

/** The payments of a group worth a stop, in words: the highest fee, then the largest amount. One that is both stands once.
 * @param {Group} group @returns {{ p: Shown, says: string, note: string }[]} */
export function picks(group) {
  const most = (/** @type {"fee" | "value"} */ what) => group.list.reduce((a, p) => (p[what] > a[what] ? p : a)), dearest = most("fee"), largest = most("value");
  const reason = why(dearest, group), note = reason && `${capital(reason)}.`;
  if (dearest === largest) return [{ p: dearest, says: `${amount(largest)}, the largest${withChange(largest)}, at the highest fee, ${fee(dearest.fee)}`, note }];
  return [
    { p: dearest, says: `${fee(dearest.fee)}, the highest fee, ${dearest.self ? "" : "on "}${named(dearest)}`, note },
    { p: largest, says: `${amount(largest)}, the largest${withChange(largest)}. Fee ${fee(largest.fee)}`, note: "" },
  ];
}

/** @param {number} seconds */
const waited = (seconds) => (seconds < 60 ? "less than a minute" : seconds < 300 ? `${Math.round(seconds / 60)} min` : seconds <= LONG ? span(seconds) : seconds < 86400 ? `${Math.round(seconds / 3600)} hours` : many(Math.round(seconds / 86400), "day"));
/** Opens one payment. @param {Shown} p @param {Group} group */
export function card(p, group) {
  const reason = why(p, group);
  open(document.querySelector(".level") ? "Back" : "The line", "single", (el) => {
    el.innerHTML = `<article style="${paint(group.k, p.tone)}"><button aria-label="Close">×</button>
      <h2>${p.self ? "Sent to self" : amount(p)}</h2>
      <p class="change">${p.change ? "with any change that comes back" : p.self ? "all of it goes back to an address it came from" : "sent, at most"}</p>
      <dl><dt>Fee</dt><dd>${fee(p.fee)}</dd><dt>Waiting for</dt><dd class="waited">…</dd><dt>Arrives in</dt><dd>${group.time}</dd></dl>
      ${reason && `<p>${capital(reason)}.</p>`}
      <a href="/explorer/tx/${p.id}">See it in Explorer ›</a></article>`;
    const close = /** @type {HTMLButtonElement} */ (el.querySelector("button"));
    close.onclick = () => history.back();
    el.onclick = ({ target }) => { if (target === el) history.back(); };
    ask(`/api/v1/transaction-times?txId[]=${p.id}`).then(([since]) => {
      if (since) /** @type {HTMLElement} */ (el.querySelector(".waited")).textContent = waited(Math.max(0, Date.now() / 1000 - since));
    }, (error) => console.warn(error));
  });
}
