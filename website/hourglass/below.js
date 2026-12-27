// @ts-check
// What comes under the glass, on live figures: how the sand falls less and less, the glass when all of it is out, and when the neck next closes.

import { local, monthYear } from "/modules/bitview-charts/dates.js";
import { failed, json } from "/assets/read.js";
import { all, exist, first, known, look, onNews, ready, whole } from "./chain.js";

const ERA = 210_000 * 50, YEARS = [2009, 2012, 2016, 2020, 2024, 2028, 2032, 2036, 2040];
const el = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
/** When a block was made, in seconds. @param {number} height @returns {Promise<number>} */
const madeAt = async (height) => (await json(`/api/series/timestamp/height?start=${height}&limit=1`)).data[0];
const monthOf = (/** @type {number} */ seconds) => monthYear(local(seconds * 1000), true);
const some = (/** @type {number} */ n) => n.toLocaleString("en-US", { maximumFractionDigits: 1 });

const HEAPS = [[1138, 258], [789, 183], [564, 131], [389, 92], [268, 66], [198, 48], [123, 35], [90, 26]]; // each picture's size, all drawn to one scale
const LEFT = 0.21, WIDE = 0.58; // where in its picture a heap begins, and how much of it it takes
/** The new bitcoin of each four years as heaps; what is still to come is dotted. @param {number} out */
function eras(out) {
  el("eras").innerHTML = HEAPS.map(([wide, high], i) => {
    const its = ERA / 2 ** i, before = ERA * 2 * (1 - 0.5 ** i), full = Math.min(1, Math.max(0, (out - before) / its)), now = full > 0 && full < 1;
    // The heap of today is orange from its left side as far as it's made, by area: it is as good as a triangle.
    const far = full < 0.5 ? Math.sqrt(full / 2) : 1 - Math.sqrt((1 - full) / 2), cut = (LEFT + far * WIDE) * 100;
    const picture = (/** @type {string} */ how) => `<img ${how} width="${wide}" height="${high}" fetchpriority="low" src="/hourglass/heap-${i}.webp" alt="">`;
    const much = its >= 1e6 ? `${+(its / 1e6).toFixed(2)} million` : whole(Math.round(its / 1000) * 1000);
    return `<li style="--of:${(wide / HEAPS[0][0]).toFixed(4)}"><i>${full < 1 ? picture('class="dotted"') : ""}${full ? picture(now ? `style="clip-path:inset(0 ${(100 - cut).toFixed(1)}% 0 0)"` : "") : ""}</i><p><b>${much}</b>${YEARS[i]} to ${YEARS[i + 1]}${now ? `<br>${whole(Math.round((out - before) / 1000) * 1000)} so far, ${Math.round(full * 100)}%` : ""}</p></li>`;
  }).join("");
}

const HALF_EVERY = 210_000, ADJUST = 2016;
/**
 * When the neck next closes by half. Blocks go on at their recent pace only until the next adjustment, which brings them back to
 * about ten minutes. @param {number} height @param {number} now @param {number} then the time of the block ADJUST before, in seconds
 */
function halving(height, now, then) {
  const era = Math.floor(height / HALF_EVERY), at = (era + 1) * HALF_EVERY, to = at - height, soon = Math.min(to, ADJUST - (height % ADJUST));
  const wait = soon * ((now - then) / ADJUST) + (to - soon) * 600, day = (50 / 2 ** era) * 144;
  const month = monthOf(now + wait);
  el("when").textContent = `is around ${month}`, el("from").textContent = `from ${month}`;
  el("next").textContent = `The latest is block ${whole(height)}; the halving comes at ${whole(at)}, in about ${whole(wait / 86_400)} days.`;
  el("read").textContent = `All of this is counted from Bitcoin’s own records, up to block ${whole(height)}, made on ${new Date(now * 1000).toLocaleString("en-US", { month: "long", day: "numeric", year: "numeric", hour: "2-digit", minute: "2-digit", hourCycle: "h23", timeZoneName: "short" }).replace(" at ", ", ")}.`;
  el("before").textContent = some(day), el("after").textContent = some(day / 2);
}

let since = 0; // the block of the halving that the page names
async function dates() {
  const { height, time } = /** @type {NonNullable<typeof known.chain>} */ (known.chain), last = height - (height % HALF_EVERY);
  halving(height, time, await madeAt(height - ADJUST));
  if (since !== last) el("since").textContent = `since ${monthOf(await madeAt(last))}`, since = last;
}
/** What the page can't say just now and why, with a way to ask again; nothing once it can. @param {string} [what] @param {unknown} [error] */
function lost(what, error) {
  const [why, again] = what ? failed(error, () => { lost(), look().then(draw); }) : [];
  el("lost").replaceChildren(...(what && why && again ? [Object.assign(document.createElement("p"), { textContent: what }), why, again] : []));
}
/** @returns {Promise<void>} */
async function draw() {
  eras(exist()), el("all").textContent = whole(all()), el("gone").textContent = whole(21_000_000 - all());
  if (!known.chain) return known.trouble ? lost("Bitcoin’s records can’t be read just now, so these numbers are worked out from the date.", known.trouble) : undefined;
  await dates().then(() => lost(), (error) => { if (!since) lost("The day of the next halving can’t be worked out just now.", error); }); // (missed later: what shows stays, until the next block)
}
const still = /** @type {HTMLImageElement} */ (document.querySelector(".photo img"));
if (!still.complete) await new Promise((done) => { still.onload = still.onerror = done; }); // (the heaps' pictures would share a slow line with it; asked for as it comes in, they are in before the page's load, and today's film waits for that)
await ready;
let drawn = draw(); // (at once: what comes in late above pushes down what is being read)
onNews(() => { drawn = draw(); });
first.then(() => drawn).then(() => document.documentElement.removeAttribute("data-drawing"));
