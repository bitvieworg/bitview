// @ts-check
// How a page that draws takes its colours from its own styles.

/**
 * The colours the page's styles give now to these custom properties, named without their two dashes.
 * (A custom property comes back unresolved, light-dark() and all: read through an element's colour.)
 * @template {string} Name @param {readonly Name[]} names @returns {Record<Name, string>}
 */
export function inksOf(names) {
  const probe = document.createElement("i"), inks = /** @type {Record<Name, string>} */ ({});
  document.body.append(probe);
  for (const name of names) {
    probe.style.color = `var(--${name})`;
    inks[name] = getComputedStyle(probe).color;
  }
  probe.remove();
  return inks;
}
