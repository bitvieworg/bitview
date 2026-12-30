// @ts-check
// Every country a pool is known to have been founded in, as a plate of an atlas: its land, its years, its pools, their share now and in their best month.
import { lacquerOf } from "./colours.js";
import { FIRST, codeOf, nameOf, shareOf } from "./data.js";
import { mainland } from "./pins.js";
import { drawLand, sized } from "./relief.js";
import { COUNTRIES, countryOf, POOLS } from "/assets/pools/places.js";
import { escaped, percent, spelled } from "./words.js";

const capital = (/** @type {string} */ word) => word.replace(/^./, (letter) => letter.toUpperCase());
const yearOf = (/** @type {number} */ month) => FIRST + Math.floor(month / 12);

/** The countries, the one whose pools once had the most first, then by when their first block was found. `live`: whether one of their pools found a block in the past week or the last whole month. */
function known(/** @type {import("./data.js").Years} */ { countries, pool }, /** @type {import("./data.js").Frame} */ week) {
  const top = Math.max(...Object.values(countries).flat());
  return Object.entries(countries).filter(([, shares]) => shares.some(Boolean)).map(([name, shares]) => {
    const first = shares.findIndex(Boolean), last = shares.findLastIndex(Boolean), code = Object.entries(COUNTRIES).find(([, own]) => own === name)?.[0] ?? "";
    const pools = [...pool].filter(([slug]) => codeOf(slug) === code).map(([slug, own]) => ({ slug, all: own.reduce((sum, share) => sum + share, 0) })).filter(({ all }) => all).sort((a, b) => b.all - a.all);
    return { name, code, first, last, most: Math.max(...shares), pools: pools.map(({ slug }) => nameOf(slug)), now: shareOf(week, name), live: last === shares.length - 1 || [...week.blocks.keys()].some((slug) => countryOf(slug, "began") === name) };
  }).sort((a, b) => Number(b.most === top) - Number(a.most === top) || a.first - b.first);
}
export function plateWords(/** @type {import("./data.js").Years} */ years, /** @type {import("./data.js").Frame} */ week) {
  const all = known(years, week), gone = all.filter(({ live }) => !live).length, named = [...years.pool].filter(([, shares]) => shares.some(Boolean)).map(([slug]) => slug), placed = named.filter((slug) => POOLS[slug]?.began && codeOf(slug)).length;
  return {
    title: `${capital(spelled(all.length))} countries are known to have had a pool, and ${gone ? `${spelled(gone)} lost ${gone === 1 ? "it" : "theirs"}` : "all still do"}`,
    line: `Only ${placed} of the ${named.length} pools known by name could be traced to a country, so there may have been more.${gone ? " A land drawn as an empty outline has no pool finding blocks now." : ""}`,
  };
}
/** @param {HTMLElement} box @param {import("./data.js").Years} years @param {() => import("./data.js").Frame} week */
export function drawPlate(box, years, week) {
  let told = "";
  const draw = () => {
    const all = known(years, week()), html = all.map(({ name, first, last, most, now, pools, live }, i) => `<button type="button" data-country="${name}"${i ? "" : " data-most"}${live ? "" : " data-gone"}><canvas aria-hidden="true"></canvas><b>${name}</b><span>${live ? `Since ${yearOf(first)}` : yearOf(first) === yearOf(last) ? yearOf(first) : `${yearOf(first)} to ${yearOf(last)}`}</span><span>${pools.length > 1 ? `${pools.length} pools in all` : escaped(pools[0])}</span><span>${percent(most, 0.1)} in its best month</span><span>${live ? `${percent(now, 0.1)} of the past week` : "None now"}</span></button>`).join("");
    if (html !== told) box.innerHTML = told = html;
    all.forEach(({ code }, i) => {
      const { pen, width, height } = sized(/** @type {HTMLCanvasElement} */ (box.children[i].firstElementChild)), ring = mainland(code);
      if (!width) return;
      // (Degrees of longitude are narrower away from the equator.)
      const lats = ring.filter((_, i) => i % 2), lons = ring.filter((_, i) => !(i % 2)), [south, north, west, east] = [Math.min(...lats), Math.max(...lats), Math.min(...lons), Math.max(...lons)], narrow = Math.cos((((south + north) / 2) * Math.PI) / 180);
      const k = Math.min((width - 28) / ((east - west) * narrow), (height - 24) / (north - south)), land = new Path2D();
      lats.forEach((lat, i) => land.lineTo(width / 2 + (lons[i] - (west + east) / 2) * narrow * k, height / 2 - (lat - (south + north) / 2) * k));
      land.closePath();
      // (One that lost its pools is only a coast.)
      drawLand(pen, land, all[i].live ? lacquerOf(all[i].name)[1] : "#0000");
    });
  };
  // (Filled before it is watched: filling it changes its height, which Safari reports as an error from inside the watching.)
  draw();
  new ResizeObserver(draw).observe(box);
  return draw;
}
