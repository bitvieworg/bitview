// @ts-check
// How the page writes its figures.
const grouped = new Intl.NumberFormat("en-US");
export const count = (/** @type {number} */ n) => grouped.format(n);
/** A share, whole; under `fine`, with one decimal. */
export const percent = (/** @type {number} */ share, fine = 0) => `${(share * 100).toFixed(share > 0 && share < fine ? 1 : 0)}%`;
export const escaped = (/** @type {string} */ text) => text.replace(/[&<>"]/g, (character) => `&#${character.charCodeAt(0)};`);
