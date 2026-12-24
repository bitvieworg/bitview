// @ts-check
// How pools come and go: the large ones, a row each from its first block to its last; those still at it reach the right edge.
import { kindOf, paint } from "./colours.js";
import { FIRST, nameOf } from "./data.js";
import { count, escaped, percent } from "./words.js";

/** A pool has a row once it found this share of a month's blocks. (All of them were a line each, too thin for a finger and for two readers of two, 12-24.) */
const LARGE = 0.1;
/** The first year drawn: the first signed block is from June 2011. */
const FROM = 2011, START = (FROM - FIRST) * 12;
const monthly = new Intl.DateTimeFormat("en-US", { month: "long", year: "numeric", timeZone: "UTC" });

/** Every pool that ever signed a block, the first to begin first; `live`: whether it found one in the past week, the last whole month or the one that isn't over. */
function known(/** @type {import("./data.js").Years} */ { pool, lately }, /** @type {import("./data.js").Frame} */ week) {
  return [...pool].flatMap(([slug, shares]) => {
    const now = week.blocks.has(slug) || lately.has(slug), first = shares.findIndex(Boolean), last = shares.findLastIndex(Boolean);
    return first < 0 && !now ? [] : [{ slug, first, last, live: now || last === shares.length - 1, most: Math.max(...shares) }];
  }).sort((a, b) => a.first - b.first);
}
export function livesWords(/** @type {import("./data.js").Years} */ years, /** @type {import("./data.js").Frame} */ week) {
  const all = known(years, week), large = all.filter(({ most }) => most >= LARGE);
  return {
    title: `Of the ${large.length} largest pools ever, ${large.filter(({ live }) => live).length} still find blocks`,
    line: `Each once found a tenth of a month’s blocks or more. A row goes from a pool’s first block to its last, thicker the larger it once was. A dull one has ended: that pool finds none any more. Press one to read about it.`,
    all: `${count(all.length)} pools have ever put their name to a block, and ${all.filter(({ live }) => live).length} of them have found one since 1 ${monthly.format(Date.UTC(FIRST, [...years.pool.values()][0].length - 1))}.`,
  };
}
/** @param {HTMLElement} box @param {import("./data.js").Years} years @param {() => import("./data.js").Frame} week */
export function drawLives(box, years, week) {
  const months = [...years.pool.values()][0].length, across = (/** @type {number} */ month) => `${(((month - START) / (months - START)) * 100).toFixed(2)}%`;
  const scale = Array.from({ length: Math.ceil(months / 12) - (FROM - FIRST) }, (_, i) => `<i style="left:${across(i * 12 + START)}">${i % 4 === 1 ? `<b>${FROM + i}</b>` : ""}</i>`).join("");
  return () => {
    box.innerHTML = `<div class="scale" aria-hidden="true">${scale}</div>` + known(years, week()).filter(({ most }) => most >= LARGE).map(({ slug, first, last, live, most }) => {
      const span = [first, last].map((month) => FIRST + Math.floor(month / 12));
      return `<button type="button" data-pool="${slug}" aria-label="${escaped(nameOf(slug))}, ${live ? `since ${span[0]}` : `${span[0]} to ${span[1]}`}, ${percent(most)} in its best month"${live ? "" : " data-gone"}><span>${escaped(nameOf(slug))}</span><i><b style="left:${across(first)};right:calc(100% - ${live ? "100%" : across(last + 1)});height:${(3 + most * 26).toFixed(1)}px;${paint(kindOf(slug).lacquer)}"></b></i></button>`;
    }).join("");
  };
}
