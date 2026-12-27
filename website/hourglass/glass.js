// @ts-check
// The glass: a still photograph of it as it stands today, today's sand falling as a film over it, and, when somebody asks for it, the film of all the years since 2009.
// The films are fetched whole and played from memory, as the server gives no part of a file. Every number comes from the film's own time and the chain, never from a clock beside it.
//
// |               | press            | film is in      | it can't be had             | its end | page hidden, or glass out of sight | light turns dark, or back        | less motion asked for  |
// | today         | asks for film    | -               | the still, without a word   | again   | stands, then goes on               | the other still, the other film  | the still alone        |
// | getting ready | today            | running         | today, the button says so   | -       | the film waits, then runs          | the other film is asked for      | -                      |
// | running       | stops            | -               | today, the button says so   | today   | stands, then goes on               | the other one, at the same day   | goes on, by halvings   |
// | stopped       | goes on          | -               | today, the button says so   | -       | stopped                            | the other one, at the same day   | stopped                |
//
// A phone that turns, a new block and a late answer change nothing of this: all is placed by the glass, and the numbers are written again.
import { all, exist, first, known, onNews, ready, whole } from "./chain.js";
import { place } from "./number.js";
import { HALVINGS, bitcoinBy, day } from "./schedule.js";

const FROM = day("2009-12-31"), TO = day("2026-12-27"), LEAD = 1.6, YEARS = 5; // the film: the end of 2009 stands for so many seconds, then the days to the one it was made on pass in so many, evenly
const LOOKS = [...HALVINGS.map((at) => LEAD + (YEARS * (at - FROM)) / (TO - FROM)).filter((at) => at < LEAD + YEARS), LEAD + YEARS - 0.05]; // where it stops for a look when less motion is asked for: the first picture after each halving, and its last
/** How high the upper sand reaches over the neck and how far under it the pile's edge lies, in mm, evenly through the years (brain, notes/mono/new-pages-20261223/hourglass/sand/years.py). @type {[number, number][]} */
const SAND = [[85.0,108.0], [80.4,103.6], [76.3,99.5], [72.7,94.5], [69.3,89.4], [66.1,84.0], [64.2,81.4], [62.5,78.9], [60.6,76.4], [58.6,74.0], [56.4,71.6], [53.9,69.2], [51.8,67.4], [50.3,66.2], [48.8,65.2], [47.2,64.0], [45.4,62.8], [43.5,61.6], [41.7,60.4], [40.3,59.7], [39.2,59.2], [38.0,58.6], [36.9,58.2], [35.6,57.6], [34.1,57.0], [32.6,56.5], [31.8,56.1], [31.0,55.9], [30.0,55.6], [29.0,55.3], [28.0,55.0]];

const el = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
const header = /** @type {HTMLElement} */ (document.querySelector("header")), button = el("turn"), falls = /** @type {NodeListOf<HTMLVideoElement>} */ (document.querySelectorAll("video.now")), years = /** @type {HTMLVideoElement} */ (el("years"));
const dark = matchMedia("(prefers-color-scheme: dark)"), calm = matchMedia("(prefers-reduced-motion: reduce)");
const say = (/** @type {string} */ id, /** @type {string} */ text) => { const e = el(id); if (e.textContent !== text) e.textContent = text; };

const PLAY = "M6 4l10 6-10 6z", SAYS = { today: ["See it fill from 2009", PLAY], getting: ["Getting ready", "M4 10h0M10 10h0M16 10h0"], running: ["Stop", "M7 4.5v11M13 4.5v11"], stopped: ["Go on", PLAY], lost: ["The film didn’t load. Try again", PLAY] };
let state = /** @type {keyof typeof SAYS} */ ("today"), look = 0, aim = /** @type {[number, "running" | "stopped"]} */ ([0, "running"]); // (aim: where the film is to go on, and how, once it is in)
/** @param {keyof typeof SAYS} next */
function be(next) {
  const was = state;
  state = next;
  say("act", SAYS[next][0]), button.querySelector("path")?.setAttribute("d", SAYS[next][1]);
  if (next !== "running" && next !== "stopped") years.classList.remove("on"), header.classList.remove("filling"), tellToday();
  el("aloud").ariaLive = "polite"; // (spoken from the first press on)
  if (next === "running") say("aloud", was === "stopped" ? "The hourglass goes on filling." : "The hourglass fills, from 2009 to today.");
  move();
}
/** The glass and the necks that are in the window. @type {Set<Element>} */ const seen = new Set();
/** Lets run what is to run, and stand what is to stand. */
function move() {
  const first = !document.hidden && seen.has(falls[0]), runs = first && state === "running";
  for (const fall of falls) !document.hidden && seen.has(fall) && !(fall === falls[0] && (state === "running" || state === "stopped")) && !calm.matches ? fall.play().catch(() => {}) : fall.pause(); // (refused in Low Power Mode until something is pressed: then the still stands)
  runs && !calm.matches ? years.play().catch((error) => { if (error.name !== "AbortError") be("lost"); }) : years.pause();
  clearTimeout(look);
  if (state === "stopped") look = setTimeout(() => header.classList.contains("filling") && say("aloud", `In ${el("year").textContent}, ${el("exist").textContent} bitcoin existed and ${el("left").textContent} were still to come.`), 200); // (its last picture may still come; after a change of light the numbers are today's until the other film shows its own)
  if (runs && calm.matches) look = setTimeout(() => {
    const next = LOOKS.find((at) => at > years.currentTime + 0.01);
    next ? (years.currentTime = next, move()) : be("today");
  }, 1500);
}

// --- What it says ---
function tellToday() {
  const left = all() - exist();
  place(...(known.chain ? /** @type {const} */ ([whole(left), whole(exist())]) : /** @type {const} */ ([whole(Math.round(left / 10_000) * 10_000), `${(exist() / 1e6).toFixed(1)} million`])), ...SAND[SAND.length - 1]);
  if (state !== "getting") say("aloud", `${el("exist").textContent} bitcoin exist today, ${el("left").textContent} are still to come.`);
  const part = ((left / all()) * 100).toLocaleString("en-US", { maximumSignificantDigits: 1 }); // (0.7 one day, never 0)
  say("pace", known.chain ? `The number of new bitcoin halves about every four years, so the last ${part}% takes until about 2140.` : `Both numbers are worked out from the date${known.trouble ? ", as Bitcoin’s records can’t be read just now" : " while Bitcoin’s records are being read"}.`);
}
/** @param {number} second of the film */
function tellThen(second) {
  const part = Math.min(1, Math.max(0, (second - LEAD + 1 / 30) / YEARS)), at = FROM + part * (TO - FROM), out = Math.min(exist(), Math.floor(bitcoinBy(at)));
  const i = Math.min(SAND.length - 2, Math.floor(part * (SAND.length - 1))), on = part * (SAND.length - 1) - i, [high, low] = SAND[i].map((from, k) => from + on * (SAND[i + 1][k] - from)), year = new Date(at * 86_400_000).getUTCFullYear();
  place(whole(all() - out), whole(out), high, low, year);
  say("year", String(year)), say("a-day", `About ${whole(7200 / 2 ** Math.floor(-Math.log2(1 - out / 21e6)))} new bitcoin a day`); // (144 blocks of 50 bitcoin, halved each time half of what was left is out)
}

// --- The films ---
/** @type {Map<string, Promise<string>>} */ const had = new Map();
/** @param {string} name */
function bring(name) {
  const film = had.get(name) ?? fetch(import.meta.resolve(`/hourglass/${name}-${dark.matches ? "night" : "day"}.bin`)).then(async (answer) => { if (!answer.ok) throw new Error(`${name}: ${answer.status}`); return URL.createObjectURL(new Blob([await answer.arrayBuffer()], { type: "video/mp4" })); });
  return had.set(name, film), film;
}
/** Today's sand, over the still as soon as it is in. */
async function pour() {
  const film = bring("today"), src = await film.catch(() => null);
  if (had.get("today") !== film) return; // (put away meanwhile)
  if (!src) return void had.delete("today");
  for (const fall of falls) fall.src = src;
  move();
}
for (const fall of falls) fall.addEventListener("playing", () => fall.classList.add("on"));
/** Shows the years, from where they are to go on. */
async function show() {
  be("getting");
  const film = bring("years"), src = await film.catch(() => null);
  if (had.get("years") !== film) return; // (put away meanwhile: another light, or the page was left)
  if (!src) had.delete("years");
  if (state !== "getting") return; // (given up)
  if (!src) return be("lost");
  if (years.src !== src) years.src = src;
  years.currentTime = aim[0], be(aim[1]);
}
years.addEventListener("error", () => { had.delete("years"); if (state !== "today") be("lost"); });
years.addEventListener("ended", () => be("today"));
/** Each picture of the years as it comes on the screen. @param {number} _ @param {VideoFrameCallbackMetadata} picture */
function shown(_, picture) {
  years.requestVideoFrameCallback(shown);
  if (state === "running" || state === "stopped") years.classList.add("on"), header.classList.add("filling"), tellThen(picture.mediaTime);
}
years.requestVideoFrameCallback(shown);

button.addEventListener("click", () => {
  if (state === "running") return be("stopped");
  if (state === "stopped") return be("running");
  if (state === "getting") return be("today");
  for (const film of [...falls, years]) film.play().catch(() => {}); // (in the press itself: Low Power Mode lets a film play from then on)
  aim = [0, "running"], show();
});
document.addEventListener("visibilitychange", move);
calm.addEventListener("change", () => { if (!calm.matches) pour(); for (const fall of falls) fall.classList.remove("on"); move(); });
/** Puts every film away; the stills stand, and where the years were is kept. */
function empty() {
  if (state === "running" || state === "stopped") aim = [years.currentTime, state];
  for (const film of had.values()) film.then(URL.revokeObjectURL, () => {});
  had.clear();
  for (const film of [...falls, years]) film.classList.remove("on"), film.removeAttribute("src"), film.load(); // (without its load the old film plays on unseen, and shows itself again)
}
/** Brings the films back, for the light as it is now. */
function refill() {
  if (!calm.matches) pour();
  if (state !== "today" && state !== "lost") show();
}
dark.addEventListener("change", () => { empty(), refill(); });
// (Safari empties the films of a page it keeps for the way back: they would lie black over the glass.)
addEventListener("pagehide", empty), addEventListener("pageshow", (event) => { if (event.persisted) refill(); });
const eye = new IntersectionObserver((news) => { for (const { target, isIntersecting } of news) isIntersecting ? seen.add(target) : seen.delete(target); move(); });
for (const fall of falls) eye.observe(fall);
onNews(() => { if (state === "today" || state === "lost") el("aloud").ariaLive = "off", tellToday(); }); // (a new block doesn't speak up)
await ready;
if (state === "today") tellToday(); // (else it was pressed meanwhile)
first.then(() => document.readyState === "complete" ? undefined : new Promise((done) => addEventListener("load", done, { once: true }))).then(() => { if (!calm.matches) pour(); }); // (after the still and the page itself)
