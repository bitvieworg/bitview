// @ts-check
// What waits for the coming blocks right now, and which of them yours is in: a payment found by its ID, or a usual one with the fee you paid.
import * as waits from "./waits.js";
import { USUAL, usualFee } from "/assets/fee.js";
import { clock, dated, local } from "/modules/bitview-charts/dates.js";
import { $, announce, clamp, colour, drawings, keep, light, lost, sheet, TURN, whole } from "./draw.js";

const SHOWN = 5, ROW = 54, EACH = 10, READ = 15_000, OLD = 60_000; // blocks drawn, their height, payments to a dot; how often it reads while it's looked at, and after how long without an answer it says so
const NAMES = ["next", "2nd", "3rd", "4th", "5th"], PARTS = [0, 0.1, 0.25, 0.5, 0.75, 0.9, 1], LEAST = 0.1; // `PARTS`: where in a block its `feeRange` is read; `LEAST`: sat per vbyte, under which no node passes a payment on

/** @typedef {{ nTx: number, blockVSize: number, feeRange: number[] }} Block  `feeRange`: from the lowest fee in it to the highest, sat per vbyte */
/** What the server knows of a payment. In a block: which, and since when, ms. Waiting: its fee, sats, its size, vbytes, and the rate it's ranked by, which counts the payments it's taken with. Nothing: its node doesn't know it.
 * @typedef {{ height?: number, at?: number, rate?: number, fee?: number, size?: number }} Found */
/** @param {string} id @returns {Promise<Found>} */
export async function find(id, again = false) {
  const { confirmed, block_height, block_time } = await waits.ask(`tx/${id}/status`); if (confirmed) return { height: block_height, at: block_time * 1000 };
  const { effectiveFeePerVsize, fee, vsize } = await waits.ask(`v1/cpfp/${id}`);
  if (effectiveFeePerVsize === undefined && !again) { await new Promise((done) => setTimeout(done, 3000)); return find(id, true); } // (a block that comes between the two questions, or a server a moment behind, looks as if it were lost)
  return { rate: effectiveFeePerVsize, fee, size: vsize };
}
/** @typedef {{ audible: boolean, for: () => string, set: (id: string) => void }} Bell  `for`: the ID of the payment it rings for, or "" */

export function pay(/** @type {Bell} */ bell) {
  const canvas = $("#queue"), slide = /** @type {HTMLInputElement} */ ($("#fee")), field = /** @type {HTMLInputElement} */ ($("#txid")); /** @type {Block[]} */ let blocks = []; let price = 0, sending = 0, read = 0, seen = false, reading = false, unread = false;
  /** @type {number | undefined} */ let chosen; // the fee set by hand, sat per vbyte
  let id = "", failed = false; /** @type {Found | undefined} */ let found; // the payment asked for by its ID, whether that failed, and what's known of it
  /** @type {{ since?: number } | undefined} */ let behind;
  // What it takes to be in a block: more than the best fee it leaves for the block after it. Its own lowest is often less, since small cheap payments fill its last gap; but the server gives that best fee without the highest twentieth, so the lowest counts where it's more.
  const needs = (/** @type {number} */ i) => Math.max(blocks[i].feeRange[0], blocks[i + 1]?.feeRange[6] ?? 0);
  const yours = () => found?.rate ?? chosen, most = () => Math.max(20, needs(0) * 4), TOP = Number(slide.max);
  const money = (/** @type {number} */ cents) => (cents > 99 ? `$${(cents / 100).toFixed(2)}` : `${cents >= 9.95 ? Math.round(cents) : cents.toFixed(1)} cents`);
  /** The block a fee gets into, and how far from its top. */
  const place = (/** @type {number} */ rate) => {
    const at = blocks.findIndex((_, i) => rate >= needs(i)); if (at < 0) return { at: blocks.length, down: 1 };
    const fees = blocks[at].feeRange, k = fees.findLastIndex((fee) => fee <= rate); if (k < 0) return { at, down: 1 }; if (k === fees.length - 1) return { at, down: 0 };
    return { at, down: 1 - (PARTS[k] + (PARTS[k + 1] - PARTS[k]) * ((rate - fees[k]) / (fees[k + 1] - fees[k]))) };
  };
  const stale = () => !!behind || waits.now() - read > OLD;
  /** Where one that pays so much is: in which block, and when that comes. @param {number} rate @returns {[string, string]} */
  const where = (rate) => { const { at } = place(rate); return at < SHOWN ? [`in ${at ? "or near " : ""}the ${NAMES[at]} block`, `about ${(at + 1) * 10} minutes from now on average`] : ["further back than the 5th block", "about an hour from now or more"]; };
  const changes = () => (behind ? `${behind.since ? "Bitview has heard nothing from its Bitcoin node since" : "Bitview is still catching up"}, so this may have changed.` : stale() ? "There’s been no connection since, so this may have changed." : "Higher fees can still come in and go first.");
  /** What became of the payment asked for. */
  const sent = () => {
    const typed = field.value.trim();
    if (!id) return typed ? "That isn’t a transaction ID: 64 letters and digits, 0 to 9 and a to f." : "Your wallet shows it, often as “txid”.";
    if (!found || (found.rate !== undefined && !blocks.length)) return failed || (found && unread) ? "It can’t be read right now. Trying again." : "Looking for it.";
    if (found.at) { const deep = waits.tip() - (found.height ?? 0) + 1; return `It’s in. Your payment has been in a block since ${dated(local(found.at), true)}, ${clock(local(found.at))}.${deep > 1 ? ` ${deep === 2 ? "One more block has" : `${whole(deep - 1)} more blocks have`} come on top of it since.` : ""}`; }
    if (found.rate === undefined) return "Bitview’s Bitcoin node doesn’t know this payment. It may not have been sent yet, a newer version may have taken its place, or it waited so long that it was dropped.";
    const [block, then] = where(found.rate), when = clock(local(read)); return stale() ? `At ${when}, your payment was ${block}. ${changes()}` : `As of ${when}, your payment is ${block}, ${then}. ${changes()}`;
  };
  const say = () => {
    $("#sent").textContent = sent(); if (!blocks.length) return;
    const all = blocks.reduce((sum, block) => sum + block.nTx, 0), room = blocks.length === 1 && blocks[0].blockVSize < 990_000, when = clock(local(read)), next = money(sending * 100), rate = yours(), fee = found?.fee ?? (rate ?? 0) * USUAL, each = fee / (found?.size ?? USUAL);
    $("#queued").textContent = `${whole(all)} ${stale() ? "were" : "are"} waiting, ten to a dot. ${room ? `The next block ${stale() ? "had" : "has"} room for all of them.` : `To be in the next block, a usual payment ${stale() ? `should have paid about ${next} at ${when}` : `should pay a fee of about ${next} right now`}.`}`;
    $("#told").hidden = !bell.audible || !found?.rate || stale(); $("#told").textContent = bell.for() === id ? "Don’t ring" : "Ring when it’s in a block";
    $("#paid").textContent = rate === undefined ? "" : money((fee * price) / 1e6); $("#sats").textContent = rate === undefined ? "Wallets often call it the network fee." : `${whole(Math.round(fee))} sats, or ${each < 10 ? each.toFixed(2) : Math.round(each)} sat per vbyte`; slide.ariaValueText = $("#paid").textContent || "not set";
    if (chosen === undefined) $("#place").textContent = ""; else { const [block, then] = where(chosen); $("#place").textContent = `${stale() ? "At" : "As of"} ${when}, a usual payment with this fee would ${stale() ? `have been ${block}.` : `be ${block}, ${then}, however long it has waited already.`} ${changes()}`; }
  };
  const draw = () => {
    const [c, w] = sheet(canvas), LEFT = 64, wide = w - LEFT, deep = ROW - 14, faint = stale() ? 0.4 : 1, shown = blocks.slice(0, SHOWN), many = Math.ceil(Math.max(...shown.map((block) => block.nTx)) / EACH), rows = Math.max(5, Math.floor(deep / Math.sqrt((wide * deep) / many))), step = deep / rows; // (dots as large as the fullest block allows)
    const across = Math.min(step, wide / Math.ceil(many / rows)), rate = yours(), own = rate === undefined ? undefined : place(rate), row = own ? Math.min(own.at, SHOWN) : -1, ink = colour("--ink"), soft = colour("--soft");
    c.textBaseline = "middle";
    const dots = (/** @type {number} */ y, /** @type {number} */ n, /** @type {number} */ minutes, fades = false) => { c.fillStyle = light(minutes); for (let i = 0; i < n; i++) { c.globalAlpha = faint * (fades ? 0.5 * (1 - (i % rows) / rows) ** 1.5 : 1); c.beginPath(); c.arc(LEFT + (Math.floor(i / rows) + 0.5) * across, y + ((i % rows) + 0.5) * step, Math.min(across, step) * 0.36, 0, TURN); c.fill(); } c.globalAlpha = faint; };
    const label = (/** @type {number} */ y, /** @type {number} */ i, /** @type {string} */ name, time = "") => { c.fillStyle = ink; c.font = `${i === row ? 600 : 500} 16px Jost`; c.textAlign = "left"; c.fillText(name, 0, y + deep / 2 - (time ? 9 : 0)); c.fillStyle = soft; c.font = "500 14px Jost"; c.fillText(time, 0, y + deep / 2 + 10); };
    NAMES.forEach((name, i) => { const y = i * ROW + 7; if (shown[i]) dots(y, Math.ceil(shown[i].nTx / EACH), i * 12); label(y, i, name, `${(i + 1) * 10} min`); }); // (a block that nothing waits for yet has its row all the same: the page never moves)
    if (blocks.length > SHOWN) { dots(SHOWN * ROW + 7, Math.floor(wide / across) * rows, 60, true); label(SHOWN * ROW + 7, SHOWN, "later"); }
    c.globalAlpha = 1; if (!own) return; // (no dot before it's yours)
    const long = row < shown.length ? (shown[row].nTx / EACH / rows) * across : wide, x = LEFT + 8 + clamp(row < SHOWN ? own.down : 0.5) * (long - 16), y = row * ROW + 7 + deep / 2;
    for (const [r, name] of /** @type {const} */ ([[12, "--ground"], [8.5, "--ink"]])) { c.fillStyle = colour(name); c.beginPath(); c.arc(x, y, r, 0, TURN); c.fill(); }
  };
  const show = () => { if (!blocks.length) return say(); slide.value = String((TOP * Math.log(Math.max(LEAST, yours() ?? needs(0)) / LEAST)) / Math.log(most() / LEAST)); slide.disabled = false; say(); drawings.get(canvas)?.(); };
  /** Asks for the payment; what comes after another was asked for is left. */
  async function seek() {
    const asked = id; if (!id || found?.at) return;
    try { const known = await find(asked); if (asked === id) { found = known; failed = false; } } catch (error) { console.warn(error); if (asked === id) failed = true; }
  }
  async function look() {
    if (reading || document.hidden) return; reading = true;
    try {
      const [queue, prices, fees, health] = await Promise.all([waits.ask("v1/fees/mempool-blocks"), waits.ask("v1/prices"), waits.ask("v1/fees/precise"), waits.behind().catch(() => ({})), seek()]);
      if (queue.length) { blocks = queue; price = prices.USD; sending = usualFee(fees) * price; behind = health; read = behind?.since ?? waits.now(); }
      unread = false;
    } catch (error) { console.warn(error); behind = await waits.behind().catch(() => behind); unread = !blocks.length; }
    lost(canvas, unread);
    reading = false; show();
  }
  field.addEventListener("input", async () => {
    const [named = ""] = field.value.toLowerCase().match(/(?<![0-9a-z])[0-9a-f]{64}(?![0-9a-z])/) ?? [], other = named !== id;
    if (other) { id = named; found = chosen = undefined; failed = false; }
    show(); if (!other || !id) return;
    field.blur(); await seek(); if (id !== named) return;
    show(); announce(sent());
  });
  $("#told").addEventListener("click", () => bell.set(bell.for() === id ? "" : id));
  document.addEventListener("bell", async () => { say(); await seek(); show(); }); // (set or gone off, here or at the timer)
  slide.addEventListener("input", () => { id = field.value = ""; found = undefined; chosen = LEAST * (most() / LEAST) ** (Number(slide.value) / TOP); show(); });
  new IntersectionObserver(([entry]) => { seen = entry.isIntersecting; if (seen && waits.now() - read > READ) look(); }, { rootMargin: "300px" }).observe($("#your-payment"));
  setInterval(() => { if (seen || !blocks.length) look(); }, READ);
  document.addEventListener("visibilitychange", () => { if (seen) look(); });
  keep(canvas, () => { if (blocks.length) draw(); }); look();
}
