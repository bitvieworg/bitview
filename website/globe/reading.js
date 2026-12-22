// @ts-check
// Keeps what is being read where it is while the page round it changes: a screen turned or folded, a new block further up.

/** What a reader can be at, from the top down. (Not the latest blocks while they stand on the first screen, out of that order.) */
const parts = () => [...document.querySelectorAll("main > *, .place, .pool, .row, .lead")].filter((part) => {
  const latest = part.closest("#news");
  return !latest || getComputedStyle(latest).position !== "absolute";
});
/** A part is being read once its top is this near the window's (px). */
const NEAR = 60;

/** Redraws without moving what is being read. */
export function held(/** @type {() => void} */ redraw) {
  const at = parts().findLastIndex((part) => part.getBoundingClientRect().top <= NEAR), topOf = () => parts()[at]?.getBoundingClientRect().top ?? 0, was = topOf();
  redraw();
  const by = at > 0 ? topOf() - was : 0;
  if (Math.abs(by) >= 1) scrollBy(0, by);
}

/** From now on, a window whose width changes keeps the part being read where it was. */
export function keepPlace() {
  let from = 0, width = innerWidth, marks = /** @type {{ part: Element, top: number }[]} */ ([]);
  const topOf = (/** @type {Element} */ part) => part.getBoundingClientRect().top + scrollY;
  addEventListener("scroll", () => {
    if (innerWidth === width) from = scrollY;
  }, { passive: true });
  new ResizeObserver(() => {
    const mark = innerWidth !== width && from > 0 ? marks.findLast(({ top }) => top <= from + NEAR) : undefined;
    width = innerWidth;
    if (mark) scrollTo(0, topOf(mark.part) + (from - mark.top));
    marks = parts().map((part) => ({ part, top: topOf(part) }));
    from = scrollY;
  }).observe(document.body);
}
