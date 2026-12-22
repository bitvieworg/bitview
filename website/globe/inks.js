// @ts-check
// The page's colours for its canvases, read off its styles, and read again when the reader's setting changes them.

/** @type {import("./earth.js").Inks} */
export const inks = /** @type {any} */ ({});
/** @type {(() => void)[]} */
const redraws = [];
/** Calls `redraw` each time the colours change. */
export const onInks = (/** @type {() => void} */ redraw) => void redraws.push(redraw);

// (A custom property comes back unresolved, light-dark() and all: read through an element's colour.)
function read() {
  const probe = document.createElement("i");
  document.body.append(probe);
  for (const name of /** @type {const} */ (["ink", "sea", "land", "lit", "line", "chalk", "stem", "lying", "pin", "edge"])) {
    probe.style.color = `var(--${name})`;
    inks[name] = getComputedStyle(probe).color;
  }
  probe.remove();
}
read();
for (const setting of ["(prefers-color-scheme: dark)", "(prefers-contrast: more)"]) matchMedia(setting).addEventListener("change", () => (read(), redraws.forEach((redraw) => redraw())));
