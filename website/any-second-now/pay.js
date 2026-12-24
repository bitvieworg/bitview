// @ts-check
// What waits for the coming blocks right now, and in which of them a usual payment would be with the fee you paid.
import * as waits from "./waits.js";
import { clock, local } from "/modules/bitview-charts/dates.js";
import { $, clamp, colour, drawings, keep, light, sheet, TURN, whole } from "./draw.js";

const USUAL = 141; // vbytes: one coin in, two out, at the commonest kind of address
const SHOWN = 5, ROW = 54, EACH = 10, READ = 15_000, OLD = 60_000; // blocks drawn, their height, payments to a dot; how often it reads while it's looked at, and after how long without an answer it says so
const NAMES = ["next", "2nd", "3rd", "4th", "5th"], PARTS = [0, 0.1, 0.25, 0.5, 0.75, 0.9, 1], LEAST = 0.1; // `PARTS`: where in a block its `feeRange` is read; `LEAST`: sat per vbyte, under which no node passes a payment on

/** @typedef {{ nTx: number, blockVSize: number, feeRange: number[] }} Block  `feeRange`: from the lowest fee in it to the highest, sat per vbyte */
export function pay() {
  const canvas = $("#queue"), slide = /** @type {HTMLInputElement} */ ($("#fee")); /** @type {Block[]} */ let blocks = []; let price = 0, read = 0, seen = false, reading = false, mine = false; // `mine`: the fee has been set by hand
  /** @type {{ since?: number } | undefined} */ let behind;
  const least = () => blocks[0].feeRange[0], most = () => Math.max(20, least() * 4), TOP = Number(slide.max);
  const rate = () => (mine ? LEAST * (most() / LEAST) ** (Number(slide.value) / TOP) : Math.ceil(least() * 100) / 100), cents = (/** @type {number} */ rate) => (rate * USUAL * price) / 1e6;
  const some = (/** @type {number} */ n) => (n >= 9.95 ? String(Math.round(n)) : n.toFixed(1)), money = (/** @type {number} */ n, /** @type {string} */ unit) => (n > 99 ? `$${(n / 100).toFixed(2)}` : some(n) + unit);
  /** The block a fee gets into, and how far from its top. */
  const place = (/** @type {number} */ rate) => {
    const at = blocks.findIndex((block) => rate >= block.feeRange[0]); if (at < 0) return { at: blocks.length, down: 1 };
    const fees = blocks[at].feeRange, k = fees.findLastIndex((fee) => fee <= rate); if (k === fees.length - 1) return { at, down: 0 };
    return { at, down: 1 - (PARTS[k] + (PARTS[k + 1] - PARTS[k]) * ((rate - fees[k]) / (fees[k + 1] - fees[k]))) };
  };
  const stale = () => !!behind || waits.now() - read > OLD;
  const say = () => {
    const all = blocks.reduce((sum, block) => sum + block.nTx, 0), room = blocks.length === 1 && blocks[0].blockVSize < 990_000, r = rate(), { at } = place(r), when = clock(local(read)), fee = money(cents(Math.ceil(least() * 100) / 100), " cents");
    $("#queued").textContent = `A payment arrives in a block, a batch of a few thousand, and the highest fees go first. ${whole(all)} ${stale() ? "were" : "are"} waiting, ten to a dot. ${room ? `The next block ${stale() ? "had" : "has"} room for all of them.` : `To be in the next one, a usual payment ${stale() ? `needed a fee of about ${fee} at ${when}` : `needs a fee of about ${fee} right now`}.`}`;
    $("#paid").textContent = money(cents(r), " cents"); $("#sats").textContent = `${whole(Math.round(r * USUAL))} sats, or ${r < 10 ? r.toFixed(2) : Math.round(r)} sat per vbyte`; slide.ariaValueText = $("#paid").textContent;
    const block = at < SHOWN ? `in the ${NAMES[at]} block` : "later than the 5th block", then = at < SHOWN ? `about ${(at + 1) * 10} minutes from now on average` : "about an hour from now or more";
    $("#place").textContent = `${stale() ? "At" : "As of"} ${when}, a usual payment with this fee would ${stale() ? `have been ${block}.` : `be ${block}, ${then}, however long it has waited already.`} ${behind ? `${behind.since ? "Bitview has heard nothing from its Bitcoin node since" : "Bitview is still catching up"}, so this may have changed.` : stale() ? "There’s been no connection since, so this may have changed." : "Higher fees can still come in and go first."}`;
  };
  const draw = () => {
    const [c, w] = sheet(canvas), LEFT = 64, RIGHT = 90, wide = w - LEFT - RIGHT, deep = ROW - 14, faint = stale() ? 0.4 : 1, shown = blocks.slice(0, SHOWN), many = Math.ceil(Math.max(...shown.map((block) => block.nTx)) / EACH), rows = Math.max(5, Math.floor(deep / Math.sqrt((wide * deep) / many))), step = deep / rows; // (dots as large as the fullest block allows)
    const across = Math.min(step, wide / Math.ceil(many / rows)), own = place(rate()), row = Math.min(own.at, SHOWN), ink = colour("--ink"), soft = colour("--soft");
    c.textBaseline = "middle";
    const dots = (/** @type {number} */ y, /** @type {number} */ n, /** @type {number} */ minutes, fades = false) => { c.fillStyle = light(minutes); for (let i = 0; i < n; i++) { c.globalAlpha = faint * (fades ? 0.5 * (1 - (i % rows) / rows) ** 1.5 : 1); c.beginPath(); c.arc(LEFT + (Math.floor(i / rows) + 0.5) * across, y + ((i % rows) + 0.5) * step, Math.min(across, step) * 0.36, 0, TURN); c.fill(); } c.globalAlpha = faint; };
    const label = (/** @type {number} */ y, /** @type {number} */ i, /** @type {string} */ name, time = "", fee = "") => { c.fillStyle = ink; c.font = `${i === row ? 600 : 500} 16px Jost`; c.textAlign = "left"; c.fillText(name, 0, y + deep / 2 - (time ? 9 : 0)); c.textAlign = "right"; c.fillText(fee, w, y + deep / 2); c.fillStyle = soft; c.font = "500 14px Jost"; c.textAlign = "left"; c.fillText(time, 0, y + deep / 2 + 10); };
    shown.forEach((block, i) => { const y = i * ROW + 7; dots(y, Math.ceil(block.nTx / EACH), i * 12); label(y, i, NAMES[i], `${(i + 1) * 10} min`, `from ${money(cents(block.feeRange[0]), "¢")}`); });
    if (blocks.length > SHOWN) { dots(SHOWN * ROW + 7, Math.floor(wide / across) * rows, 60, true); label(SHOWN * ROW + 7, SHOWN, "later"); }
    const long = row < shown.length ? (shown[row].nTx / EACH / rows) * across : wide, x = LEFT + 8 + clamp(row < SHOWN ? own.down : 0.5) * (long - 16), y = row * ROW + 7 + deep / 2;
    c.globalAlpha = 1; for (const [r, name] of /** @type {const} */ ([[12, "--ground"], [8.5, "--ink"]])) { c.fillStyle = colour(name); c.beginPath(); c.arc(x, y, r, 0, TURN); c.fill(); }
  };
  const show = () => { if (!mine) slide.value = String((TOP * Math.log(rate() / LEAST)) / Math.log(most() / LEAST)); canvas.style.height = `${(Math.min(blocks.length, SHOWN) + Number(blocks.length > SHOWN)) * ROW}px`; $("#your-payment").hidden = false; say(); drawings.get(canvas)?.(); };
  async function look() {
    if (reading || document.hidden) return; reading = true;
    try {
      const [queue, prices, health] = await Promise.all([waits.ask("v1/fees/mempool-blocks"), waits.ask("v1/prices"), waits.behind().catch(() => ({}))]);
      if (queue.length) { const kept = mine ? rate() : 0; blocks = queue; price = prices.USD; behind = health; read = behind?.since ?? waits.now(); if (mine) slide.value = String((TOP * Math.log(kept / LEAST)) / Math.log(most() / LEAST)); }
    } catch (error) { console.warn(error); }
    reading = false; if (blocks.length) show();
  }
  slide.addEventListener("input", () => { mine = true; show(); });
  new IntersectionObserver(([entry]) => { seen = entry.isIntersecting; if (seen && waits.now() - read > READ) look(); }, { rootMargin: "300px" }).observe($("#your-payment"));
  setInterval(() => { if (seen || !blocks.length) look(); }, READ);
  document.addEventListener("visibilitychange", () => { if (seen) look(); });
  keep(canvas, () => { if (blocks.length) draw(); }); look();
}
