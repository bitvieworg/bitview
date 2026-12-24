// @ts-check
// The first screen: what it says while one goes back from one block to all of them. The picture is in back.js, the parts under it in parts.js.
import { back } from "./back.js";
import { FIRST, read, readToday } from "./data.js";
import { parts } from "./parts.js";
import { bitcoin, count, wait } from "./words.js";
/** @typedef {import("./data.js").Known} Known @typedef {import("./back.js").Now} Now */

const MINUTE = 60, NEWS = 365 * 86400; // for how long a spend is the page's first word, in seconds
const UNSURE = "Couldn’t check just now whether any has moved.";
const TODAY = 3 * 3600; // how old the block may be up to which "Still there today" is said: they come every ten minutes, and since 2017 none took longer than 2 hours and 19 minutes
const EACH = 50, ALL = 21_350; // the bitcoin in a block, and the blocks left on December 24, 2026: for a visitor whose film and list both failed

const $ = (/** @type {string} */ s) => /** @type {HTMLElement} */ (document.querySelector(s));
const big = $(".big"), fate = $("#fate");
/** @type {Known | undefined} */ let known;
/** @type {Now | null} */ let now = null;

const say = (/** @type {string} */ amount) => { big.textContent = amount; big.classList.toggle("slim", amount.startsWith("1")); };

/** Now, in seconds; a clock that is behind is taken for the newest block's. @param {{ time: number }} at */
const clock = (at) => Math.max(Date.now() / 1000, at.time);

/** One sentence, in which only the number grows; under it whose it is, and what became of it. */
function tell() {
  if (now) {
    const all = known?.list.blocks.filter((b) => !b.moved && b.height !== FIRST).length ?? Infinity, so = Math.max(1, now.count) * EACH, left = Math.floor(known?.unmoved ?? Infinity);
    say(count(now.count < all ? Math.min(so, left) : left)); // (all of them: with the fees some hold)
  }
  if (!known) return;
  const { at, sure, last } = known, today = clock(at);
  if (!sure) fate.textContent = UNSURE;
  else if (today - last.time > NEWS) fate.textContent = "Still there today.";
  else fate.innerHTML = `<b>${bitcoin(last.bitcoin)} moved ${wait(Math.min(last.time, today - MINUTE), today)} ago.</b>`;
}

/** The page's address handed to the phone to send on, or copied where there's nothing to hand it to. */
document.addEventListener("click", async (e) => {
  const button = /** @type {HTMLElement} */ (e.target).closest("button[data-send]");
  if (!button) return;
  const url = new URL(/** @type {string} */ (button.getAttribute("data-send")), location.href).href;
  try {
    if (navigator.share) await navigator.share({ title: document.title, url });
    else { await navigator.clipboard.writeText(url); button.textContent = "Link copied"; }
  } catch (error) {
    if (/** @type {Error} */ (error).name !== "AbortError") { button.textContent = "Couldn’t send"; throw error; }
  }
});

const today = readToday();
/** The pictures under the first screen come as one nears them, and all of them once the film is in or the visitor goes down: a fast scroll on a slow line met empty places. */
const under = new Promise((go) => { $("video").addEventListener("loadeddata", go, { once: true }); addEventListener("scroll", go, { once: true, passive: true }); });
const bring = () => { for (const img of $("#parts").querySelectorAll("img")) img.loading = "eager"; };
/** @type {Promise<void> | null} */ let checking = null; // one check at a time, so none ends after a later one
const check = () => checking ??= (async () => {
  const before = known;
  const heard = await read(before);
  known = { ...heard, sure: heard.sure && clock(heard.at) - heard.at.time <= TODAY };
  tell();
  if (known.last.height !== before?.last.height || known.list !== before.list || known.sure !== before.sure) {
    parts($("#parts"), known, await today);
    under.then(bring);
  }
})().catch((error) => { console.error(error); if (!known) fate.textContent = UNSURE; }).finally(() => { checking = null; }); // (the next minute asks again)

back($(".first"), (moment) => { now = moment; tell(); }).catch((error) => { now = { time: 0, count: ALL }; $(".far").hidden = true; tell(); throw error; }); // (without its days nothing moves: the desk, under the whole number)
check().then(() => document.documentElement.removeAttribute("data-drawing"));
setInterval(() => { if (!document.hidden) check(); }, MINUTE * 1000);
for (const again of ["visibilitychange", "online"]) addEventListener(again, () => { if (!document.hidden) check(); });
