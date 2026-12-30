// @ts-check
// Every pool of the past week on one stem, with those that together write more than half of the blocks marked off.
import { kindOf } from "./colours.js";
import { nameOf } from "./data.js";
import { grown, inks } from "./inks.js";
import { AXIS, bearing, unit } from "./earth.js";
import { drawStems } from "./light.js";
import { drawGlobe } from "./near.js";
import { sized } from "./relief.js";
import { escaped, percent } from "./words.js";

/** @typedef {import("./light.js").Surface} Surface */

/** The fewest pools that together write more than half of a frame's blocks. */
export function fewest(/** @type {import("./data.js").Frame} */ { blocks, total }) {
  const all = [...blocks].sort((a, b) => b[1] - a[1]);
  let sum = 0, some = 0;
  while (sum <= total / 2 && some < all.length) sum += all[some++][1];
  return { all, some, share: sum / total };
}
/** Whether one pool alone ever had half. Counted from every block to 23 December 2026, over every 24 hours and every 7 days: the day to 3 May 2013 (BTC Guild, 53.0%) and to 13 June 2014 (GHash.IO, 51.3%); the most over 7 days is GHash.IO's 42.9%, and no other pool passed 48% of a day. A month with this much of one pool since then may hold such a week: the sentence goes until it is counted again. */
const EVER = "Only two pools have ever found more than half of the blocks within 24 hours: BTC Guild in May 2013 and GHash.IO in June 2014. Over a whole week, none has.", COUNTED = (2026 - 2009) * 12 + 11, DOUBT = 0.42;
export const ever = (/** @type {import("./data.js").Years} */ { pool }, /** @type {import("./data.js").Frame} */ week) => ([...pool.values()].some((shares) => shares.slice(COUNTED).some((share) => share > DOUBT)) || fewest(week).some === 1 ? "" : EVER);
/** What pools with more than half could do, and couldn't: the sources are under "How this is known". */
export const power = (/** @type {number} */ some) => `${some === 1 ? "It" : "Acting as one, they"} could refuse any payment and undo the newest blocks. ${some === 1 ? "It" : "They"} couldn’t take anyone’s bitcoin, and their miners can leave for another pool.`;
/** How far apart two names are (parts of their size), and what is seen of the globe under the stem (px). */
const LINE = 1.72, GROUND = 84;
/** The size of the names (px). */
const lettering = (/** @type {number} */ width) => Math.min(19, Math.max(15, width * 0.013));

/** @param {HTMLElement} box @param {() => import("./data.js").Frame} week @param {Surface} earth */
export function drawFew(box, week, earth) {
  const canvas = /** @type {HTMLCanvasElement} */ (box.querySelector("canvas")), names = /** @type {HTMLElement} */ (box.querySelector(".names"));
  function draw() {
    const { pen, width, height } = sized(canvas), frame = week(), { all, some, share } = fewest(frame), pools = all, written = (/** @type {number} */ n) => percent(n / frame.total, 1);
    if (!width) return;
    const R = Math.max(width * 0.75, 420), x = width * 0.47, foot = height - GROUND + 14, room = foot - 34, size = lettering(width);
    box.style.setProperty("--name", `${size}px`);
    // The largest beads whose stem fits, the largest lowest.
    let k = 200, beads = /** @type {import("./light.js").Bead[]} */ ([]);
    for (; k > 10; k *= 0.97) {
      let top = foot - 16, before = Infinity;
      beads = pools.map(([slug, n]) => {
        const r = k * Math.sqrt(n / frame.total), y = Math.min(top - r, before - LINE * size * grown);
        top = y - r - 1.5;
        before = y;
        return { x, y, r, lacquer: kindOf(slug).lacquer };
      });
      if (foot - top <= room) break;
    }
    drawGlobe(pen, earth, bearing(AXIS, unit(100, 38)), [width / 2, height - GROUND + R, R], height);
    drawStems(pen, [{ foot: [x, foot], tip: beads[beads.length - 1].y - beads[beads.length - 1].r - 7, strong: 1, beads }], inks.post, `${earth.look.shadow}50`);
    // The few, held together by a brace.
    const wide = beads[0].r + 12, top = beads[some - 1].y - beads[some - 1].r, low = beads[0].y + beads[0].r;
    Object.assign(pen, { strokeStyle: getComputedStyle(canvas).color, lineWidth: 1.5, lineJoin: "round" });
    pen.beginPath();
    pen.moveTo(x - wide + 7, top);
    pen.lineTo(x - wide, top);
    pen.lineTo(x - wide, low);
    pen.lineTo(x - wide + 7, low);
    pen.stroke();
    // (Each pool's figure has a decimal, so that they add up to the whole ones of the countries and of the few.)
    names.innerHTML = `<p class="sum" style="right:${width - x + wide + 12}px;top:${(top + low) / 2}px">${percent(share)}<small>${share < 0.505 ? "and a little more " : ""}of the past week’s blocks</small></p>` + pools.map(([slug, n], i) => `<button type="button" data-pool="${slug}" style="left:${x + beads[i].r + 9}px;top:${beads[i].y}px">${escaped(nameOf(slug))} <b>${written(n)}</b></button>`).join("");
  }
  new ResizeObserver(draw).observe(box);
  return draw;
}
