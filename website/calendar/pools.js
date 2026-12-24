// @ts-check
// Who found the blocks: each pool's face.
import { logo } from "/assets/pools/logos.js";

/** A pool's logo, light or dark with the page. */
export const face = (/** @type {string} */ slug) =>
  `<picture class="face"><source srcset="${logo(slug, true)}" media="(prefers-color-scheme: light)" /><img src="${logo(slug, false)}" alt="" loading="lazy" /></picture>`;
