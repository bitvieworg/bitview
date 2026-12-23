// @ts-check
// Who found the blocks: each pool's name and face.
import { json } from "/assets/read.js";
import { logo } from "/assets/pools/logos.js";
import { once } from "./days.js";

/** A pool's logo, light or dark with the page. */
export const face = (/** @type {string} */ slug) =>
  `<picture class="face"><source srcset="${logo(slug, true)}" media="(prefers-color-scheme: light)" /><img src="${logo(slug, false)}" alt="" loading="lazy" /></picture>`;

/** Every pool's name. */
export const poolNames = once(async () => {
  const all = new Map((await json("/api/v1/mining/pools")).map((/** @type {{ slug: string, name: string }} */ p) => [p.slug, p.name]));
  return (/** @type {string} */ slug) => (slug === "unknown" ? "Unnamed miners" : (all.get(slug) ?? slug));
});
