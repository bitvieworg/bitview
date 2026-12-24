// @ts-check
// The blocks of the past year that came through services for mining on one's own: the Earth at night, and a gold pin for each,
// adrift round it, for nobody knows where its machine stands. The one pressed has its day and what it paid written on the dark Earth.
import { dated } from "/modules/bitview-charts/dates.js";
import { series } from "./data.js";
import { GOLDEN } from "./earth.js";
import { inks } from "./inks.js";
import { LACQUER, drawBead, drawEarth, lit } from "./light.js";
import { picture, turnTo, word } from "./near.js";
import { COUNTRIES } from "/assets/pools/places.js";
import { count, settled } from "./words.js";

/** The services on which whoever finds a block keeps all it pays but a small fee. (Parasite shares a part of it: not counted.) */
const SERVICES = ["solock", "publicpool", "braiinssolo", "futurebitapollosolo"];
/** A mining machine that stands on a desk (tries a second), and the tries a block takes at a difficulty of 1. */
const DESK = 1.2e12, TRIES = 2 ** 32;
const DAY = 86_400_000, YEAR = 365.25 * DAY, DAYS = 365;
/** The day a day's number stands for. */
const dayOf = (/** @type {number} */ index) => Date.UTC(2009, 0, 1 + index);

/** @typedef {{ day: number, usd: number }} Win */
/** The past year's wins, the oldest first; all its blocks; how long the machine on the desk would wait for one now (years). @typedef {{ wins: Win[], all: number, wait: number }} Alone */
/** @returns {Promise<Alone>} */
export async function readAlone() {
  const [difficulty, blocks, ...services] = await series(["difficulty", "block_count", ...SERVICES.flatMap((slug) => [`pool_${slug}_block_count`, `pool_${slug}_coinbase_cumulative_usd`])], `index=day1&start=-${DAYS + 1}`), { start } = blocks;
  const wins = SERVICES.flatMap((_, i) => {
    const [found, earned] = [services[2 * i].data, services[2 * i + 1].data];
    // (Two on one day: what the day earned, in halves. The first day is only read to be taken off the second.)
    return found.flatMap((/** @type {number} */ n, /** @type {number} */ d) => (d && n ? Array(n).fill({ day: dayOf(start + d), usd: (earned[d] - (earned[d - 1] ?? 0)) / n }) : []));
  });
  const all = blocks.data.slice(1).reduce((/** @type {number} */ sum, /** @type {number} */ n) => sum + n, 0);
  return { wins: wins.sort((a, b) => a.day - b.day), all, wait: (difficulty.data.at(-1) * TRIES * 1000) / DESK / YEAR };
}
const thousands = (/** @type {number} */ n) => count(Math.round(n / 1000) * 1000);
const dollars = (/** @type {number} */ usd) => "$" + thousands(usd);
export function aloneWords(/** @type {Alone} */ { wins, all, wait }) {
  const paid = wins.map(({ usd }) => usd);
  return {
    title: `${wins.length} times in the past year, a miner on their own found a block`,
    line: settled(`That is ${wins.length} of about ${thousands(all)} blocks of payments. No block says where its miner is, so the pins float free. Press one.`),
    wait: `${thousands(wait)} years`,
    until: "is about how long a small mining machine, one that stands on a desk, would wait for a block. A hall full of machines waits far less.",
  };
}

/** Night on the side that faces us: the sun is behind the Earth, up on the left. */
const behind = (/** @type {import("./light.js").Look} */ look) => lit({ ...look, dark: 0.97, gloss: 0, sun: [-0.62, 0.5, -0.6] }).over;
/** How large the Earth and a pin's head are, parts of the picture's smaller side; and how near to the Earth and to the sides a pin comes (px). */
const EARTH = 0.27, CLEAR = 30, HEAD = 0.0115;

/** @param {HTMLElement} box @param {Alone} alone @param {import("./light.js").Surface} earth */
export function drawAlone(box, { wins }, earth) {
  let read = wins.length - 1, pins = /** @type {{ x: number, y: number }[]} */ ([]), light = earth.light, night = behind(earth.look);
  const draw = picture(box, (pen, width, height) => {
    // (Its light is new when the device's setting changes, and when the browser has emptied every canvas: this one too.)
    if (light !== earth.light) [light, night] = [earth.light, behind(earth.look)];
    const R = Math.min(width, height) * EARTH, [x, y] = [width / 2, height / 2];
    drawEarth(pen, earth, turnTo(COUNTRIES.US), [x, y, R], height, night);
    // Even over all that is left free: turn by turn as the seeds of a sunflower lie, stretched to the picture's shape.
    const [far, tall] = [width / 2 - CLEAR, height / 2 - CLEAR], near = R + CLEAR;
    pins = wins.map((_, i) => {
      const [c, s] = [Math.cos(i * GOLDEN), Math.sin(i * GOLDEN)];
      // (From the Earth's rim out to the picture's edge that way, a little squarer than round.)
      const edge = 1 / (Math.abs(c / far) ** 3 + Math.abs(s / tall) ** 3) ** (1 / 3), out = Math.sqrt(near * near + ((edge * edge - near * near) * (i + 0.5)) / wins.length);
      return { x: x + c * out, y: y + s * out };
    });
    pins.forEach(({ x, y }, i) => {
      // (All of one size but the one being read: other sizes were asked about by three readers of three, 12-24.)
      const chosen = i === read, r = Math.max(5.6, HEAD * Math.min(width, height)) * (chosen ? 2 : 1), a = ((i * 0.7549) % 1) * 2 * Math.PI, long = r * (chosen ? 3 : 4.4);
      Object.assign(pen, { lineWidth: r * 0.32, lineCap: "round", strokeStyle: inks.post });
      pen.beginPath();
      pen.moveTo(x, y);
      pen.lineTo(x + Math.cos(a) * long, y + Math.sin(a) * long);
      pen.stroke();
      drawBead(pen, x, y, r, LACQUER.gold);
    });
    const { day, usd } = wins[read];
    return word(x, y, `This block paid<b>${dollars(usd)}</b>${dated(day)}`, "on paid");
  });
  const say = () => Object.assign(box, { ariaValueNow: String(read), ariaValueText: `${dated(wins[read].day, true)}: ${dollars(wins[read].usd)}` });
  function to(/** @type {number} */ i) {
    read = Math.min(wins.length - 1, Math.max(0, i));
    say();
    draw();
  }
  Object.assign(box, { ariaValueMin: "0", ariaValueMax: String(wins.length - 1) });
  box.addEventListener("click", ({ clientX, clientY }) => {
    const { left, top } = box.getBoundingClientRect(), off = (/** @type {{ x: number, y: number }} */ { x, y }) => Math.hypot(clientX - left - x, clientY - top - y);
    to(pins.reduce((best, pin, i) => (off(pin) < off(pins[best]) ? i : best), 0));
  });
  box.addEventListener("keydown", (event) => {
    const next = { ArrowLeft: read - 1, ArrowDown: read - 1, ArrowRight: read + 1, ArrowUp: read + 1, Home: 0, End: wins.length - 1 }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    to(next);
  });
  say();
  return draw;
}
