// @ts-check
// What any amount is worth: a sheet over the page, a step in the browser's history, so Back closes it.
import { ALL, COIN, PEOPLE, big, group, known, people } from "./chain.js";
import { disc, look } from "./rings.js";

const $ = (/** @type {string} */ s) => /** @type {HTMLElement} */ (document.querySelector(s));
const sheet = /** @type {HTMLDialogElement} */ ($("#part")), fields = { coins: /** @type {HTMLInputElement} */ ($("#coins")), money: /** @type {HTMLInputElement} */ ($("#money")) };
const PICKS = /** @type {[number, string][]} */ ([[COIN, "One"], [COIN / 2, "A half"], [COIN / 10, "A tenth"], [COIN / 100, "A hundredth"], [COIN / 1000, "A thousandth"], [1, "A satoshi"]]);
let v = COIN / 100; // the amount shown, in satoshis

/** A number as people type it: "1,000", "0.5" and "0,5"; what isn't one amount, as "-5" or "1e3", is none. @param {string} text */
const typed = (text) => {
  if (/-|\d\s*[^\d.,'’\s]\s*\d/.test(text)) return NaN;
  const bare = text.replace(/[^\d.,]/g, "");
  return Number(bare.includes(".") || /^[1-9]\d{0,2}(,\d{3})+$/.test(bare) ? bare.replaceAll(",", "") : bare.replace(",", "."));
};
const dollars = (/** @type {number} */ d) => d >= 0.995 ? d.toLocaleString("en-US", { minimumFractionDigits: d < 1000 && d % 1 ? 2 : 0, maximumFractionDigits: d < 1000 ? 2 : 0 }) : d.toLocaleString("en-US", { maximumSignificantDigits: 2, maximumFractionDigits: 20 });

/** What there is to say of the amount. */
function say() {
  if (!(v > 0)) return ["Type an amount, or pick one."];
  if (v > ALL) return ["There will never be that much: 21 million is all."];
  const { addresses } = known, n = addresses?.over(v), each = (v * PEOPLE) / ALL, less = addresses && n ? Math.floor(100 * (1 - n / addresses.count)) : 0; // (how many times over all bitcoin would be needed for everyone)
  return [n ? `${people(v)}.` : "", less > 0 ? `${less} of every 100 addresses ${less === 1 ? "holds" : "hold"} less.` : "", `There is enough for ${each <= 1 ? "everyone alive" : each < 10 ? `${Math.floor(100 / each)} of every 100 people alive` : `one person in ${big(each) ?? group(each)}`} to have this much.`];
}

/** Draws the amount in one bitcoin's circle, or one bitcoin in the amount's. @param {HTMLInputElement} [from] the field being typed in keeps what was typed */
function show(from) {
  const some = v > 0 && v <= ALL, whole = some ? Math.max(v, COIN) : COIN, inner = 100 * Math.sqrt((some ? Math.min(v, COIN) : COIN) / whole);
  $("#piece").innerHTML = disc(whole, 0, 0, 100) + (inner < 100 ? `<circle r="${Math.max(inner, 0.4)}" fill="${look.light}" stroke="${look.dark}" stroke-width="${Math.min(1, inner / 4)}"/>` : "");
  if (from !== fields.coins) fields.coins.value = v > 0 ? (v / COIN).toLocaleString("en-US", { maximumFractionDigits: 8 }) : "";
  if (from !== fields.money) fields.money.value = known.price && v > 0 ? dollars((v / COIN) * known.price) : "";
  for (const f of Object.values(fields)) f.style.setProperty("--long", String([...f.value].reduce((long, c) => long + (/\d/.test(c) ? 0.6 : 0.3), 1)));
  fields.money.disabled = !known.price; fields.money.placeholder = known.price || known.price === undefined ? "" : "no price";
  for (const b of $("#picks").children) b.setAttribute("aria-pressed", String(Number(/** @type {HTMLElement} */ (b).dataset.v) === v));
  $("#who").innerHTML = say().filter(Boolean).map((line) => `<span>${line}</span>`).join("");
}

$("#picks").innerHTML = PICKS.map(([v, name]) => `<button data-v="${v}">${name}</button>`).join("");
$("#picks").addEventListener("click", (e) => {
  const pick = /** @type {Element} */ (e.target).closest("button");
  if (pick) { v = +/** @type {string} */ (pick.dataset.v); show(); }
});
fields.coins.addEventListener("input", () => { v = Math.round(typed(fields.coins.value) * COIN); show(fields.coins); });
const read = () => { v = known.price ? Math.round((typed(fields.money.value) / known.price) * COIN) : 0; show(fields.money); };
fields.money.addEventListener("input", read);
for (const f of Object.values(fields)) {
  f.addEventListener("focus", () => f.select());
  f.addEventListener("keydown", (e) => { if (e.key === "Enter") f.blur(); });
}

function sync() {
  const open = Boolean(history.state?.worth);
  if (open === sheet.open) return;
  if (open) { show(); sheet.showModal(); sheet.focus(); } else sheet.close();
}
$("#answer").onclick = () => { /** @type {any} */ (window).entryPlace.start(location.href, scrollY, { state: { worth: true } }); sync(); };
addEventListener("popstate", sync);
sheet.addEventListener("cancel", (e) => { e.preventDefault(); history.back(); });
$("#back").onclick = () => history.back();

/** Called with each new number, and once at the start. */
export function worth() {
  const from = Object.values(fields).find((f) => f === document.activeElement);
  if (sheet.open && from === fields.money && from.value) read(); // (dollars being typed stay as typed, at the new price)
  else if (sheet.open) show(from);
  else sync();
}
