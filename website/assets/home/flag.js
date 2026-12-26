// @ts-check
// Trail's flag, on the top of the hill the price is on. The picture is the land alone; the page puts the flag on it (flag.css).
import CUTS from "./flag-places.js";
/** The flag, in the land's own units, its foot at 0 0. */
export const FLAG = '<svg viewBox="-.025 -1 .685 1.04" aria-hidden="true"><path class="pole" d="M-.025-1h.05V.04h-.05z"/><path d="M0-.98.66-.75 0-.52z"/></svg>';
/** Where it stands in every cut, as its element's style: home.mjs writes it, the page writes it anew. Past the land's end at $126,000 there is no hill, so no flag. @param {number} price in dollars */
export const stands = (price) => (price < 126_000 ? Object.entries(CUTS).map(([cut, { unit, places }]) => { const [x, y] = places[Math.floor(price / 2000)]; return `--${cut}-x:${x};--${cut}-y:${y};--${cut}-unit:${unit}`; }).join(";") : "display:none");
