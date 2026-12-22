// @ts-check
// Every pool of the period, by the country it says it is in, and what each of its two places rests on.
import { COUNTRIES, PLACES, POOLS } from "/assets/pools/places.js";
import { count, escaped, percent } from "./words.js";

const NONE = "No head office known", EXAHASH = 1e18;
/** How many pools with nothing listed are named. */
const NAMED = 12;

/** What is told of a pool's place, linked to what says so. */
const told = (/** @type {import("/assets/pools/places.js").Told | undefined} */ fact) => fact && `<a href="${escaped(fact.source)}" rel="noopener">${fact.says}</a>`;

/** @param {import("./main.js").Period} period */
export function listPools({ total, per, hashrate, slugs, blocksOf, nameOf }) {
  const sum = (/** @type {string[]} */ l) => l.reduce((all, slug) => all + blocksOf(slug), 0);
  const groups = Object.groupBy(slugs, (slug) => {
    const place = POOLS[slug]?.office?.place;
    return place ? COUNTRIES[PLACES[place].country] : NONE;
  });
  const pool = (/** @type {string} */ slug) => {
    const { office, began } = POOLS[slug];
    return `<div class="pool"><h4><span>${escaped(nameOf(slug))}</span><span>${count(blocksOf(slug))}</span></h4><div class="dots" aria-hidden="true">${"<i></i>".repeat(Math.round(blocksOf(slug) / per))}</div><p><span>Head office:</span> ${told(office)}</p><p><span>Beginning:</span> ${told(began) ?? "No source found."}</p></div>`;
  };
  /** The pools with no head office known, a line each: what is listed for some, then the rest by name. */
  const rest = (/** @type {string[]} */ l) => {
    const some = l.filter((slug) => POOLS[slug]), none = l.filter((slug) => !POOLS[slug] && slug !== "unknown");
    const lines = some.map((slug) => `<b>${escaped(nameOf(slug))}.</b> ${[told(POOLS[slug].office), told(POOLS[slug].began)].filter(Boolean).join(" ")}`);
    if (none.length) lines.push(`<b>No place listed</b> for ${none.slice(0, NAMED).map((slug) => `${escaped(nameOf(slug))} (${count(blocksOf(slug))})`).join(", ")}${none.length > NAMED ? ` and ${none.length - NAMED} more` : ""}.`);
    if (l.includes("unknown")) lines.push(`<b>No pool’s name</b> on ${count(blocksOf("unknown"))}.`);
    return `<p class="told">${lines.join("<br>")}</p>`;
  };
  return Object.entries(groups).sort(([a, l = []], [b, m = []]) => Number(a === NONE) - Number(b === NONE) || sum(m) - sum(l)).map(([place, l = []]) => {
    const blocks = sum(l);
    return `<div class="place"><h3><span>${place}</span><span>${percent(blocks / total, 0.1)}</span></h3><p class="sum">${count(blocks)} ${blocks === 1 ? "block" : "blocks"}${hashrate ? `, about ${count(Math.round((hashrate * blocks) / total / EXAHASH))} EH/s` : ""}</p>${place === NONE ? rest(l) : l.map(pool).join("")}</div>`;
  }).join("");
}
