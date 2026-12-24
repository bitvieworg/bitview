// @ts-check
// One colour for each country, on every picture: China's pools are orange, America's blue, Czechia's green, and all others,
// with those whose beginning isn't known, are stone.
import { codeOf } from "./data.js";
import { LACQUER } from "./light.js";
import { COUNTRIES } from "/assets/pools/places.js";
import { OTHERS } from "./words.js";

export const KINDS = [
  { code: "CN", name: COUNTRIES.CN, lacquer: LACQUER.orange },
  { code: "US", name: COUNTRIES.US, lacquer: LACQUER.blue },
  { code: "CZ", name: COUNTRIES.CZ, lacquer: LACQUER.green },
  { code: "", name: OTHERS, lacquer: LACQUER.stone },
];
export const kindOf = (/** @type {string} */ slug) => KINDS.find(({ code }) => code === codeOf(slug)) ?? KINDS[KINDS.length - 1];
/** A country's own. */
export const lacquerOf = (/** @type {string} */ country) => (KINDS.find(({ name }) => name === country) ?? KINDS[KINDS.length - 1]).lacquer;
/** A lacquer for the styles' beads. */
export const paint = (/** @type {import("./light.js").Lacquer} */ lacquer) => `--paint:${lacquer[1]};--deep:${lacquer[2]}`;
/** The colours by name, with a count of each when there is one. */
export const key = (/** @type {number[] | undefined} */ counts = undefined) => KINDS.map(({ name, lacquer }, i) => `<li style="${paint(lacquer)}">${counts ? `<b>${counts[i]}</b>` : ""}${name === OTHERS && counts ? "Others" : name}</li>`).join("");
