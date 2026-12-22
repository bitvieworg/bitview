// @ts-check
// Keeps what is being read where it is while the page round it changes: a screen turned or folded, a new block further up.

/** What a reader can be at, from the top down. (The latest blocks by their title: on a wide screen they stand on the first one.) */
const parts = () => [...document.querySelectorAll("main > :not(#news), #news .title, .place, .pool, .months .row, .lead")].filter((part) => part.getClientRects().length);
/** A part is being read once its top is this near the window's (px). */
const NEAR = 60;

/** Which part is being read; the first, at the page's top, needs no keeping. */
const reading = () => parts().findLastIndex((part) => part.getBoundingClientRect().top <= NEAR);
const topOf = (/** @type {number} */ at) => parts()[at]?.getBoundingClientRect().top ?? 0;
/** Puts a part back as far down the window as it was. */
function putBack(/** @type {number} */ at, /** @type {number} */ was) {
  const by = at > 0 ? topOf(at) - was : 0;
  if (Math.abs(by) >= 1) scrollBy(0, by);
}

/** Redraws without moving what is being read. */
export function held(/** @type {() => void} */ redraw) {
  const at = reading(), was = topOf(at);
  redraw();
  putBack(at, was);
}

/** From now on, a window whose width changes keeps the part being read where it was. `sized`: what is as wide as the window and no taller for what is drawn below it. */
export function keepPlace(/** @type {Element} */ sized) {
  let width = innerWidth, at = 0, was = 0;
  const mark = () => {
    if (innerWidth === width) (at = reading()), (was = topOf(at));
  };
  mark();
  addEventListener("scrollend", mark);
  // (Not the page itself: the drawings redrawn in the same step change its height, which a browser then reports as an error.)
  new ResizeObserver(() => {
    if (innerWidth === width) return;
    width = innerWidth;
    putBack(at, was);
  }).observe(sized);
}
