// @ts-check
// What the pools of two countries have earned, as two pins across the Atlantic: in bitcoin, or in the dollars it was worth when they found it.
import { reduced } from "/modules/bitview-motion/reduced.js";
import { spring } from "/modules/bitview-motion/physics.js";
import { AXIS, bearing, unit } from "./earth.js";
import { lacquerOf, paint } from "./colours.js";
import { codeOf, series } from "./data.js";
import { inks } from "./inks.js";
import { drawBead } from "./light.js";
import { drawGlobe, picture, word } from "./near.js";
import { COUNTRIES, POOLS } from "/assets/pools/places.js";
import { count } from "./words.js";

/** @typedef {{ code: "US" | "CZ", btc: number, usd: number }} Earned */
/** Where each pin stands, and over the ocean between them, where the Earth is turned to. @type {Record<"US" | "CZ", import("./earth.js").Vector>} */
const FEET = { US: unit(-96, 39), CZ: unit(15, 49.8) };
const BETWEEN = bearing(AXIS, unit(-40, 40));
/** The larger ball's size and a pin's length, in radii of the globe. */
const BALL = 0.31, LONG = 0.36;

/** New coins and fees of every block their pools found, to the newest. @returns {Promise<Earned[]>} */
export async function readEarned() {
  const pools = Object.keys(POOLS).filter((slug) => codeOf(slug) === "US" || codeOf(slug) === "CZ");
  const answers = await series(pools.flatMap((slug) => [`pool_${slug}_coinbase_cumulative`, `pool_${slug}_coinbase_cumulative_usd`]), "index=month1&start=-1");
  return /** @type {const} */ (["US", "CZ"]).map((code) => {
    const sum = (/** @type {number} */ k) => pools.reduce((all, slug, i) => all + (codeOf(slug) === code ? answers[2 * i + k].data[0] : 0), 0);
    return { code, btc: sum(0), usd: sum(1) };
  });
}
const billions = (/** @type {number} */ usd) => `$${(usd / 1e9).toFixed(1)} billion`;
export function earnedWords(/** @type {Earned[]} */ [america, prague]) {
  const more = prague.btc > america.btc;
  return {
    title: more ? "One pool from Prague has earned more bitcoin than all of America’s pools" : "America’s pools have earned more bitcoin than the one from Prague",
    line: `Braiins, once called Slush Pool, began when a block paid 50 new bitcoin, and that is cut in half about every four years. America’s pools have found ${more ? "over twice as many blocks" : "many more blocks"}, but most paid 6.25 bitcoin or less. In dollars it’s ${more ? "the other way round" : "the same"}: at each day’s price, the bitcoin America’s pools found was worth ${billions(america.usd)}, and Braiins’s ${billions(prague.usd)}. The larger the pin, the more they earned.`,
  };
}
/** @param {HTMLElement} box @param {HTMLElement} choice @param {Earned[]} earned @param {import("./light.js").Surface} earth */
export function drawEarned(box, choice, earned, earth) {
  /** From bitcoin (0) to dollars (1). */
  let k = 0, moving = 0;
  const part = (/** @type {"btc" | "usd"} */ unit) => earned.map((own) => Math.sqrt(own[unit] / Math.max(...earned.map((one) => one[unit]))));
  const draw = picture(box, (pen, width, height) => {
    // (Cut off under the equator: the south has no part in this.)
    const R = Math.min(width * 0.49, height / 1.98), y = R * 1.58, ball = /** @type {import("./near.js").Ball} */ ([width / 2, y, R]), at = drawGlobe(pen, earth, BETWEEN, ball, height, [COUNTRIES.US, COUNTRIES.CZ]), sizes = [part("btc"), part("usd")];
    return earned.map((own, i) => {
      const r = R * BALL * (sizes[0][i] * (1 - k) + sizes[1][i] * k), [fx, fy] = at(FEET[own.code]), [hx, hy] = [Math.max(r + 8, fx + (fx - width / 2) * 0.1), fy - R * LONG];
      Object.assign(pen, { lineWidth: 3, lineCap: "round", strokeStyle: inks.post });
      pen.beginPath();
      pen.moveTo(fx, fy);
      pen.lineTo(hx, hy);
      pen.stroke();
      drawBead(pen, hx, hy, r, lacquerOf(COUNTRIES[own.code]));
      // (Under the picture: on it, Czechia's number lay over Spain and Africa.)
      return word(i ? width : 0, height + 34, `<b>${k < 0.5 ? count(Math.round(own.btc)) : billions(own.usd)}</b><span style="${paint(lacquerOf(COUNTRIES[own.code]))}">${k < 0.5 ? "bitcoin, " : ""}${COUNTRIES[own.code]}</span>`, `earned ${i ? "to" : "from"}`);
    }).join("");
  });
  choice.addEventListener("click", ({ target }) => {
    const button = /** @type {HTMLElement} */ (target).closest("button");
    if (!button) return;
    for (const one of choice.querySelectorAll("button")) one.ariaPressed = String(one === button);
    const to = Number(button.value), from = k, start = performance.now();
    cancelAnimationFrame(moving);
    if (reduced()) return (k = to), draw();
    const path = spring({ from, to, duration: 520, rest: 0.002 });
    const frame = (/** @type {number} */ now) => {
      const done = path.done(now - start);
      k = done ? to : Math.min(1, Math.max(0, path.at(now - start)));
      draw();
      if (!done) moving = requestAnimationFrame(frame);
    };
    moving = requestAnimationFrame(frame);
  });
  return draw;
}
