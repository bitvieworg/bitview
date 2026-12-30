// @ts-check
// The past 24 hours, block by block: the Earth turned to the country whose pool found the last one, and round its rim, as
// hours round a clock, a pin for each block: from this minute at the top, clockwise back in time, as the newest five go from left to right under it.
import { reduced } from "/modules/bitview-motion/reduced.js";
import { spring } from "/modules/bitview-motion/physics.js";
import { KINDS, key, kindOf, paint } from "./colours.js";
import { nameOf, series } from "./data.js";
import { grown, inks } from "./inks.js";
import { drawBead, drawPins } from "./light.js";
import { drawGlobe, picture, turnTo, word } from "./near.js";
import { COUNTRIES, countryOf } from "/assets/pools/places.js";
import { count, escaped, settled } from "./words.js";

/** @typedef {{ height: number, time: number, slug: string }} Block */

/** How many of the newest have their pool's name under the clock. */
const NEWEST = 5;
const DAY = 86_400, TAU = 2 * Math.PI;
/** Blocks in a day at one every ten minutes, and how far off a day still is a usual one (chance alone moves it by 12). */
const USUAL = 144, OFF = 12;
/** A newest block older than this (minutes) isn't chance: the longest wait of the past year was 112. */
const LATE = 120;
/** More blocks than any day has had for years. */
const ASKED = 260;
export async function readDay() {
  const [{ data: slugs, end }, { data: times }] = await series(["block_pool", "timestamp"], `index=height&start=-${ASKED}`), now = Date.now() / 1000;
  return /** @type {Block[]} */ (slugs.map((/** @type {string} */ slug, /** @type {number} */ i) => ({ slug, height: end - slugs.length + i, time: times[i] }))).filter(({ time }, i) => time > now - DAY || i === slugs.length - 1);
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
export function tellFresh(/** @type {HTMLElement} */ fresh, /** @type {Block[]} */ blocks) {
  const last = blocks[blocks.length - 1];
  fresh.ariaLabel = null;
  fresh.innerHTML = `<small>Newest block</small><span style="${bead(last)}">${escaped(nameOf(last.slug))}, ${short(last.time)}</span>`;
}

/** @param {HTMLElement} box @param {{ line: HTMLElement, steps: HTMLElement, told: HTMLElement, newest: HTMLElement, tally: HTMLElement, fresh: HTMLElement }} words @param {Block[]} blocks @param {import("./light.js").Surface} earth */
export function drawDay(box, { line, steps, told, newest, tally, fresh }, blocks, earth) {
  /** The block being read, and the turn of the Earth. */
  let read = blocks.length - 1, turn = turnTo(COUNTRIES.CN), moving = 0, ball = /** @type {import("./near.js").Ball} */ ([0, 0, 0]);
  const facing = () => {
    const country = countryOf(blocks[read].slug, "began");
    return country ? turnTo(country) : turn;
  };
  /** How far round the clock a time is, from the top. (Back in time clockwise: the other way round was read twice by both readers, 12-24.) */
  const angle = (/** @type {number} */ time) => -TAU / 4 + ((Date.now() / 1000 - time) / DAY) * TAU;
  const draw = picture(box, (pen, width, height) => {
    const room = Math.min(width / 2 - 60 * grown, height / 2 - 34), long = room * 0.3, R = room - long - 6, [x, y] = [width / 2, height / 2], r = Math.max(3, R * 0.024);
    ball = [x, y, R];
    const country = countryOf(blocks[read].slug, "began");
    drawGlobe(pen, earth, turn, ball, height, country ? [country] : []);
    const at = (/** @type {number} */ a, /** @type {number} */ far) => /** @type {[number, number]} */ ([x + Math.cos(a) * far, y + Math.sin(a) * far]);
    for (const kind of [...KINDS].reverse()) drawPins(pen, blocks.filter((block, i) => kindOf(block.slug) === kind && i !== read).map(({ time, slug }) => ({ up: 1, stands: 1, z: 1, foot: at(angle(time), R), head: at(angle(time), R + long) })), r, inks.post, kind.lacquer);
    // The one being read stands out by its size.
    const { time, slug } = blocks[read], head = at(angle(time), R + long);
    pen.beginPath();
    pen.moveTo(...at(angle(time), R));
    pen.lineTo(...head);
    pen.lineWidth = 2;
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
    // (The five buttons stay, so that one keeps the keyboard's place; after a long sleep fewer blocks are left than five.)
    [...newest.children].slice(blocks.length).forEach((button) => button.remove());
    blocks.slice(-NEWEST).reverse().forEach((block, i) => {
      const button = newest.children[i] ?? newest.appendChild(document.createElement("button"));
      Object.assign(button, { type: "button", value: block.height, style: bead(block), ariaPressed: String(blocks.length - 1 - i === read), innerHTML: `<b>${escaped(nameOf(block.slug))}</b><span>${short(block.time).replace(" ago", "<i> ago</i>")}</span>` });
    });
    tellFresh(fresh, blocks);
    tally.innerHTML = key(KINDS.map((kind) => blocks.filter(({ slug }) => kindOf(slug) === kind).length));
    line.textContent = settled(since(blocks[blocks.length - 1].time) > LATE ? "The newest block read is hours old, so newer ones may be missing. The page keeps looking for them." : `These are the ${blocks.length} blocks of the past 24 hours, clockwise from the newest. A block comes about every ten minutes, but by chance: a usual day has ${USUAL}, and this one was ${blocks.length < USUAL - OFF ? "slower" : blocks.length > USUAL + OFF ? "faster" : "close to that"}.`);
    box.ariaValueNow = String(blocks.length - 1 - read);
    box.ariaValueMax = String(blocks.length - 1);
    box.ariaValueText = told.textContent;
  }
  /** Reads a block: the Earth turns to its country. */
  function to(/** @type {number} */ i) {
    read = i;
    say();
    cancelAnimationFrame(moving);
    const off = facing() - turn, by = Math.atan2(Math.sin(off), Math.cos(off)), from = turn, start = performance.now();
    if (reduced() || !by) return (turn += by), draw();
    const path = spring({ from, to: from + by, duration: 700, rest: 0.0005 });
    const frame = (/** @type {number} */ now) => {
      const done = path.done(now - start);
      turn = done ? from + by : path.at(now - start);
      draw();
      if (!done) moving = requestAnimationFrame(frame);
    };
    moving = requestAnimationFrame(frame);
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
  newest.addEventListener("click", ({ target }) => {
    const button = /** @type {HTMLElement} */ (target).closest("button"), i = blocks.findIndex(({ height }) => String(height) === button?.value);
    if (i >= 0) to(i);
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
  /** The day as it is now; a new block is read at once, unless an older one is being read. */
  function fill(/** @type {Block[]} */ now) {
    const held = blocks[read].height, newest = read === blocks.length - 1;
    blocks = now;
    const kept = blocks.findIndex(({ height }) => height === held);
    to(newest || kept < 0 ? blocks.length - 1 : kept);
  }
  return {
    draw,
    fill,
    /** Time went on: the pins move round, and those older than a day go. */
    tick: () => fill(blocks.filter(({ time }, i) => time > Date.now() / 1000 - DAY || i === blocks.length - 1)),
  };
}
