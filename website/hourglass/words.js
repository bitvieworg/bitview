// @ts-check
// The numbers and their sentences, before anything asks for the graphics chip: they never depend on it. Read again twice a
// minute, so a new block shows in the number and the line under it.
import { json } from "/assets/read.js";
import { GRAINS, PER_GRAIN, grainsBy, learn } from "./schedule.js";
import { numberPicture } from "./number.js";

const TOTAL = GRAINS * PER_GRAIN;
/** The latest block, and what there was at it. `all`: what will exist one day, in whole bitcoin. It's rounded here, once, and what's left is the rest of it, so every number on the page adds up. */
async function read() {
  /** @type {{ start: number, data: number[] }[]} */ const [left, exist, time] = await json("/api/series/bulk?index=height&start=-1&series=unmined_supply,circulating_supply,timestamp");
  const all = Math.round(left.data[0] + exist.data[0]);
  return { all, exist: Math.floor(exist.data[0]), left: all - Math.floor(exist.data[0]), height: left.start, time: time.data[0] };
}
export const today = Date.now() / 86_400_000;
export const whole = (/** @type {number} */ n) => Math.floor(n).toLocaleString("en-US");
const el = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
export const sentence = el("foot"), exist = el("exist"), number = el("up"), button = /** @type {HTMLButtonElement} */ (el("turn"));
const PLAY = "M6 4l10 6-10 6z", ACTS = { watch: ["See it fill from 2009", PLAY], stop: ["Stop", "M7 4.5v11M13 4.5v11"], go: ["Go on", PLAY], wait: ["Getting ready", "M4 10h0M10 10h0M16 10h0"] };
/** What a press does now, which the button says; none: nothing to press while a hand has the glass. @param {keyof typeof ACTS | null} act */
export function offer(act) {
  button.hidden = !act;
  if (act) say("act", ACTS[act][0]), button.querySelector("path")?.setAttribute("d", ACTS[act][1]);
}
const say = (/** @type {string} */ id, /** @type {string} */ text) => { const e = el(id); if (e.textContent !== text) e.textContent = text; };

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
await Promise.race([first, new Promise((late) => setTimeout(late, 2500))]); // (then the date stands in, until the chain answers)
json("/api/series/circulating_supply/month1?start=0").then((months) => learn(months.data), () => {}); // (for a flip: without it the years go by the halvings alone)
/** What will exist one day; without an answer, December 2026's, which moves by thousandths. */
export const all = () => known.chain?.all ?? 20_999_770;
/** From the chain as it stands; without an answer, by the calendar. */
export const bitcoinLeft = () => known.chain?.left ?? (GRAINS - grainsBy(today)) * PER_GRAIN;
/** What stands under the number in the glass. */
export const UNDER = "bitcoin still to come";
export const written = () => whole(known.chain?.left ?? Math.round(bitcoinLeft() / 10_000) * 10_000);

/** @type {number | null} */ let shown = null; // the day the glass shows while its sand runs
/** While the sand runs, the lines under the glass say when and how many; else they speak of today. @param {number | null} day */
export function count(day) { if (day !== shown) shown = day, sentence.classList.toggle("past", day !== null), under(); }
function under() {
  if (shown !== null) return say("line", String(new Date(shown * 86_400_000).getUTCFullYear())), say("pace", `${whole(grainsBy(shown) * PER_GRAIN)} bitcoin existed`);
  say("line", "There can never be more than 21 million");
  const part = ((bitcoinLeft() / TOTAL) * 100).toLocaleString("en-US", { maximumSignificantDigits: 1 }); // (0.7 one day, never 0)
  say("pace", known.chain ? `The flow halves about every four years, so the last ${part}% of all bitcoin takes until about 2140.` : `Both numbers are worked out from the date${known.trouble ? ", as Bitcoin’s records can’t be read just now" : " while Bitcoin’s records are being read"}.`);
}
/** @type {Set<() => void>} */ const emptied = new Set();
/** Calls back when the browser has emptied every canvas, as WebKit does, without a word, when its graphics process ends (a tab that waited on an iPhone). @param {() => void} then */
export const onEmptied = (then) => { emptied.add(then); };
const dot = document.createElement("canvas"), dots = /** @type {CanvasRenderingContext2D} */ (dot.getContext("2d")), mark = () => dots.fillRect(0, 0, 128, 128);
dot.width = dot.height = 128, mark();
for (const seen of ["visibilitychange", "pointerdown", "keydown", "scrollend"]) addEventListener(seen, () => {
  if (document.hidden || dots.getImageData(64, 64, 1, 1).data[3]) return;
  mark();
  for (const then of emptied) then();
}, true);
/** Keeps a number standing in the glass of a picture. @param {string} id its canvas @param {() => string} words @returns {() => void} writes it again */
export function standing(id, words) {
  const canvas = /** @type {HTMLCanvasElement} */ (el(id)), write = () => {
    const w = canvas.width = Math.round(canvas.clientWidth * devicePixelRatio), h = w * 2; // (half as wide as the glass's picture is high)
    canvas.height = Math.round(canvas.clientHeight * devicePixelRatio);
    if (w && h) canvas.getContext("2d")?.drawImage(numberPicture(w, h, words(), UNDER), 0, 0);
  };
  return new ResizeObserver(write).observe(canvas), onEmptied(write), write;
}
const write = standing("digits", written); // until the live glass draws its own, and for the film
function tell() {
  say("number", `${written()} ${UNDER}`), write(), under();
  say("out", known.chain ? whole(known.chain.exist) : `${((TOTAL - bitcoinLeft()) / 1e6).toFixed(1)} million`);
}
tell(), onNews(tell);
setInterval(() => { if (!document.hidden) look(); }, 30_000);
