// @ts-check
// What the pictures take from the page's styles: its colours, and how large the reader's own setting makes its letters. Read
// again, and every picture drawn again, when either changes.

/** @type {Record<"stem" | "post" | "chalk" | "halo", string>} */
export const inks = /** @type {any} */ ({});
/** In a picture letters grow no further than there is room for: the styles hold them there (--held). Everything it says is in a card or a line of text too, which grow as far as is asked. */
const MOST = 1.15;
/** How much larger than drawn the letters in the pictures are. */
export let grown = 1;
/** @type {(() => void)[]} */
const redraws = [];
/** Calls `redraw` each time the colours or the letters change. */
export const onInks = (/** @type {() => void} */ redraw) => void redraws.push(redraw);

// (A custom property comes back unresolved, light-dark() and all: read through an element's colour.)
function read() {
  const probe = document.createElement("i");
  document.body.append(probe);
  for (const name of /** @type {const} */ (["stem", "post", "chalk", "halo"])) {
    probe.style.color = `var(--${name})`;
    inks[name] = getComputedStyle(probe).color;
  }
  probe.remove();
}
read();
for (const setting of ["(prefers-color-scheme: dark)", "(prefers-contrast: more)"]) matchMedia(setting).addEventListener("change", () => (read(), redraws.forEach((redraw) => redraw())));

const ruler = document.createElement("i");
ruler.className = "ruler";
document.body.append(ruler);
/** The ruler is 100 letters' pixels high as it was drawn. */
function measure() {
  const larger = ruler.offsetHeight / 100, was = grown;
  grown = Math.min(larger, MOST);
  document.documentElement.style.setProperty("--held", String(grown / larger));
  return grown !== was;
}
measure();
new ResizeObserver(() => measure() && redraws.forEach((redraw) => redraw())).observe(ruler);
