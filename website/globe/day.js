// @ts-check
// The past 24 hours, block by block: the Earth turned to the country whose pool found the last one, and round its rim, as
// hours round a clock, a pin for each block: from this minute at the top, clockwise back in time.
import { KINDS, key, kindOf, paint } from "./colours.js";
import { countryOf, nameOf, series } from "./data.js";
import { grown, inks } from "./inks.js";
import { drawBead, drawPins } from "./light.js";
import { drawGlobe, picture, turnTo, word } from "./near.js";
import { slider } from "./slide.js";
import { COUNTRIES } from "/assets/pools/places.js";
import { count, escaped, settled } from "./words.js";

/** @typedef {{ height: number, time: number, slug: string }} Block */

const DAY = 86_400, TAU = 2 * Math.PI;
/** Blocks in a day at one every ten minutes. */
const USUAL = 144;
/** More blocks than any day has had for years. */
const ASKED = 260;
export async function readDay() {
  const [{ data: slugs, end }, { data: times }] = await series(["block_pool", "timestamp"], `index=height&start=-${ASKED}`), now = Date.now() / 1000;
  return /** @type {Block[]} */ (slugs.map((/** @type {string} */ slug, /** @type {number} */ i) => ({ slug, height: end - slugs.length + i, time: times[i] }))).filter(({ time }) => time > now - DAY);
}
const since = (/** @type {number} */ time) => Math.max(0, Math.round((Date.now() / 1000 - time) / 60));
/** The same where there's little room. */
const short = (/** @type {number} */ time) => (since(time) < 1 ? "now" : since(time) < 100 ? `${since(time)} min ago` : `${Math.round(since(time) / 60)} h ago`);
const ago = (/** @type {number} */ time) => {
  const minutes = since(time), [n, unit] = minutes < 90 ? [minutes, "minute"] : [Math.round(minutes / 60), "hour"];
  return minutes < 1 ? "just now" : `${n} ${unit}${n === 1 ? "" : "s"} ago`;
};

const bead = (/** @type {Block} */ block) => paint(kindOf(block.slug).lacquer);
/** Who found the last block, in a line: the first thing the page says, before its pictures are ready. */
export function tellFresh(/** @type {HTMLElement} */ fresh, /** @type {Block[]} */ blocks, cut = false) {
  const last = blocks[blocks.length - 1];
  fresh.innerHTML = `<small>Newest block${cut ? " read" : ""}</small><span style="${bead(last)}">${escaped(nameOf(last.slug))}, ${short(last.time)}</span>`;
}

/** @param {HTMLElement} box @param {{ line: HTMLElement, steps: HTMLElement, told: HTMLElement, tally: HTMLElement, fresh: HTMLElement }} words @param {Block[]} blocks @param {import("./light.js").Surface} earth */
export function drawDay(box, { line, steps, told, tally, fresh }, blocks, earth) {
  /** Whether the server is out of reach; the block being read, and the turn of the Earth. */
  let cut = false, read = blocks.length - 1, turn = turnTo(COUNTRIES.CN), ball = /** @type {import("./near.js").Ball} */ ([0, 0, 0]);
  const slide = slider(), facing = () => {
    const country = countryOf(blocks[read].slug, "began");
    return country ? turnTo(country) : turn;
  };
  /** How far round the clock a time is, from the top. (Back in time clockwise: the other way round was read twice by both readers, 12-24.) */
  const angle = (/** @type {number} */ time) => -TAU / 4 + ((Date.now() / 1000 - time) / DAY) * TAU;
  const draw = picture(box, (pen, width, height) => {
    const room = Math.min(width / 2 - 60 * grown, height / 2 - 34), long = room * 0.3, R = room - long - 6, [x, y] = [width / 2, height / 2], r = Math.max(3.6, R * 0.028);
    ball = [x, y, R];
    const country = countryOf(blocks[read].slug, "began");
    drawGlobe(pen, earth, turn, ball, height, country ? [country] : []);
    const at = (/** @type {number} */ a, /** @type {number} */ far) => /** @type {[number, number]} */ ([x + Math.cos(a) * far, y + Math.sin(a) * far]);
    for (const kind of [...KINDS].reverse()) drawPins(pen, blocks.filter((block, i) => kindOf(block.slug) === kind && i !== read).map(({ time, slug }) => ({ up: 1, stands: 1, z: 1, foot: at(angle(time), R), head: at(angle(time), R + long) })), r, inks.post, kind.lacquer, 0.7);
    // The one being read stands out by its size.
    const { time, slug } = blocks[read], head = at(angle(time), R + long);
    pen.beginPath();
    pen.moveTo(...at(angle(time), R));
    pen.lineTo(...head);
    pen.lineWidth = 1.6;
    pen.stroke();
    drawBead(pen, ...head, r * 2.6, kindOf(slug).lacquer);
    // (The hours say which way the time goes.)
    return word(x, y - room - 21, "Now", "hour") + word(x, y + room + 21, "12 hours ago", "hour") + word(x + room + 6 + 25 * grown, y, "6 h ago", "hour") + word(x - room - 6 - 25 * grown, y, "18 h ago", "hour") + word(16, 26, "Each pin<br>is one block", "hour from");
  });
  function say() {
    const { slug, height, time } = blocks[read], country = countryOf(slug, "began");
    told.innerHTML = `<b>${escaped(nameOf(slug))}</b><span>${country ?? "Country not known"}<br>Block ${count(height)}, ${ago(time)}</span>`;
    const [newer, older] = steps.querySelectorAll("button");
    [older.disabled, newer.disabled] = [!read, read === blocks.length - 1];
    tellFresh(fresh, blocks, cut);
    tally.innerHTML = key(KINDS.map((kind) => blocks.filter(({ slug }) => kindOf(slug) === kind).length));
    line.textContent = cut ? "The server can’t be reached, so newer blocks may be missing. The page keeps trying." : settled(`${blocks.length} blocks in the past 24 hours, clockwise from the newest. They come by chance, one about every ten minutes: ${USUAL} on a usual day.`);
    box.ariaValueNow = String(blocks.length - 1 - read);
    box.ariaValueMax = String(blocks.length - 1);
    box.ariaValueText = told.textContent;
  }
  /** Reads a block: the Earth turns to its country. */
  function to(/** @type {number} */ i) {
    read = i;
    say();
    const off = facing() - turn;
    slide({ from: turn, to: turn + Math.atan2(Math.sin(off), Math.cos(off)), duration: 700, rest: 0.0005 }, (now) => ((turn = now), draw()));
  }
  box.ariaValueMin = "0";
  box.addEventListener("click", ({ clientX, clientY }) => {
    const { left, top } = box.getBoundingClientRect(), a = Math.atan2(clientY - top - ball[1], clientX - left - ball[0]);
    const off = (/** @type {Block} */ { time }) => Math.abs(Math.atan2(Math.sin(angle(time) - a), Math.cos(angle(time) - a)));
    to(blocks.reduce((best, block, i) => (off(block) < off(blocks[best]) ? i : best), 0));
  });
  steps.addEventListener("click", ({ target }) => {
    const button = /** @type {HTMLElement} */ (target).closest("button");
    if (button) to(Math.min(blocks.length - 1, Math.max(0, read + Number(button.value))));
  });
  fresh.addEventListener("click", () => to(blocks.length - 1));
  box.addEventListener("keydown", (event) => {
    const next = { ArrowLeft: read + 1, ArrowDown: read + 1, ArrowRight: read - 1, ArrowUp: read - 1, Home: blocks.length - 1, End: 0 }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    to(Math.min(blocks.length - 1, Math.max(0, next)));
  });
  turn = facing();
  say();
  return {
    draw,
    /** Time went on: the pins move round, and those older than a day go. `unheard`: the server didn't answer, so what came since isn't known. */
    tick(/** @type {boolean} */ unheard) {
      cut = unheard;
      fill(blocks.filter(({ time }, i) => time > Date.now() / 1000 - DAY || i === blocks.length - 1));
    },
    fill,
  };
  /** The day as it is now; a new block is read at once, unless an older one is being read. */
  function fill(/** @type {Block[]} */ now) {
    const held = blocks[read].height, newest = read === blocks.length - 1;
    blocks = now;
    const kept = blocks.findIndex(({ height }) => height === held);
    to(newest || kept < 0 ? blocks.length - 1 : kept);
  }
}
